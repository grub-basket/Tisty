use super::*;
use crate::{Holds, Way, carry_telling};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use tisty_core::event::{DeviceId, DocAdd, Said};
use tisty_core::{Op, Store};
use ulid::Ulid;

const DEVICE: &str = "dev_a";
const UNRELATED: u64 = 1;

fn text(id: &str, tag: char) -> String {
    format!("# Nota {id}\n\nlo escrito {tag}\n")
}

fn ago(secs: u64) -> SystemTime {
    SystemTime::now() - Duration::from_secs(secs)
}

fn stamp(at: &Path, when: SystemTime) {
    std::fs::File::options()
        .write(true)
        .open(at)
        .unwrap()
        .set_modified(when)
        .unwrap();
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .map(|one| one.unwrap().path())
        .filter(|one| one.is_file())
        .collect()
}

fn link(target: &Path, at: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, at).is_ok()
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, at).is_ok()
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (target, at);
        false
    }
}

#[derive(Debug, PartialEq)]
struct Out {
    rounds: Vec<String>,
    files: BTreeMap<String, String>,
}

struct Rig {
    root: PathBuf,
    data: PathBuf,
    shared: PathBuf,
    fresh: bool,
    ids: RefCell<Vec<String>>,
    ulids: RefCell<BTreeMap<String, Ulid>>,
    rounds: RefCell<Vec<String>>,
    looks: RefCell<Vec<u64>>,
}

impl Rig {
    fn new(root: &Path, fresh: bool, many: usize) -> Self {
        let rig = Self {
            root: root.to_path_buf(),
            data: root.join("data"),
            shared: root.join("shared"),
            fresh,
            ids: RefCell::default(),
            ulids: RefCell::default(),
            rounds: RefCell::default(),
            looks: RefCell::default(),
        };
        std::fs::create_dir_all(&rig.shared).unwrap();
        for n in 1..=many {
            rig.add(&format!("{DEVICE}-{n:04}"));
        }
        rig
    }

    fn add(&self, id: &str) {
        let ulid = Ulid::generate();
        self.say(Op::DocAdd {
            id: ulid,
            d: DocAdd {
                file: id.to_string(),
                order: "a0".into(),
                ..DocAdd::default()
            },
        });
        tisty_core::docs::write(&self.data.join(PAPERS), id, &text(id, 'a')).unwrap();
        self.ids.borrow_mut().push(id.to_string());
        self.ulids.borrow_mut().insert(id.to_string(), ulid);
    }

    fn say(&self, op: Op) {
        let whose = DeviceId(DEVICE.into());
        let paths = tisty_core::Paths::new(self.data.clone(), self.data.join("config"));
        let key = tisty_core::signing::mine(&paths, &whose);
        if let Some(shown) = key.as_ref().map(tisty_core::signing::shown) {
            std::fs::create_dir_all(&self.data).unwrap();
            tisty_core::vouched::confirm(&self.data, &whose, &shown);
        }
        Store::open(self.data.join("store"), whose)
            .unwrap()
            .signing_with(key)
            .append(op)
            .unwrap();
    }

    fn id(&self, at: usize) -> String {
        self.ids.borrow()[at].clone()
    }

    fn here(&self, id: &str) -> PathBuf {
        self.data.join(PAPERS).join(format!("{id}.md"))
    }

    fn there(&self, id: &str) -> PathBuf {
        self.shared.join(PAPERS).join(format!("{id}.md"))
    }

    fn base(&self, id: &str) -> PathBuf {
        self.data.join("carried").join(format!("{id}.md"))
    }

    fn memo(&self) -> PathBuf {
        self.data.join(MEMO)
    }

    fn round_as(&self, dest: &Path, way: Way) {
        if self.fresh {
            let _ = std::fs::remove_file(self.memo());
        }
        tisty_core::counting::looks_from_now();
        let done = carry_telling(
            &self.data,
            Some(&self.data.with_file_name("cache")),
            DEVICE,
            dest,
            way,
            &[],
            Holds::Everywhere,
            &mut |_| {},
        );
        self.looks
            .borrow_mut()
            .push(tisty_core::counting::looks_from_now());
        self.rounds.borrow_mut().push(format!("{done:?}"));
    }

