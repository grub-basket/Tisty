// What the person does in the window, done here through the core so the assistant's door is tested alone.
#![allow(dead_code)]

pub mod dual;

use std::path::Path;

use tisty_core::event::{Body, ListAdd, LogAdd, StepAdd, StepRef, TaskPatch};
use tisty_core::{Config, Op, Paths, State, Store, Tag, TaskId};
use ulid::Ulid;

// The served tisty runs in Santiago, so what the person says «today» has to be Santiago's today too.
fn here() -> jiff::ZonedDateTime {
    jiff::ZonedDateTime::now()
        .in_tz("America/Santiago")
        .unwrap()
}

pub fn in_days(days: i64) -> String {
    let span = jiff::Span::new().days(days);
    here().checked_add(span).unwrap().date().to_string()
}

const PHONE: &str = "dev_phone001";

pub fn task(said: &str) -> TaskId {
    said.parse().unwrap()
}

pub struct Person {
    paths: Paths,
}

impl Person {
    pub fn at(root: &Path) -> Self {
        Self {
            paths: Paths::new(root.join("data"), root.join("config")),
        }
    }

    pub fn begins(&self, title: &str) {
        if self.state().lists.is_empty() {
            self.wrote(tisty_core::model::sown("en"));
        }
        self.captures(title);
    }

    // What an earlier release wrote reads as before until it is written on again.
    pub fn kept_before_layers(&self) {
        let layered = format!("{{\"v\":{},", tisty_core::event::LAYERED_FROM);
        let before = format!("{{\"v\":{},", tisty_core::event::LAYERED_FROM - 1);
        for device in std::fs::read_dir(self.paths.store()).unwrap() {
            let device = device.unwrap().path();
            if !device.is_dir() {
                continue;
            }
            for one in std::fs::read_dir(device).unwrap() {
                let at = one.unwrap().path();
                let named = at.file_name().and_then(|name| name.to_str());
                if named.is_some_and(tisty_core::store::is_segment) {
                    let log = std::fs::read_to_string(&at).unwrap();
                    std::fs::write(&at, log.replace(&layered, &before)).unwrap();
                }
            }
        }
        let _ = std::fs::remove_dir_all(self.paths.data().with_file_name("cache"));
    }

    fn store(&self) -> Store {
        let config = Config::load_or_init(&self.paths).unwrap();
        Store::open(self.paths.store(), config.device_id.clone())
            .unwrap()
            .signing_with(tisty_core::signing::mine(&self.paths, &config.device_id))
    }

    pub fn state(&self) -> State {
        State::replay(&self.store().read_all().unwrap())
    }

    pub fn ops(&self) -> Vec<Op> {
        self.store()
            .read_all()
            .unwrap()
            .into_iter()
            .map(|one| one.op)
            .collect()
    }

    fn wrote(&self, ops: Vec<Op>) {
        if !ops.is_empty() {
            self.store().append_batch_tagged(ops, false, false).unwrap();
        }
    }

    pub fn does(&self, op: Op) {
        self.wrote(vec![op]);
    }

    pub fn another_machine_does(&self, op: Op, aside: &Path) {
        Store::open(aside, tisty_core::DeviceId(PHONE.into()))
            .unwrap()
            .append(op)
            .unwrap();
        self.syncs_that_machine(aside);
    }

    pub fn lets_the_agent_in(&self) {
        tisty_core::agent::register(&self.paths).unwrap();
    }

    pub fn keeps_agents(&self) -> (Ulid, Ulid) {
        let root = self.makes_folder(
            tisty_core::agents::FOLDER,
            None,
            Some(tisty_core::agents::ICON),
        );
        let claude = self.makes_folder("Claude", Some(root), None);
        (root, claude)
    }

    pub fn makes_folder(&self, name: &str, parent: Option<Ulid>, icon: Option<&str>) -> Ulid {
        let id = Ulid::generate();
        self.wrote(vec![Op::FolderAdd {
            id,
            d: tisty_core::event::FolderAdd {
                name: name.into(),
                order: "a0".into(),
                parent,
                icon: icon.map(str::to_string),
                color: None,
                computer: None,
            },
        }]);
        id
    }

