use std::path::Path;

use jiff::civil::Date;
use tisty_core::event::{
    Body, DocAdd, FolderAdd, ListAdd, LogAdd, PageChange, Paged, RecordAdd, Resolve, Said, StepAdd,
    StepRef, TaskAdd,
};
use tisty_core::history::Writer;
use tisty_core::model::{
    AGENT_TAG, Cadence, DateSpec, ListId, Priority, RecordKind, RecordStage, Repeat, Tag, TaskId,
    Unit,
};
use tisty_core::{Config, DeviceId, DeviceKind, Op, Paths, State, Store, signing, vouched};

use crate::words::{self, Rng};

pub const ZONE: &str = "America/Santiago";
const AGENT_VIA: &str = "claude-code";
const FLUSH_AT: usize = 4_000;
const LISTS: &[&str] = &[
    "Trabajo", "Casa", "Salud", "Finanzas", "Mascotas", "Viajes", "Proyecto", "Familia", "Compras",
    "Estudio", "Personal", "Varios",
];
const TAGS: &[&str] = &[
    "urgente", "espera", "llamar", "compras", "revisar", "idea", "ci", "sync", "docs", "casa",
    "oficina", "pago", "viaje", "salud", "lectura",
];

#[derive(Clone, Copy, Debug)]
pub struct Sowing {
    pub open: usize,
    pub closed: usize,
    pub docs: usize,
    pub big_doc_bytes: usize,
    pub seed: u64,
}

impl Sowing {
    pub fn of(open: usize) -> Self {
        Self {
            open,
            closed: open,
            docs: (open * 3 / 10).max(10),
            big_doc_bytes: 200 * 1024,
            seed: 0x7157_6A06_E202_6000,
        }
    }
}

pub struct Sown {
    pub paths: Paths,
    pub machine: DeviceId,
    pub agent: DeviceId,
    pub big_doc: String,
    pub small_doc: String,
    pub person_open: Vec<TaskId>,
    pub agent_open: Vec<TaskId>,
    pub today: Date,
}

struct Hands {
    machine: Store,
    agent: Store,
    mine: Vec<Op>,
    theirs: Vec<Op>,
}

impl Hands {
    fn by(&mut self, agent: bool) -> &mut Vec<Op> {
        if agent {
            &mut self.theirs
        } else {
            &mut self.mine
        }
    }

    fn flush(&mut self, at_least: usize) -> tisty_core::Result<()> {
        if self.mine.len() >= at_least.max(1) {
            self.machine.append_batch(std::mem::take(&mut self.mine))?;
        }
        if self.theirs.len() >= at_least.max(1) {
            self.agent.append_batch(std::mem::take(&mut self.theirs))?;
        }
        Ok(())
    }
}

struct Field<'a> {
    rng: Rng,
    today: Date,
    lists: Vec<ListId>,
    hands: Hands,
    paths: &'a Paths,
    agent: DeviceId,
    made: usize,
    person_open: Vec<TaskId>,
    agent_open: Vec<TaskId>,
    closed: Vec<TaskId>,
}

pub fn paths_under(root: &Path) -> Paths {
    Paths::new(root.join("data"), root.join("config"))
}

pub fn sow(root: &Path, sowing: &Sowing, today: Date) -> tisty_core::Result<Sown> {
    let paths = paths_under(root);
    let (machine, agent, hands) = devices(&paths)?;
    let mut field = Field {
        rng: Rng::new(sowing.seed),
        today,
        lists: Vec::new(),
        hands,
        paths: &paths,
        agent: agent.clone(),
        made: 0,
        person_open: Vec::new(),
        agent_open: Vec::new(),
        closed: Vec::new(),
    };
    field.lists();
    field.open_tasks(sowing.open)?;
    field.closed_tasks(sowing.closed)?;
    field.series((sowing.open / 50).max(2), 12)?;
    let (big_doc, small_doc) = field.docs(sowing)?;
    field.hands.flush(0)?;
    field.pages_and_records()?;
    field.hands.flush(0)?;
    Ok(Sown {
        person_open: field.person_open,
        agent_open: field.agent_open,
        paths: paths.clone(),
        machine,
        agent,
        big_doc,
        small_doc,
        today,
    })
}