    fn round(&self) -> u64 {
        self.round_as(&self.shared, Way::Both);
        *self.looks.borrow().last().unwrap()
    }

    fn age(&self) {
        let long_ago = ago(30);
        for dir in [
            self.data.join(PAPERS),
            self.shared.join(PAPERS),
            self.data.join("carried"),
        ] {
            for at in files_under(&dir) {
                stamp(&at, long_ago);
            }
        }
    }

    fn listed(&self) -> Vec<String> {
        std::fs::read_to_string(self.memo())
            .unwrap_or_default()
            .lines()
            .skip(3)
            .filter_map(|line| line.split_once('\t').map(|(id, _)| id.to_string()))
            .collect()
    }

    fn at(&self) -> u64 {
        std::fs::read_to_string(self.memo())
            .unwrap()
            .lines()
            .nth(2)
            .unwrap()
            .parse()
            .unwrap()
    }

    fn rewrite(&self, change: impl Fn(&mut Vec<String>)) {
        let said = std::fs::read_to_string(self.memo()).unwrap();
        let mut lines: Vec<String> = said.lines().map(str::to_string).collect();
        change(&mut lines);
        std::fs::write(self.memo(), lines.join("\n") + "\n").unwrap();
    }

    fn settled(&self) {
        self.round();
        self.round();
        self.age();
        self.round();
        let skipping = self.round();
        if !self.fresh {
            assert_eq!(
                self.listed(),
                *self.ids.borrow(),
                "the settled documents were not recorded"
            );
            assert_eq!(skipping, UNRELATED, "a recorded document was read again");
        }
    }

    fn full(&self) -> u64 {
        let _ = std::fs::remove_file(self.memo());
        self.round()
    }

    fn put(&self, at: &Path, body: &str, secs_ago: u64) {
        std::fs::write(at, body).unwrap();
        stamp(at, ago(secs_ago));
    }

    fn out(&self) -> Out {
        let mut files = BTreeMap::new();
        for dir in [
            self.data.join(PAPERS),
            self.shared.join(PAPERS),
            self.data.join("carried"),
        ] {
            for at in files_under(&dir) {
                let named = at.file_name().unwrap().to_string_lossy().into_owned();
                if named.ends_with(".lock") {
                    continue;
                }
                let place = at.strip_prefix(&self.root).unwrap().display().to_string();
                files.insert(
                    place,
                    String::from_utf8_lossy(&std::fs::read(&at).unwrap()).into_owned(),
                );
            }
        }
        let said = self.data.join("carried.json");
        files.insert(
            "carried.json".into(),
            without_volume_stamps(&std::fs::read_to_string(said).unwrap_or_default()),
        );
        Out {
            rounds: self.rounds.borrow().clone(),
            files,
        }
    }
}

fn without_volume_stamps(said: &str) -> String {
    let mut left = said;
    let mut kept = String::new();
    while let Some(at) = left.find("\"up_to\":\"") {
        let from = at + "\"up_to\":\"".len();
        kept.push_str(&left[..from]);
        let cut = left[from..].find("\\n").map_or(0, |n| n + 2);
        left = &left[from + cut..];
    }
    kept + left
}

fn wipe(root: &Path) {
    for one in std::fs::read_dir(root).unwrap() {
        let at = one.unwrap().path();
        if at.is_dir() {
            std::fs::remove_dir_all(&at).unwrap();
        } else {
            std::fs::remove_file(&at).unwrap();
        }
    }
}

fn twin(many: usize, scene: impl Fn(&Rig)) -> (Out, Vec<u64>, Vec<u64>) {
    let room = tempfile::tempdir().unwrap();
    let mut seen = Vec::new();
    for fresh in [false, true] {
        wipe(room.path());
        let rig = Rig::new(room.path(), fresh, many);
        scene(&rig);
        seen.push((rig.out(), rig.looks.borrow().clone()));
    }
    let (without, plain) = seen.pop().unwrap();
    let (with, leaning) = seen.pop().unwrap();
    assert_eq!(
        with.rounds, without.rounds,
        "the memo changed what a round moved"
    );
    assert_eq!(
        with.files, without.files,
        "the memo changed what was left on disk"
    );
    (with, leaning, plain)
}