    pub fn makes_computer_folder(&self, name: &str, root: Ulid) -> Ulid {
        let id = Ulid::generate();
        let computer = self.device();
        self.wrote(vec![Op::FolderAdd {
            id,
            d: tisty_core::event::FolderAdd {
                name: name.into(),
                order: "a0".into(),
                parent: Some(root),
                icon: None,
                color: None,
                computer: Some(tisty_core::DeviceId(computer)),
            },
        }]);
        id
    }

    pub fn another_computer(&self) -> tisty_core::DeviceId {
        tisty_core::DeviceId(PHONE.into())
    }

    pub fn another_computer_makes_folder(&self, name: &str, root: Ulid, aside: &Path) -> Ulid {
        let id = Ulid::generate();
        let op = Op::FolderAdd {
            id,
            d: tisty_core::event::FolderAdd {
                name: name.into(),
                order: "a0".into(),
                parent: Some(root),
                icon: None,
                color: None,
                computer: Some(self.another_computer()),
            },
        };
        self.another_machine_does(op, aside);
        id
    }

    pub fn writes_doc_in(&self, body: &str, folder: Ulid) -> String {
        let config = Config::load_or_init(&self.paths).unwrap();
        let made = tisty_core::docs::create(&self.paths.docs(), &config.device_id, body).unwrap();
        self.wrote(vec![Op::DocAdd {
            id: Ulid::generate(),
            d: tisty_core::event::DocAdd {
                file: made.id.clone(),
                order: "a0".into(),
                said: Some(tisty_core::event::Said::of(body).agreed()),
                folder: Some(folder),
                ..Default::default()
            },
        }]);
        made.id
    }

    pub fn shuts_the_agent_out(&self) {
        tisty_core::agent::retire(&self.paths).unwrap();
    }

    pub fn lets_agents_be_asked(&self, on: bool) {
        let mut config = Config::load_or_init(&self.paths).unwrap();
        config.asks_open_task = (!on).then_some(false);
        config.save(&self.paths).unwrap();
    }

    pub fn takes_the_places_history(&self) {
        tisty_core::backup::set_aside(&self.paths, false).unwrap();
    }

    pub fn captures(&self, text: &str) -> TaskId {
        let read = tisty_nl::parse(text, &here(), "en");
        let plan = tisty_core::capture::plan(&self.state(), tisty_core::capture::Draft::from(read))
            .unwrap();
        self.wrote(plan.ops);
        plan.task
    }

    // A name taken already is refused, as the window refuses it.
    pub fn adds_list(&self, name: &str) {
        let state = self.state();
        if state
            .lists
            .values()
            .any(|one| one.name.eq_ignore_ascii_case(name))
        {
            return;
        }
        let order = state.next_list_order();
        self.wrote(vec![Op::ListAdd {
            id: Ulid::generate(),
            d: ListAdd {
                name: name.to_string(),
                order,
                color: None,
            },
        }]);
    }