fn devices(paths: &Paths) -> tisty_core::Result<(DeviceId, DeviceId, Hands)> {
    let mut config = Config::load_or_init(paths)?;
    let machine = config.device_id.clone();
    let agent = DeviceId(tisty_core::config::new_device_id());
    let machine_key = signing::mine(paths, &machine);
    let agent_key = signing::mine(paths, &agent);
    config.locale = Some("es".into());
    config.agent_id = Some(agent.clone());
    config.agent_vouched = Some(agent.clone());
    config.save(paths)?;
    for (who, key) in [(&machine, &machine_key), (&agent, &agent_key)] {
        if let Some(key) = key {
            vouched::confirm(paths.data(), who, &signing::shown(key));
        }
    }
    let mut hands = Hands {
        machine: Store::open(paths.store(), machine.clone())?.signing_with(machine_key.clone()),
        agent: Store::open(paths.store(), agent.clone())?
            .signing_with(agent_key.clone())
            .speaking_through(Some(AGENT_VIA.into())),
        mine: Vec::new(),
        theirs: Vec::new(),
    };
    hands.machine.append_batch(vec![Op::DeviceJoin {
        d: machine.clone(),
        k: Some(DeviceKind::Machine),
        p: machine_key.as_ref().map(signing::shown),
    }])?;
    hands.agent.append_batch(vec![
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(DeviceKind::Agent),
            p: agent_key.as_ref().map(signing::shown),
        },
        Op::DeviceHost {
            d: agent.clone(),
            of: machine.clone(),
            p: None,
        },
    ])?;
    hands.machine.append_batch(vec![Op::DeviceHost {
        d: agent.clone(),
        of: machine.clone(),
        p: agent_key.as_ref().map(signing::shown),
    }])?;
    Ok((machine, agent, hands))
}