fn noticed(many: usize, change: impl Fn(&Rig)) {
    let (_, leaning, plain) = twin(many, |rig| {
        rig.settled();
        change(rig);
        rig.round();
    });
    let (with, without) = (*leaning.last().unwrap(), *plain.last().unwrap());
    assert!(with > 0, "the changed document was not read");
    assert!(
        with < without,
        "the others were read too ({with} against {without})"
    );
}

#[test]
fn settled_documents_are_recorded_and_the_next_round_does_not_read_them() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();

    let said = std::fs::read_to_string(rig.memo()).unwrap();
    assert!(said.starts_with(&format!("{SHAPE}\n")));
    assert_eq!(rig.listed().len(), 4);
    assert_eq!(rig.round(), UNRELATED);
    assert!(rig.full() > 0);
    assert_eq!(
        rig.listed().len(),
        4,
        "reading everything again lost the record"
    );
}

#[test]
fn a_run_of_edits_ends_the_same_with_the_memo_as_without_it() {
    let (with, leaning, plain) = twin(4, |rig| {
        rig.settled();
        let (a, b, c) = (rig.id(0), rig.id(1), rig.id(2));
        rig.put(&rig.here(&a), &text(&a, 'b'), 20);
        rig.round();
        rig.age();
        rig.round();
        rig.put(&rig.there(&b), &text(&b, 'c'), 20);
        rig.round();
        rig.age();
        rig.round();
        rig.round();
        std::fs::remove_file(rig.here(&c)).unwrap();
        rig.round();
        rig.age();
        rig.round();
        rig.round();
        rig.put(
            &rig.here(&b),
            "# otra cosa\n\nmucho mas largo que antes\n",
            20,
        );
        rig.put(&rig.there(&b), "# y otra\n\ndistinta tambien\n", 15);
        rig.round();
        rig.age();
        rig.round();
        rig.round();
    });

    assert!(!with.files.is_empty());
    assert!(
        leaning.iter().sum::<u64>() < plain.iter().sum::<u64>(),
        "the memo never skipped anything"
    );
}

#[test]
fn a_same_length_edit_here_behind_the_memo_is_sent() {
    noticed(4, |rig| {
        let id = rig.id(0);
        rig.put(&rig.here(&id), &text(&id, 'b'), 20);
    });
}

#[test]
fn a_same_length_edit_in_the_folder_behind_the_memo_is_brought_home() {
    noticed(4, |rig| {
        let id = rig.id(1);
        rig.put(&rig.there(&id), &text(&id, 'b'), 20);
    });
}

#[test]
fn a_same_length_edit_of_the_base_behind_the_memo_is_mended() {
    noticed(4, |rig| {
        let id = rig.id(2);
        rig.put(&rig.base(&id), &text(&id, 'b'), 20);
    });
}

#[test]
fn a_document_deleted_here_behind_the_memo_is_not_left_missing() {
    noticed(4, |rig| std::fs::remove_file(rig.here(&rig.id(0))).unwrap());
}

#[test]
fn a_document_deleted_in_the_folder_behind_the_memo_is_not_left_missing() {
    noticed(4, |rig| {
        std::fs::remove_file(rig.there(&rig.id(0))).unwrap()
    });
}

#[test]
fn a_base_deleted_behind_the_memo_is_written_again() {
    noticed(4, |rig| std::fs::remove_file(rig.base(&rig.id(3))).unwrap());
}

#[test]
fn an_icloud_placeholder_appearing_in_the_folder_is_noticed() {
    noticed(4, |rig| {
        let id = rig.id(0);
        let at = rig.shared.join(PAPERS).join(format!(".{id}.md.icloud"));
        rig.put(&at, "", 20);
    });
}

#[test]
fn a_link_put_where_a_document_was_is_noticed() {
    let room = tempfile::tempdir().unwrap();
    let probe = room.path().join("probe.md");
    std::fs::write(&probe, "x").unwrap();
    if !link(&probe, &room.path().join("probe-link.md")) {
        return;
    }
    noticed(4, |rig| {
        let id = rig.id(0);
        let secret = rig.root.join("secreto.md");
        std::fs::write(&secret, "no es una nota").unwrap();
        std::fs::remove_file(rig.here(&id)).unwrap();
        assert!(link(&secret, &rig.here(&id)));
    });
}