    pub fn open(&self) -> String {
        let state = self.state();
        state
            .ordered_open()
            .iter()
            .filter(|task| !task.hidden)
            .map(|task| line_of(task))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn inbox(&self) -> String {
        let state = self.state();
        state
            .inbox()
            .filter(|task| !task.hidden)
            .map(line_of)
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn id_of(&self, title: &str) -> TaskId {
        self.state()
            .tasks
            .values()
            .find(|task| task.title == title)
            .unwrap_or_else(|| panic!("no task is called {title:?}"))
            .id
    }

    pub fn card(&self, id: TaskId) -> String {
        let state = self.state();
        let task = &state.tasks[&id];
        let mut said = vec![task.title.clone()];
        said.extend(task.source.clone());
        said.extend(task.description.clone());
        said.extend(task.steps.iter().map(|one| one.text.clone()));
        said.extend(task.log.iter().map(|one| one.body.clone()));
        said.join("\n")
    }

    // What the person wrote for the close in the round goes first, as the window does it.
    pub fn closes(&self, id: TaskId) {
        let mut store = self.store();
        let state = self.state();
        let closing = tisty_core::round::closing_words(&self.paths, &mut store, &state, id, None);
        self.wrote(closing.ops);
        let state = self.state();
        self.wrote(state.completing(id, here()));
        if let Some(said) = &closing.said {
            let state = self.state();
            tisty_core::round::round_cleared(&self.paths, &mut self.store(), &state, id, said);
        }
    }

    pub fn reopens(&self, id: TaskId) {
        let ops = self.state().reopening(id);
        self.wrote(ops);
    }

    // As a build before the diary was closed to `sum_up` let an agent do.
    pub fn finds_an_old_note_on(&self, file: &str, summary: &str) {
        let id = self
            .state()
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .id;
        self.wrote(vec![Op::DocGist {
            id,
            d: tisty_core::event::Gist {
                print: "print".into(),
                summary: summary.into(),
                notes: String::new(),
            },
        }]);
    }

    pub fn drops(&self, id: TaskId) {
        self.wrote(vec![Op::TaskDrop { id }]);
    }

    // What an agent that filed its own task and then dropped it (an older build) left in the log.
    pub fn drops_as_the_agent(&self, id: TaskId) {
        let agent = tisty_core::agent::registered(&self.paths)
            .unwrap()
            .expect("the agent is let in");
        Store::open(self.paths.store(), agent)
            .unwrap()
            .append(Op::TaskDrop { id })
            .unwrap();
    }

    // A note an agent wrote before notes had a limit (an older build), so it runs past it.
    pub fn notes_as_the_agent(&self, id: TaskId, body: &str) {
        let agent = tisty_core::agent::registered(&self.paths)
            .unwrap()
            .expect("the agent is let in");
        Store::open(self.paths.store(), agent)
            .unwrap()
            .append(Op::TaskLog {
                id,
                d: LogAdd::new(Ulid::generate(), body.to_string()),
            })
            .unwrap();
    }

    pub fn hides(&self, id: TaskId) {
        self.wrote(vec![Op::TaskHide { id }]);
    }

    pub fn erases(&self, id: TaskId) {
        let ops = tisty_core::task_docs::erased_with(&self.state(), id);
        self.wrote(ops);
    }

    pub fn describes(&self, id: TaskId, body: &str) {
        self.wrote(vec![Op::TaskDescribe {
            id,
            d: Body {
                body: Some(body.to_string()),
            },
        }]);
    }

    pub fn notes(&self, id: TaskId, body: &str) {
        self.wrote(vec![Op::TaskLog {
            id,
            d: LogAdd::new(Ulid::generate(), body.to_string()),
        }]);
    }

    pub fn adds_step(&self, id: TaskId, text: &str) {
        let order = {
            let state = self.state();
            tisty_core::order::last_of(state.tasks[&id].steps.iter().map(|s| s.order.as_str()))
        };
        self.wrote(vec![Op::StepAdd {
            id,
            d: StepAdd {
                step: Ulid::generate(),
                text: text.to_string(),
                order,
            },
        }]);
    }

    pub fn ticks(&self, id: TaskId, place: usize) {
        let step = self.state().tasks[&id].steps[place - 1].id;
        self.wrote(vec![Op::StepDone {
            id,
            d: StepRef { step },
        }]);
    }

    pub fn dates(&self, id: TaskId, day: &str) {
        let date = tisty_nl::parse_date(day, &here(), "en").unwrap();
        self.patches(
            id,
            TaskPatch {
                date: Some(Some(date)),
                ..TaskPatch::default()
            },
        );
    }

    pub fn tags(&self, id: TaskId, tag: &str) {
        let mut tags = self.state().tasks[&id].tags.clone();
        tags.push(Tag::written(tag).unwrap());
        self.patches(
            id,
            TaskPatch {
                tags: Some(tags),
                ..TaskPatch::default()
            },
        );
    }

    pub fn reads_as_a_story(&self, id: TaskId) {
        self.patches(
            id,
            TaskPatch {
                read_as: Some(Some(tisty_core::Reading::Story)),
                ..TaskPatch::default()
            },
        );
    }

    pub fn repeats(&self, id: TaskId, said: &str) {
        let read = tisty_nl::parse(&format!("· {said}"), &here(), "en");
        let over = read
            .repeat
            .unwrap_or_else(|| panic!("{said:?} is not a cadence"));
        self.patches(
            id,
            TaskPatch {
                repeat: Some(Some(over)),
                ..TaskPatch::default()
            },
        );
    }

    // Undo passes over what only settles and what was itself an undo, so the helper does too.
    pub fn takes_back_the_last(&self) {
        let mut store = self.store();
        let events = store.read_all().unwrap();
        let last = events
            .iter()
            .rposition(|one| &one.device == store.device() && !one.undo && !one.op.settles())
            .unwrap();
        let batch = events[last].batch;
        let mut state = State::default();
        let mut inverses = Vec::new();
        for (at, event) in events.iter().enumerate() {
            let wanted = match batch {
                Some(batch) => event.batch == Some(batch),
                None => at == last,
            };
            if wanted {
                inverses.push(tisty_core::inverse(event, &state).unwrap());
            }
            state.apply(event);
        }
        let ops = inverses.into_iter().rev().flatten().collect();
        store.append_batch_tagged(ops, true, false).unwrap();
    }

    pub fn adds_part(&self, whole: TaskId, title: &str) -> TaskId {
        let part = self.captures(title);
        self.wrote(vec![Op::TaskMove {
            id: part,
            d: tisty_core::event::TaskMove {
                part_of: Some(Some(whole)),
                ..Default::default()
            },
        }]);
        part
    }

    // The file first, then the log learns of it, as the window writes a new document.
    pub fn writes_doc(&self, body: &str) -> String {
        self.wrote_doc_on(body, None)
    }

    // As the window's new page does: it hangs under any document, a task's page too.
    pub fn hangs_page_under(&self, up: &str, body: &str) -> String {
        let up = self
            .state()
            .docs
            .values()
            .find(|one| one.file == up)
            .unwrap()
            .id;
        let config = Config::load_or_init(&self.paths).unwrap();
        let made = tisty_core::docs::create(&self.paths.docs(), &config.device_id, body).unwrap();
        self.wrote(vec![Op::DocAdd {
            id: Ulid::generate(),
            d: tisty_core::event::DocAdd {
                file: made.id.clone(),
                order: "a0".into(),
                page_of: Some(up),
                said: Some(tisty_core::event::Said::of(body)),
                ..Default::default()
            },
        }]);
        made.id
    }

    pub fn wrote_doc_days_ago(&self, body: &str, days: i64) -> String {
        let then = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days);
        self.wrote_doc_on(body, Some(then))
    }

    fn wrote_doc_on(&self, body: &str, then: Option<jiff::Timestamp>) -> String {
        let config = Config::load_or_init(&self.paths).unwrap();
        let made = tisty_core::docs::create(&self.paths.docs(), &config.device_id, body).unwrap();
        self.wrote(vec![Op::DocAdd {
            id: Ulid::generate(),
            d: tisty_core::event::DocAdd {
                file: made.id.clone(),
                order: "a0".into(),
                made: then,
                wrote: then,
                said: Some(tisty_core::event::Said::of(body)),
                ..Default::default()
            },
        }]);
        made.id
    }

    pub fn writes_in_the_diary(&self, date: jiff::civil::Date, text: &str) -> (String, String) {
        let config = Config::load_or_init(&self.paths).unwrap();
        let words = &tisty_core::diary::SPANISH;
        let maker = tisty_core::diary::Maker {
            root: &self.paths.docs(),
            device: &config.device_id,
            by: None,
            writer: &tisty_core::history::Writer::now(self.paths.data(), None),
        };
        let opened = tisty_core::diary::opened(&maker, &self.state(), date, words).unwrap();
        let tisty_core::diary::Opened::Ready(opening) = opened else {
            panic!("the diary did not open: {opened:?}");
        };
        self.wrote(opening.ops.clone());
        tisty_core::diary::named(
            &self.paths.docs(),
            &tisty_core::history::Writer::now(self.paths.data(), None),
            &opening,
        )
        .unwrap();
        let was = tisty_core::docs::read(&self.paths.docs(), &opening.page).unwrap();
        let now = tisty_core::diary::written_on(&was, date, words, text);
        tisty_core::docs::write(&self.paths.docs(), &opening.page, &now).unwrap();
        self.retells(&[&opening.book, &opening.page]);
        (opening.book, opening.page)
    }

    // As the window does after writing a body, so the log answers for what the paper round carries.
    fn retells(&self, files: &[&str]) {
        let state = self.state();
        let ops = files
            .iter()
            .filter_map(|file| {
                let kept = state.docs.values().find(|one| one.file == *file)?;
                let body = tisty_core::docs::read(&self.paths.docs(), file).ok()?;
                let said = tisty_core::event::Said::of(&body);
                said.news_for(kept).then_some(Op::DocSaid {
                    id: kept.id,
                    d: said,
                })
            })
            .collect();
        self.wrote(ops);
    }

    pub fn opens_the_diary_to_agents(&self, open: bool) {
        self.wrote(vec![Op::DiaryAgents { open }]);
    }

    // A word on a policy counts only from its cut, so it is dated past it and past all the log holds.
    fn after_the_cut(&self, op: Op) {
        let mut store = self.store();
        let newest = store
            .read_all()
            .unwrap()
            .iter()
            .map(|one| one.timestamp)
            .max();
        let cut = tisty_core::policy::POLICY_FROM + jiff::SignedDuration::from_mins(1);
        let at =
            newest.map_or(cut, |newest| newest.max(cut)) + jiff::SignedDuration::from_millis(1);
        let config = Config::load_or_init(&self.paths).unwrap();
        store
            .append_event(&tisty_core::Event::new(config.device_id, at, op))
            .unwrap();
    }

    pub fn sets_the_policy(&self, kind: &str, word: serde_json::Value) {
        self.after_the_cut(Op::DocPolicy(tisty_core::policy::Declared {
            kind: kind.into(),
            d: tisty_core::policy::Word::from(word),
        }));
    }

    pub fn the_asks(&self) -> Vec<(Ulid, tisty_core::policy::asks::Asked)> {
        self.state().asks.asked.into_iter().collect()
    }

    pub fn answers_the_ask(&self, id: Ulid, yes: bool, reach: tisty_core::policy::asks::Reach) {
        use tisty_core::policy::asks::{Answer, Asking, Step};
        self.after_the_cut(Op::DocAsk(Asking {
            id,
            d: Step::Answer(Answer { yes, reach }),
        }));
    }

    pub fn saves_doc(&self, file: &str, body: &str) {
        tisty_core::docs::write(&self.paths.docs(), file, body).unwrap();
    }

    pub fn rewrites_doc(&self, file: &str, body: &str) {
        self.writes_over(file, body, None);
        self.retells(&[file]);
    }

    pub fn rewrites_its_page(&self, id: TaskId, file: &str, body: &str) {
        let was = tisty_core::docs::read(&self.paths.docs(), file).unwrap();
        self.writes_over(file, body, None);
        self.wrote(tisty_core::paged::paged(id, &was, body));
        self.retells(&[file]);
    }

    fn writes_over(&self, file: &str, body: &str, via: Option<&str>) {
        let by = tisty_core::history::Writer::now(self.paths.data(), via.map(str::to_string));
        tisty_core::docs::write_by(&self.paths.docs(), &by, file, body).unwrap();
    }

    pub fn another_machine_writes(&self, file: &str, body: &str, via: Option<&str>, aside: &Path) {
        let id = self
            .state()
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .id;
        Store::open(aside, tisty_core::DeviceId(PHONE.into()))
            .unwrap()
            .speaking_through(via.map(str::to_string))
            .append(Op::DocSaid {
                id,
                d: tisty_core::event::Said::of(body),
            })
            .unwrap();
    }

    pub fn takes_in_what_that_machine_wrote(&self, file: &str, body: &str, via: Option<&str>) {
        self.writes_over(file, body, via);
    }

    pub fn names_that_machine(&self, name: &str, aside: &Path) {
        Store::open(aside, tisty_core::DeviceId(PHONE.into()))
            .unwrap()
            .append(Op::DeviceNamed {
                d: tisty_core::DeviceId(PHONE.into()),
                name: name.into(),
                os: None,
            })
            .unwrap();
    }

    // The window tells the trail which sections of a task's page it wrote in, as it saves.
    pub fn writes_on_its_page(&self, id: TaskId, file: &str, body: &str) {
        let was = tisty_core::docs::read(&self.paths.docs(), file).unwrap();
        self.saves_doc(file, body);
        self.wrote(tisty_core::paged::paged(id, &was, body));
    }

    pub fn locks_doc(&self, file: &str) {
        let id = self
            .state()
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .id;
        self.wrote(vec![Op::DocLock { id }]);
    }

    // A folder where the file was is a disk that will not take the page, whatever the platform.
    pub fn leaves_doc_unwritable(&self, file: &str) {
        let at = tisty_core::docs::resolve(&self.paths.docs(), file).unwrap();
        std::fs::remove_file(&at).unwrap();
        std::fs::create_dir(&at).unwrap();
    }

    pub fn captures_on_a_machine_not_synced_yet(&self, text: &str, aside: &Path) -> TaskId {
        let read = tisty_nl::parse(text, &here(), "en");
        let plan = tisty_core::capture::plan(&self.state(), tisty_core::capture::Draft::from(read))
            .unwrap();
        Store::open(aside, tisty_core::DeviceId(PHONE.into()))
            .unwrap()
            .append_batch(plan.ops)
            .unwrap();
        plan.task
    }

    pub fn syncs_that_machine(&self, aside: &Path) {
        let into = self.paths.store().join(PHONE);
        std::fs::create_dir_all(&into).unwrap();
        for one in std::fs::read_dir(aside.join(PHONE)).unwrap() {
            let one = one.unwrap().path();
            std::fs::copy(&one, into.join(one.file_name().unwrap())).unwrap();
        }
    }

    pub fn takes_an_edit_signed_by(&self, file: &str, body: &str, hand: &str) {
        let id = self
            .state()
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .id;
        self.saves_doc(file, body);
        self.wrote(vec![Op::DocSaid {
            id,
            d: tisty_core::event::Said::of(body).by(Some(hand.to_string())),
        }]);
    }

    pub fn leaves_an_agent_s_note(&self) {
        self.wrote(vec![Op::DocGist {
            id: Ulid::generate(),
            d: tisty_core::event::Gist {
                print: "print".into(),
                summary: "what the document says".into(),
                notes: String::new(),
            },
        }]);
    }

    pub fn names_who_signs_and_seals(&self) {
        let root = tisty_share_proto::identity::Root::from_bytes(&[3; 32]);
        let key = tisty_share_proto::identity::ShareKey::from_bytes(&[4; 32]);
        let left = tisty_share_proto::identity::ShareKey::from_bytes(&[5; 32]);
        let now = jiff::Timestamp::now();
        self.wrote(vec![
            Op::ShareKey { p: key.shown() },
            Op::ShareCertified {
                c: root.certify(&key.public(), now),
            },
            Op::ShareRevoked {
                r: root.revoke(&left.public(), now),
                machine: false,
            },
            Op::CloudSealed {
                s: tisty_core::moved::store_of(self.paths.data()),
                k: None,
            },
        ]);
    }

    fn patches(&self, id: TaskId, d: TaskPatch) {
        self.wrote(vec![Op::TaskUpdate { id, d }]);
    }

    pub fn attaches(&self, id: TaskId, from: &Path) {
        let config = Config::load_or_init(&self.paths).unwrap();
        let kept =
            tisty_core::attach::keep(from, self.paths.data(), config.copies_up_to()).unwrap();
        let named = tisty_core::attach::called(from, None);
        let body = tisty_core::attach::journalled(&kept, &named, from, "kept from {{path}}");
        self.wrote(vec![
            kept.told(tisty_core::attach::Via::Window),
            Op::TaskLog {
                id,
                d: LogAdd::new(Ulid::generate(), body),
            },
        ]);
    }
}

impl Person {
    pub fn device(&self) -> String {
        Config::load_or_init(&self.paths).unwrap().device_id.0
    }