impl Field<'_> {
    fn id(&mut self) -> ulid::Ulid {
        self.made += 1;
        self.rng.ulid(1_780_000_000_000 + self.made as u64)
    }

    fn lists(&mut self) {
        for (n, name) in LISTS.iter().enumerate() {
            let id = self.id();
            self.lists.push(id);
            self.hands.mine.push(Op::ListAdd {
                id,
                d: ListAdd {
                    name: (*name).to_string(),
                    order: format!("a{n:03}"),
                    color: None,
                },
            });
        }
    }

    fn docs(&mut self, sowing: &Sowing) -> tisty_core::Result<(String, String)> {
        let root = self.paths.docs();
        let data = self.paths.data().to_path_buf();
        let by = Writer::now(&data, None);
        let device = self.hands.machine.device().clone();
        let mut folders = Vec::new();
        for n in 0..10 {
            let id = self.id();
            folders.push(id);
            self.hands.mine.push(Op::FolderAdd {
                id,
                d: FolderAdd {
                    name: format!("Carpeta {n}"),
                    order: format!("a{n:03}"),
                    parent: None,
                    icon: None,
                    color: None,
                    computer: None,
                },
            });
        }
        let pool = (sowing.docs * 6 / 10).max(5);
        let wrote = |field: &mut Self, title: &str, bytes: usize, n: usize| {
            let mother = (n > 1 && field.rng.chance(25) && !field.closed.is_empty())
                .then(|| *field.rng.pick(&field.closed));
            let front = mother.map_or(String::new(), |id| {
                format!("---\n{}: {id}\n---\n\n", tisty_core::task_docs::WITH_KEY)
            });
            let mut body = front + &words::page(&mut field.rng, title, bytes);
            let tagged: Vec<String> = (0..field.rng.range(1, 4))
                .map(|_| format!("#tema-{}", field.rng.range(1, pool)))
                .collect();
            body.push_str(&format!("\nEtiquetas: {}\n", tagged.join(" ")));
            let made = tisty_core::docs::create_by(&root, &by, &device, &body)?;
            let id = field.id();
            field.hands.mine.push(Op::DocAdd {
                id,
                d: DocAdd {
                    file: made.id.clone(),
                    order: format!("a{n:05}"),
                    said: Some(Said::of(&body)),
                    folder: Some(folders[n % folders.len()]),
                    ..DocAdd::default()
                },
            });
            tisty_core::Result::Ok(made.id)
        };
        let big = wrote(self, "Documento grande", sowing.big_doc_bytes, 0)?;
        let small = wrote(self, "Documento corto", 2 * 1024, 1)?;
        for n in 2..sowing.docs {
            let bytes = self.rng.range(1, 8) * 1024;
            let title = format!("Documento {n}");
            wrote(self, &title, bytes, n)?;
        }
        Ok((big, small))
    }

    fn date(&mut self) -> Option<DateSpec> {
        let offset: i64 = match self.rng.range(1, 100) {
            1..=20 => -(self.rng.range(1, 40) as i64),
            21..=26 => 0,
            27..=45 => self.rng.range(1, 6) as i64,
            46..=65 => self.rng.range(7, 80) as i64,
            _ => return None,
        };
        let day = self
            .today
            .checked_add(jiff::Span::new().days(offset))
            .ok()?;
        Some(match self.rng.chance(40) {
            true => DateSpec::fixed(day.at(*self.rng.pick(&[9, 12, 17]), 0, 0, 0), ZONE),
            false => DateSpec::all_day(day, ZONE),
        })
    }

    fn added(&mut self, agent: bool, part_of: Option<TaskId>) -> TaskId {
        let id = self.id();
        let n = self.made;
        let mut add = TaskAdd::new(words::title(&mut self.rng, n), format!("a{n:07}"));
        add.list = Some(*self.rng.pick(&self.lists));
        add.date = self.date();
        add.priority = self.rng.chance(35).then(|| {
            *self
                .rng
                .pick(&[Priority::Do, Priority::Decide, Priority::Delegate])
        });
        add.part_of = part_of;
        for _ in 0..self.rng.range(0, 3) {
            if let Ok(tag) = Tag::new(self.rng.pick(TAGS)) {
                add.tags.push(tag);
            }
        }
        add.tags.dedup();
        if agent && let Ok(tag) = Tag::new(AGENT_TAG) {
            add.tags.insert(0, tag);
        }
        self.hands.by(agent).push(Op::TaskAdd { id, d: add });
        id
    }

    fn in_progress(&mut self, id: TaskId, agent: bool) {
        if self.rng.chance(60) {
            let bytes = self.rng.range(100, 2_000);
            let body = words::prose(&mut self.rng, bytes);
            self.hands.by(agent).push(Op::TaskDescribe {
                id,
                d: Body { body: Some(body) },
            });
        }
        let count = self.rng.range(2, 8);
        let ticked = self.rng.range(1, count - 1);
        let mut steps = Vec::new();
        for n in 0..count {
            let step = self.id();
            steps.push(step);
            let text = words::sentence(&mut self.rng);
            self.hands.by(agent).push(Op::StepAdd {
                id,
                d: StepAdd {
                    step,
                    text,
                    order: format!("a{n:03}"),
                },
            });
        }
        for step in steps.into_iter().take(ticked) {
            self.hands.by(agent).push(Op::StepDone {
                id,
                d: StepRef { step },
            });
        }
        let notes = match agent {
            true => self.rng.range(2, 6),
            false => self.rng.range(0, 3),
        };
        for _ in 0..notes {
            let entry = self.id();
            let body = match agent {
                true => {
                    let bytes = self.rng.range(800, 3_000);
                    words::agent_note(&mut self.rng, bytes)
                }
                false => words::sentence(&mut self.rng),
            };
            self.hands.by(agent).push(Op::TaskLog {
                id,
                d: LogAdd::new(entry, body).in_zone(Some(ZONE.into())),
            });
        }
    }

    fn open_tasks(&mut self, open: usize) -> tisty_core::Result<()> {
        let mut made = 0;
        while made < open {
            let agent = self.rng.chance(30);
            let mother = self.added(agent, None);
            self.in_progress(mother, agent);
            made += 1;
            if self.rng.chance(10) {
                for _ in 0..self.rng.range(2, 4).min(open.saturating_sub(made)) {
                    let part = self.added(agent, Some(mother));
                    self.in_progress(part, agent);
                    self.kept(part, agent);
                    made += 1;
                }
            }
            self.kept(mother, agent);
            self.hands.flush(FLUSH_AT)?;
        }
        Ok(())
    }

    fn kept(&mut self, id: TaskId, agent: bool) {
        match agent {
            true => self.agent_open.push(id),
            false => self.person_open.push(id),
        }
    }

    fn closed_tasks(&mut self, closed: usize) -> tisty_core::Result<()> {
        for _ in 0..closed {
            let id = self.added(false, None);
            for n in 0..self.rng.range(0, 3) {
                let step = self.id();
                let text = words::sentence(&mut self.rng);
                self.hands.mine.push(Op::StepAdd {
                    id,
                    d: StepAdd {
                        step,
                        text,
                        order: format!("a{n:03}"),
                    },
                });
                self.hands.mine.push(Op::StepDone {
                    id,
                    d: StepRef { step },
                });
            }
            match self.rng.chance(90) {
                true => {
                    self.hands.mine.push(Op::TaskDone { id, filled: false });
                    self.closed.push(id);
                }
                false => self.hands.mine.push(Op::TaskDrop { id }),
            }
            self.hands.flush(FLUSH_AT)?;
        }
        Ok(())
    }

    fn series(&mut self, count: usize, turns: usize) -> tisty_core::Result<()> {
        let every = Cadence {
            every: 1,
            unit: Unit::Week,
        };
        for _ in 0..count {
            let mut previous: Option<TaskId> = None;
            for turn in 0..turns {
                let id = self.id();
                let n = self.made;
                let mut add = TaskAdd::new(words::title(&mut self.rng, n), format!("r{n:07}"));
                add.list = Some(*self.rng.pick(&self.lists));
                add.repeat = Some(Repeat::due(every));
                add.after = previous;
                let back = i64::try_from(turns - turn).unwrap_or(0) * 7;
                add.date = self
                    .today
                    .checked_sub(jiff::Span::new().days(back))
                    .ok()
                    .map(|day| DateSpec::all_day(day, ZONE));
                self.hands.mine.push(Op::TaskAdd { id, d: add });
                if turn + 1 < turns {
                    self.hands.mine.push(Op::TaskDone { id, filled: false });
                    self.closed.push(id);
                }
                previous = Some(id);
            }
            self.hands.flush(FLUSH_AT)?;
        }
        Ok(())
    }

    fn pages_and_records(&mut self) -> tisty_core::Result<()> {
        let state = State::replay(&tisty_core::store::read_all(self.paths.store())?);
        let root = self.paths.docs();
        let data = self.paths.data().to_path_buf();
        let by = Writer::now(&data, Some(AGENT_VIA.into()));
        for id in self.agent_open.clone() {
            let Some(task) = state.tasks.get(&id) else {
                continue;
            };
            if self.rng.chance(40) {
                let first = match self.rng.chance(12) {
                    true => "Bloqueada: espera una respuesta".to_string(),
                    false => words::sentence(&mut self.rng),
                };
                let words_now = format!("{first}\n\n{}", words::prose(&mut self.rng, 600));
                let opened = tisty_core::task_docs::opened(
                    &state,
                    id,
                    tisty_core::task_docs::template(task, Some("es")),
                );
                let body = tisty_core::task_state::stated(&opened, &words_now, "es");
                let (page, _) = tisty_core::task_docs::made_with(
                    &root,
                    &by,
                    &state,
                    id,
                    &body,
                    Some("Claude".into()),
                )?;
                let section = tisty_core::task_state::heading_in(&body)
                    .unwrap_or("Estado")
                    .to_string();
                self.hands.theirs.push(page);
                self.hands.theirs.push(Op::TaskPaged {
                    id,
                    d: Paged {
                        section,
                        change: PageChange::Added,
                    },
                });
            }
            if self.rng.chance(30) {
                let record = self.id();
                let kind =
                    *self
                        .rng
                        .pick(&[RecordKind::Pr, RecordKind::Issue, RecordKind::Pending]);
                let stage = match kind {
                    RecordKind::Pr => *self.rng.pick(&[RecordStage::Open, RecordStage::Merged]),
                    _ => RecordStage::Open,
                };
                let title = words::sentence(&mut self.rng);
                self.hands.theirs.push(Op::TaskRecord {
                    id,
                    d: RecordAdd::new(record, kind, title, stage),
                });
            }
            if self.rng.chance(3) {
                let entry = self.id();
                self.hands.theirs.push(Op::TaskLog {
                    id,
                    d: LogAdd::new(entry, "Listo, revisado.").in_zone(Some(ZONE.into())),
                });
                self.hands.theirs.push(Op::TaskResolve {
                    id,
                    d: Resolve::new(entry)
                        .said_by(jiff::Timestamp::now(), self.agent.clone())
                        .through(Some(AGENT_VIA.into())),
                });
            }
            self.hands.flush(FLUSH_AT)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "sow_test.rs"]
mod tests;