#[test]
fn a_document_only_the_log_names_is_carried_while_the_others_are_skipped() {
    noticed(4, |rig| rig.add("dev_a-0005"));
}

#[test]
fn a_changed_word_of_the_ledger_behind_the_memo_is_noticed() {
    noticed(4, |rig| {
        let mut said = tisty_core::docs::Carried::read(&rig.data);
        said.keep(&rig.id(0), "otra-huella");
        said.save(&rig.data).unwrap();
    });
}

#[test]
fn a_decision_by_hand_behind_the_memo_is_noticed() {
    noticed(4, |rig| {
        let id = rig.id(0);
        rig.put(&rig.here(&id), &text(&id, 'b'), 20);
        rig.round();
        rig.put(&rig.there(&id), "# la otra version\n\ncambiada alla\n", 20);
        rig.put(&rig.here(&id), "# esta version\n\ncambiada aqui\n", 18);
        rig.round();
        crate::settle(&rig.data, &rig.shared, &id, crate::Keep::Theirs, None).unwrap();
    });
}

#[test]
fn forgetting_where_it_carried_behind_the_memo_is_noticed() {
    let (_, leaning, plain) = twin(4, |rig| {
        rig.settled();
        crate::forget_carried_to(&rig.data.with_file_name("cache"), &rig.shared);
        rig.round();
        rig.round();
    });
    assert!(leaning[leaning.len() - 2] > 0 || leaning[leaning.len() - 1] == 0);
    assert!(leaning.iter().sum::<u64>() <= plain.iter().sum::<u64>());
}

#[test]
fn the_log_naming_a_new_print_for_a_document_makes_it_be_read_again() {
    noticed(4, |rig| {
        let id = rig.id(0);
        let print = tisty_core::docs::print_of_text(&text(&id, 'a'));
        let ulid = rig.ulids.borrow()[&id];
        rig.say(Op::DocSaid {
            id: ulid,
            d: Said {
                title: "Nota".into(),
                print: Some(print),
                ..Said::default()
            },
        });
    });
}

#[test]
fn the_log_naming_another_print_for_a_document_makes_it_be_read_again() {
    noticed(4, |rig| {
        let id = rig.id(0);
        let ulid = rig.ulids.borrow()[&id];
        rig.say(Op::DocSaid {
            id: ulid,
            d: Said {
                title: "Nota".into(),
                print: Some("una-huella-que-no-es-la-de-ninguna".into()),
                ..Said::default()
            },
        });
    });
}

#[test]
fn going_to_another_folder_and_back_leaves_the_same_as_reading_everything() {
    let (_, _, _) = twin(4, |rig| {
        rig.settled();
        let other = rig.root.join("otra");
        std::fs::create_dir_all(&other).unwrap();
        rig.round_as(&other, Way::Both);
        rig.round();
        rig.round();
        rig.age();
        rig.round();
        rig.round();
    });
}

#[test]
fn a_document_written_a_moment_ago_is_not_recorded() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let id = rig.id(0);

    std::fs::write(rig.here(&id), text(&id, 'a')).unwrap();
    rig.round();
    rig.round();

    assert!(!rig.listed().contains(&id), "a young document was recorded");
    assert_eq!(rig.listed().len(), 3);

    rig.age();
    rig.round();
    assert!(rig.listed().contains(&id), "an aged document stayed out");
}

#[test]
fn a_document_stamped_in_the_future_is_never_recorded() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let id = rig.id(1);

    stamp(
        &rig.there(&id),
        SystemTime::now() + Duration::from_secs(3600),
    );
    rig.round();
    rig.round();

    assert!(!rig.listed().contains(&id));
    assert_eq!(rig.listed().len(), 3);
}

#[test]
fn a_base_stamped_a_moment_ago_keeps_its_document_out_of_the_record() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let id = rig.id(2);

    stamp(&rig.base(&id), SystemTime::now());
    rig.round();

    assert!(!rig.listed().contains(&id));
}