    pub fn shares_through(&self, folder: &Path) {
        let mut config = Config::load_or_init(&self.paths).unwrap();
        config.sync = Some(tisty_core::config::Sync::folder(folder));
        config.save(&self.paths).unwrap();
    }

    pub fn syncs(&self) -> Result<(), String> {
        let config = Config::load_or_init(&self.paths).unwrap();
        let via = tisty_carrier::chosen(config.sync.as_ref())
            .carrier
            .ok_or("no way of syncing is chosen")?;
        let state = self.state();
        let alive: Vec<String> = state.docs.values().map(|one| one.file.clone()).collect();
        let mut quiet = |_: tisty_carrier::Reached| {};
        let moved = via
            .carry(
                &tisty_carrier::Here::of(&self.paths, &config),
                tisty_carrier::Round {
                    way: tisty_carrier::Way::Both,
                    alive: &alive,
                    holds: config.holds(),
                    saying: &mut quiet,
                },
            )
            .map_err(|trouble| format!("{trouble:?}"))?;
        let mut ops: Vec<Op> = moved
            .let_go
            .iter()
            .map(|at| Op::AttachLetGo { d: at.clone() })
            .collect();
        ops.extend(
            moved
                .took_in
                .iter()
                .map(|(at, sha256, bytes)| Op::AttachKept {
                    d: tisty_core::event::Held::of(at.clone(), sha256.clone(), *bytes),
                }),
        );
        self.wrote(ops);
        if moved.brought > 0 {
            let state = self.state();
            self.wrote(tisty_core::tidy::settling_what_arrived(
                &self.paths,
                &state,
                &moved.arrived,
            ));
        }
        // After the round, as the window does: a store that wrote nothing yet still takes in the place's.
        self.seated(&config.device_id);
        Ok(())
    }

    fn seated(&self, who: &tisty_core::DeviceId) {
        let Some(shown) = tisty_core::signing::mine(&self.paths, who)
            .as_ref()
            .map(tisty_core::signing::shown)
        else {
            return;
        };
        tisty_core::vouched::confirm(self.paths.data(), who, &shown);
        let state = self.state();
        let starting = !state.keys.contains_key(who);
        if starting {
            tisty_core::vouched::confirm_each(self.paths.data(), &state.keys);
        }
        match (state.devices.contains(who), starting) {
            (true, true) => self.wrote(vec![Op::DeviceKey {
                d: who.clone(),
                p: shown,
            }]),
            (true, false) => {}
            (false, _) => self.wrote(vec![Op::DeviceJoin {
                d: who.clone(),
                k: Some(tisty_core::DeviceKind::Machine),
                p: Some(shown),
            }]),
        }
    }
}

fn line_of(task: &tisty_core::Task) -> String {
    std::iter::once(task.title.clone())
        .chain(task.tags.iter().map(|tag| format!("#{tag}")))
        .collect::<Vec<_>>()
        .join(" ")
}