fn recovers_from(spoil: impl Fn(&Rig)) {
    mended_by(spoil, true);
}

fn mended_by(spoil: impl Fn(&Rig), whole: bool) {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let full = rig.full();
    assert!(full > 0);

    spoil(&rig);
    let again = rig.round();

    if whole {
        assert_eq!(again, full, "a memo that cannot be trusted was leaned on");
    } else {
        assert!(again <= full);
    }
    assert_eq!(rig.listed().len(), 4, "the memo was not written again");
    assert_eq!(
        rig.round(),
        UNRELATED,
        "the memo written again was not trusted"
    );
}

#[test]
fn a_memo_older_than_ten_minutes_is_not_trusted_and_is_written_again_fresh() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let full = rig.full();
    let old = rig.at() - 601;
    rig.rewrite(|lines| lines[2] = old.to_string());

    assert_eq!(rig.round(), full);
    assert!(rig.at() > old + 500, "the memo kept its old time");
    assert_eq!(rig.listed().len(), 4);
    assert_eq!(rig.round(), UNRELATED);
}

#[test]
fn a_memo_just_inside_ten_minutes_is_still_trusted() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let young = rig.at() - 590;
    rig.rewrite(|lines| lines[2] = young.to_string());

    assert_eq!(rig.round(), UNRELATED);
}

#[test]
fn a_memo_dated_in_the_future_is_ignored() {
    recovers_from(|rig| {
        let later = rig.at() + 5_000;
        rig.rewrite(|lines| lines[2] = later.to_string());
    });
}

#[test]
fn a_truncated_memo_is_never_leaned_on_past_what_it_still_says_whole() {
    mended_by(
        |rig| {
            let said = std::fs::read_to_string(rig.memo()).unwrap();
            std::fs::write(rig.memo(), &said[..said.len() - 20]).unwrap();
        },
        false,
    );
}

#[test]
fn a_memo_cut_after_its_shape_is_ignored() {
    recovers_from(|rig| std::fs::write(rig.memo(), format!("{SHAPE}\n")).unwrap());
}

#[test]
fn a_memo_of_garbage_is_ignored() {
    recovers_from(|rig| std::fs::write(rig.memo(), [0u8, 159, 146, 150, 1, 2, 3]).unwrap());
}

#[test]
fn a_memo_with_no_time_is_ignored() {
    recovers_from(|rig| rig.rewrite(|lines| lines[2] = "ayer".into()));
}

#[test]
fn a_memo_of_another_shape_is_ignored() {
    recovers_from(|rig| rig.rewrite(|lines| lines[0] = "quiet 2".into()));
}

#[test]
fn a_memo_made_for_another_folder_is_ignored() {
    recovers_from(|rig| rig.rewrite(|lines| lines[1] = "/otra/carpeta".into()));
}

#[test]
fn a_line_of_the_memo_with_no_tab_names_no_document_and_distrusts_nothing_else() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    rig.rewrite(|lines| lines.push("sin-tabulador".into()));

    assert_eq!(rig.round(), UNRELATED);
    assert_eq!(rig.listed().len(), 4);
}

#[test]
fn going_all_the_way_again_deletes_the_memo() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    assert!(rig.memo().is_file());

    rig.round_as(&rig.shared, Way::Again);

    assert!(
        !rig.memo().exists(),
        "a round that sends it all left a memo"
    );
}

#[test]
fn carrying_papers_without_the_log_deletes_the_memo() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    assert!(rig.memo().is_file());

    crate::carry_papers(&rig.data, &rig.shared, &ids).unwrap();

    assert!(!rig.memo().exists());
}

#[test]
fn carrying_locked_papers_without_the_log_deletes_the_memo() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    assert!(rig.memo().is_file());

    crate::carry_papers_holding(&rig.data, &rig.shared, &ids, &[]).unwrap();

    assert!(!rig.memo().exists());
}

#[test]
fn a_walk_that_stops_halfway_keeps_only_what_it_checked() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    let told: BTreeMap<String, crate::papers::Answers> = ids
        .iter()
        .map(|id| (id.clone(), crate::papers::Answers::default()))
        .collect();
    let said = tisty_core::docs::Carried::read(&rig.data);

    let mut quiet = looked(&rig.data, &rig.shared, &ids, &said, Some(&told));
    assert!(quiet.still(&ids[0]));
    assert!(quiet.still(&ids[1]));
    quiet.keep(&rig.data);

    assert_eq!(rig.listed(), ids[..2].to_vec());
}

#[test]
fn a_document_the_walk_changed_is_not_kept_in_the_memo() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    let told: BTreeMap<String, crate::papers::Answers> = BTreeMap::new();
    let said = tisty_core::docs::Carried::read(&rig.data);

    let mut quiet = looked(&rig.data, &rig.shared, &ids, &said, Some(&told));
    for id in &ids[..3] {
        assert!(quiet.still(id));
    }
    quiet.keep(&rig.data);

    assert_eq!(rig.listed(), ids[..3].to_vec());
}

#[test]
fn a_walk_that_settled_nothing_leaves_no_memo() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    let told: BTreeMap<String, crate::papers::Answers> = BTreeMap::new();
    let said = tisty_core::docs::Carried::read(&rig.data);

    let quiet = looked(&rig.data, &rig.shared, &ids, &said, Some(&told));
    quiet.keep(&rig.data);

    assert!(!rig.memo().exists());
}

#[test]
fn without_a_log_to_lean_on_nothing_is_recorded() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    let said = tisty_core::docs::Carried::read(&rig.data);

    let mut quiet = looked(&rig.data, &rig.shared, &ids, &said, None);

    assert!(!quiet.still(&ids[0]));
    quiet.stood(&ids[0]);
    quiet.keep(&rig.data);
    assert!(!rig.memo().exists());
}

#[test]
fn a_folder_that_cannot_be_listed_is_never_leaned_on() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    let said = tisty_core::docs::Carried::read(&rig.data);
    let told: BTreeMap<String, crate::papers::Answers> = BTreeMap::new();
    std::fs::remove_dir_all(rig.shared.join(PAPERS)).unwrap();
    std::fs::write(rig.shared.join(PAPERS), "ya no es una carpeta").unwrap();

    let mut quiet = looked(&rig.data, &rig.shared, &ids, &said, Some(&told));

    assert!(!quiet.still(&ids[0]));
}

#[test]
fn a_document_absent_on_both_sides_is_never_recorded() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ghost = "dev_a-0005";
    rig.say(Op::DocAdd {
        id: Ulid::generate(),
        d: DocAdd {
            file: ghost.into(),
            order: "a0".into(),
            ..DocAdd::default()
        },
    });

    rig.round();
    rig.age();
    rig.round();
    rig.round();

    assert!(!rig.listed().contains(&ghost.to_string()));
    assert_eq!(rig.listed().len(), 4);
}

#[test]
fn a_document_with_no_base_is_never_recorded() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    let said = tisty_core::docs::Carried::read(&rig.data);
    let told: BTreeMap<String, crate::papers::Answers> = BTreeMap::new();
    std::fs::remove_file(rig.base(&ids[0])).unwrap();

    let mut quiet = looked(&rig.data, &rig.shared, &ids, &said, Some(&told));
    assert!(!quiet.still(&ids[0]));
    quiet.stood(&ids[0]);
    for id in &ids[1..] {
        quiet.stood(id);
    }
    quiet.keep(&rig.data);

    assert_eq!(rig.listed(), ids[1..].to_vec());
}

#[test]
fn a_document_missing_here_or_there_is_never_recorded() {
    let room = tempfile::tempdir().unwrap();
    let rig = Rig::new(room.path(), false, 4);
    rig.settled();
    let ids = rig.ids.borrow().clone();
    let said = tisty_core::docs::Carried::read(&rig.data);
    let told: BTreeMap<String, crate::papers::Answers> = BTreeMap::new();
    std::fs::remove_file(rig.here(&ids[0])).unwrap();
    std::fs::remove_file(rig.there(&ids[1])).unwrap();

    let mut quiet = looked(&rig.data, &rig.shared, &ids, &said, Some(&told));
    for id in &ids {
        quiet.stood(id);
    }
    quiet.keep(&rig.data);

    assert_eq!(rig.listed(), ids[2..].to_vec());
}
