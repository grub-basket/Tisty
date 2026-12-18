use std::path::{Path, PathBuf};

use tisty_core::event::{DocAdd, FolderAdd, Said};
use tisty_core::model::{DocId, FolderId};
use tisty_core::parcel::{Along, Answer};
use tisty_core::{DeviceId, Event, Op, Paths, State, attach, docs, order, parcel};
use ulid::Ulid;

mod common;

/// Hands the manifest over to be changed and writes the zip back — which is all anybody needs
/// to forge one.
fn reworded(at: &std::path::Path, mut hand: impl FnMut(&mut serde_json::Value)) {
    common::rewritten(at, |named, body| match named == "tisty-docs.json" {
        true => {
            let mut manifest: serde_json::Value = serde_json::from_slice(&body).unwrap();
            hand(&mut manifest);
            serde_json::to_vec(&manifest).unwrap()
        }
        false => body,
    });
}

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn device(name: &str) -> DeviceId {
    DeviceId(name.into())
}

fn at(ms: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_millisecond(ms).unwrap()
}

struct Room {
    paths: Paths,
    state: State,
    dev: DeviceId,
    seq: i64,
}

impl Room {
    fn new(under: &Path, named: &str) -> Self {
        let paths = Paths::new(under.join(named), under.join(format!("{named}-cfg")));
        std::fs::create_dir_all(paths.data().join("docs")).unwrap();
        Self {
            paths,
            state: State::default(),
            dev: device(named),
            seq: 0,
        }
    }

    fn at(paths: Paths, named: &str) -> Self {
        std::fs::create_dir_all(paths.data().join("docs")).unwrap();
        Self {
            paths,
            state: State::default(),
            dev: device(named),
            seq: 0,
        }
    }

    fn data(&self) -> &Path {
        self.paths.data()
    }

    fn tell(&mut self, op: Op) {
        self.seq += 1;
        let event = Event::new(self.dev.clone(), at(self.seq), op);
        self.state.apply(&event);
    }

    fn folder(&mut self, name: &str, parent: Option<FolderId>, icon: &str) -> FolderId {
        let id = Ulid::generate();
        let order = order::last_of(
            self.state
                .under(parent)
                .iter()
                .map(|one| one.order.as_str()),
        );
        self.tell(Op::FolderAdd {
            id,
            d: FolderAdd {
                name: name.into(),
                order,
                parent,
                icon: Some(icon.into()),
                color: Some("teal".into()),
                computer: None,
            },
        });
        id
    }

    fn doc(
        &mut self,
        body: &str,
        folder: Option<FolderId>,
        page_of: Option<DocId>,
    ) -> (DocId, String) {
        let made = docs::create(&self.data().join("docs"), &self.dev, body).unwrap();
        let id = Ulid::generate();
        let order = order::last_of(
            self.state
                .docs
                .values()
                .filter(|one| one.folder == folder)
                .map(|one| one.order.as_str()),
        );
        self.tell(Op::DocAdd {
            id,
            d: DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                file: made.id.clone(),
                order,
                said: Some(Said {
                    with_task: None,
                    with_task_agreed: false,
                    knows_computers: false,
                    key: None,
                    brainstorm: false,
                    diary: false,
                    lang: None,
                    title: made.title.clone(),
                    bytes: None,
                    tags: Some(Vec::new()),
                    by: None,
                    print: None,
                    agreed: false,
                }),
                folder,
                page_of,
                task_of: None,
                edited: None,
            },
        });
        (id, made.id)
    }

    fn take_in(&mut self, from: &Path) -> parcel::Landed {
        let (landed, ops) = parcel::read(
            &self.paths,
            &self.state,
            &self.dev.clone(),
            from,
            &Along::default(),
        )
        .unwrap();
        for op in ops {
            self.tell(op);
        }
        landed
    }

    fn titled(&self, name: &str) -> &tisty_core::model::Kept {
        self.state
            .docs
            .values()
            .find(|one| one.title.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no document called {name}"))
    }

    fn shelf(&self, name: &str) -> &tisty_core::model::Folder {
        self.state
            .folders
            .values()
            .find(|one| one.name == name)
            .unwrap_or_else(|| panic!("no folder called {name}"))
    }

    fn body(&self, file: &str) -> String {
        docs::read(&self.data().join("docs"), file).unwrap()
    }
}

fn filled(room: &mut Room) -> PathBuf {
    let shed = &room.data().join("attachments");
    std::fs::create_dir_all(shed).unwrap();
    std::fs::write(shed.join("plano-91f2ab00.png"), b"a picture").unwrap();

    let personal = room.folder("Personal", None, "home");
    let casa = room.folder("Casa", Some(personal), "build");

    let (book, book_file) = room.doc("# Obra\n\ntexto", Some(casa), None);
    let (_, page_file) = room.doc(
        "# Plano\n\n![el plano](plano-91f2ab00.png)",
        None,
        Some(book),
    );
    docs::write(
        &room.data().join("docs"),
        &book_file,
        &format!("# Obra\n\ntexto\n\n![Plano](tisty:doc/{page_file})"),
    )
    .unwrap();

    let (locked, _) = room.doc("# Guardado\n\nno se toca", Some(personal), None);
    room.tell(Op::DocLock { id: locked });
    let (away, _) = room.doc("# Terminado\n\nya esta", Some(personal), None);
    room.tell(Op::DocArchive { id: away });

    room.data().parent().unwrap().join("todo.tistyx")
}

#[test]
fn everything_written_travels_to_another_tisty_and_lands_as_its_own() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);

    let sent = parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();
    assert_eq!(
        (sent.docs, sent.pages, sent.folders, sent.files),
        (3, 1, 2, 1)
    );

    let mut there = Room::new(room.path(), "theirs");
    let landed = there.take_in(&box_at);

    assert_eq!((landed.docs, landed.pages, landed.folders), (3, 1, 2));
    assert_eq!(landed.files, 1);
    assert_eq!(landed.missed, 0);

    let casa = there.shelf("Casa");
    assert_eq!(casa.parent, Some(there.shelf("Personal").id));
    assert_eq!(casa.icon.as_deref(), Some("build"));
    assert_eq!(casa.color.as_deref(), Some("teal"));

    let obra = there.titled("Obra");
    assert_eq!(obra.folder, Some(casa.id));
    let plano = there.titled("Plano");
    assert_eq!(plano.page_of, Some(obra.id));
    assert!(there.titled("Guardado").locked);
    assert!(there.titled("Terminado").archived);
}

#[test]
fn what_a_document_points_at_still_points_at_it_under_its_new_name() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let obra = there.titled("Obra");
    let plano = there.titled("Plano");
    let said = there.body(&obra.file);
    assert!(
        said.contains(&format!("tisty:doc/{}", plano.file)),
        "the page card was left pointing at a name this store never had: {said}"
    );
    assert!(!said.contains("mine-"), "{said}");

    let carried = there.body(&plano.file);
    let at = tisty_core::refs::extract(&carried)[0].target.clone();
    assert_eq!(
        std::fs::read(attach::resolve(&at, there.data()).unwrap()).unwrap(),
        b"a picture"
    );
}

#[test]
fn a_document_rewritten_on_the_way_in_is_answered_for_by_what_it_now_holds() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let work = there.titled("Obra");
    let held = there.body(&work.file);
    assert_eq!(
        work.print,
        tisty_core::event::Said::of(&held).print,
        "the log answers for the body before its references were rewritten, so a machine \
         syncing it would hold the real one back as a body nobody wrote"
    );
}

#[test]
fn a_parcel_carries_the_writing_and_not_one_line_of_the_log() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let file = std::fs::File::open(&box_at).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    let inside: Vec<String> = (0..zip.len())
        .map(|i| zip.by_index(i).unwrap().name().unwrap().to_string())
        .collect();

    assert!(
        !inside.iter().any(|one| one.starts_with("store/")),
        "{inside:?}"
    );
    assert!(inside.iter().any(|one| one == "tisty-docs.json"));
    assert!(inside.iter().filter(|one| one.starts_with("docs/")).count() == 4);
}

#[test]
fn a_folder_that_is_already_there_takes_the_documents_in_rather_than_standing_beside_itself() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    let personal = there.folder("personal ", None, "home");
    there.doc("# Suyo\n\nya estaba", Some(personal), None);

    let landed = there.take_in(&box_at);

    assert_eq!(landed.joined, 1, "it did not recognise the folder by name");
    assert_eq!(landed.folders, 1);
    assert_eq!(
        there
            .state
            .folders
            .values()
            .filter(|one| one.parent.is_none())
            .count(),
        1,
        "a second Personal was made beside the first"
    );
    assert_eq!(there.titled("Guardado").folder, Some(personal));
    assert_eq!(there.shelf("Casa").parent, Some(personal));
}

#[test]
fn one_document_can_travel_alone_and_its_pages_go_with_it() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    let obra = here.titled("Obra").file.clone();

    let sent = parcel::write(
        &here.paths,
        &here.state,
        &[obra],
        &box_at,
        &Along::default(),
    )
    .unwrap();

    assert_eq!((sent.docs, sent.pages), (1, 1));
    let mut there = Room::new(room.path(), "theirs");
    let landed = there.take_in(&box_at);
    assert_eq!((landed.docs, landed.pages), (1, 1));
    assert_eq!(there.state.docs.len(), 2);
}

#[test]
fn a_file_that_is_not_in_the_store_is_named_rather_than_carried_in_silence() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Sola\n\n![un video](<attachments/6d/clip-da1d77da.mov>)",
        None,
        None,
    );

    let box_at = room.path().join("una.tistyx");
    let sent = parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    assert_eq!(sent.files, 0);
    assert_eq!(
        sent.left,
        ["attachments/clip-da1d77da.mov"],
        "an old shelf in the link is named by the one key it has now"
    );
}

#[test]
fn what_is_too_heavy_to_keep_here_is_carried_from_the_folder_everyone_shares() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Charla\n\n![el video](clip-da1d77da.mov)", None, None);
    let shared = room.path().join("drive");
    let shed = shared.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("clip-da1d77da.mov"), b"a heavy video").unwrap();

    let box_at = room.path().join("con-video.tistyx");
    let sent = parcel::write(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along {
            also: Some(&shared),
            ..Along::default()
        },
    )
    .unwrap();

    assert_eq!(sent.files, 1, "the video was left behind: {:?}", sent.left);
    assert!(sent.left.is_empty());

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);
    let charla = there.titled("Charla");
    let said = there.body(&charla.file);
    let at = tisty_core::refs::extract(&said)[0].target.clone();
    assert_eq!(
        std::fs::read(attach::resolve(&at, there.data()).unwrap()).unwrap(),
        b"a heavy video"
    );
}

#[test]
fn a_long_carry_says_how_far_along_it_is_rather_than_going_quiet() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);

    let steps = std::cell::RefCell::new(Vec::new());
    let sent = parcel::write(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along {
            say: Some(&|step| steps.borrow_mut().push((step.done, step.whole))),
            ..Along::default()
        },
    )
    .unwrap();

    let told = steps.into_inner();
    assert_eq!(told.len(), sent.docs + sent.pages + sent.files);
    assert!(told.iter().all(|(done, whole)| done <= whole), "{told:?}");
    assert_eq!(told.last(), Some(&(5, 5)), "{told:?}");
}

#[test]
fn a_parcel_is_never_written_into_the_store_it_came_from() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Sola\n\nnada mas", None, None);

    assert!(
        parcel::write(
            &here.paths,
            &here.state,
            &[],
            &here.data().join("una.tistyx"),
            &Along::default()
        )
        .is_err()
    );
}

#[test]
fn what_is_not_a_parcel_is_turned_away_rather_than_half_read() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Sola\n\nnada mas", None, None);

    let stray = room.path().join("cualquiera.tistyx");
    std::fs::write(&stray, b"not a zip at all").unwrap();
    assert!(
        parcel::read(
            &here.paths,
            &here.state,
            &here.dev.clone(),
            &stray,
            &Along::default()
        )
        .is_err()
    );
}

#[test]
fn a_parcel_from_a_newer_tisty_is_turned_away_rather_than_half_understood() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Sola\n\nnada mas", None, None);
    let box_at = room.path().join("nueva.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let said = std::fs::read(&box_at).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(said)).unwrap();
    let ahead = room.path().join("ahead.tistyx");
    let mut out = zip::ZipWriter::new(std::fs::File::create(&ahead).unwrap());
    for i in 0..zip.len() {
        let mut held = zip.by_index(i).unwrap();
        let named = held.name().unwrap().to_string();
        let mut body = Vec::new();
        std::io::Read::read_to_end(&mut held, &mut body).unwrap();
        if named == "tisty-docs.json" {
            let mut said: serde_json::Value = serde_json::from_slice(&body).unwrap();
            said["version"] = serde_json::json!(99);
            body = serde_json::to_vec(&said).unwrap();
        }
        out.start_file(named, zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut out, &body).unwrap();
    }
    out.finish().unwrap();

    let mut there = Room::new(room.path(), "theirs");
    let refused = parcel::read(
        &there.paths,
        &there.state,
        &there.dev.clone(),
        &ahead,
        &Along::default(),
    );
    assert!(refused.is_err());
    assert!(there.state.docs.is_empty());
    there.seq += 1;
}

#[test]
fn a_landing_that_never_finished_is_swept_by_the_next_one() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    let stale = &there.data().join(".landing-999999");
    std::fs::create_dir_all(stale.join("attachments")).unwrap();
    std::fs::write(stale.join("attachments").join("big.mp4"), b"left over").unwrap();

    there.take_in(&box_at);

    assert!(
        !stale.exists(),
        "the leftovers of an interrupted landing stayed"
    );
    assert!(
        std::fs::read_dir(there.data())
            .unwrap()
            .filter_map(|one| one.ok())
            .all(|one| !one.file_name().to_string_lossy().starts_with(".landing-")),
        "a landing folder outlived the landing"
    );
}

#[test]
fn a_page_whose_document_never_arrived_is_counted_rather_than_hung_from_nothing() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (book, _) = here.doc("# Libro\n\ntexto", None, None);
    here.doc("# Capitulo\n\nuno", None, Some(book));

    let box_at = room.path().join("solo-la-pagina.tistyx");
    let page = here
        .state
        .docs
        .values()
        .find(|one| one.page_of.is_some())
        .unwrap()
        .file
        .clone();
    parcel::write(
        &here.paths,
        &here.state,
        &[page],
        &box_at,
        &Along::default(),
    )
    .unwrap();

    let mut there = Room::new(room.path(), "theirs");
    let landed = there.take_in(&box_at);

    assert_eq!((landed.docs, landed.pages), (1, 0));
    assert!(there.titled("Capitulo").page_of.is_none());
}

#[test]
fn what_somebody_else_wrote_keeps_their_name_on_it_after_it_lands() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    here.doc("# Acta\n\nlo que escribi", None, None);

    let box_at = room.path().join("firmado.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    there.take_in(&box_at);

    let acta = there.titled("Acta");
    assert_eq!(there.state.author_of(acta), Some("fulanito"));
    assert_eq!(
        there.state.editor_of(acta),
        None,
        "nobody has touched it yet"
    );
    assert_eq!(
        acta.made,
        here.titled("Acta").made,
        "the day it was written changed"
    );
}

#[test]
fn signing_the_store_signs_what_comes_next_and_leaves_what_was_already_written() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Antes

sin firmar",
        None,
        None,
    );
    let before = here.titled("Antes").id;

    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("  rgdevment  ".into()),
            name: Some("Mario".into()),
            ..Default::default()
        },
    });
    here.doc(
        "# Despues

ya firmado",
        None,
        None,
    );

    assert_eq!(here.state.author_of(&here.state.docs[&before]), None);
    assert_eq!(
        here.state.author_of(here.titled("Despues")),
        Some("rgdevment")
    );
    assert_eq!(here.state.signed.name.as_deref(), Some("Mario"));

    assert_eq!(here.state.mine_to_sign(), [before]);
    here.tell(Op::DocSigned {
        id: before,
        d: "rgdevment".into(),
    });
    assert_eq!(
        here.state.author_of(&here.state.docs[&before]),
        Some("rgdevment")
    );
    assert!(here.state.mine_to_sign().is_empty());
}

#[test]
fn signing_again_offers_only_what_this_store_signed_before_and_never_a_guest() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    here.doc(
        "# Suyo

lo suyo",
        None,
        None,
    );
    let box_at = room.path().join("suyo.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("mario".into()),
            ..Default::default()
        },
    });
    there.doc(
        "# Mio

lo mio",
        None,
        None,
    );
    there.take_in(&box_at);
    there.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });

    let mine = there.titled("Mio").id;
    assert_eq!(
        there.state.mine_to_sign(),
        [mine],
        "a document somebody else signed was offered up for re-signing"
    );
    assert_eq!(
        there.state.author_of(there.titled("Suyo")),
        Some("fulanito")
    );
}

#[test]
fn taking_in_and_then_writing_says_who_wrote_last_without_taking_the_name_away() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    here.doc("# Acta\n\nlo suyo", None, None);
    let box_at = room.path().join("firmado.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    there.take_in(&box_at);

    let acta = there.titled("Acta").id;
    assert_eq!(
        there.state.editor_of(&there.state.docs[&acta]),
        None,
        "nobody has written it here yet"
    );
    there.tell(Op::DocSaid {
        id: acta,
        d: Said {
            with_task: None,
            with_task_agreed: false,
            knows_computers: false,
            key: None,
            brainstorm: false,
            diary: false,
            lang: None,
            title: "Acta".into(),
            bytes: Some(20),
            tags: Some(Vec::new()),
            by: Some("rgdevment".into()),
            print: None,
            agreed: false,
        },
    });

    let acta = &there.state.docs[&acta];
    assert_eq!(there.state.author_of(acta), Some("fulanito"));
    assert_eq!(there.state.editor_of(acta), Some("rgdevment"));
}

#[test]
fn a_locked_parcel_with_no_signature_lands_as_mine_once_the_person_says_so() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );
    let box_at = room.path().join("mudanza.tistyx");
    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    assert!(parcel::locked(&box_at), "it went out in the clear");

    let mut fresh = Room::new(room.path(), "fresh");
    assert!(
        matches!(
            parcel::read(
                &fresh.paths,
                &fresh.state,
                &fresh.dev.clone(),
                &box_at,
                &Along::default()
            ),
            Err(tisty_core::Error::ParcelLocked)
        ),
        "a locked parcel opened without the number"
    );
    assert!(
        matches!(
            parcel::taken(
                &fresh.paths,
                &fresh.state,
                &fresh.dev.clone(),
                &box_at,
                &Along::default(),
                Some("000000")
            ),
            Err(tisty_core::Error::WrongNumber)
        ),
        "any number at all opened it"
    );

    assert!(
        matches!(
            parcel::taken(
                &fresh.paths,
                &fresh.state,
                &fresh.dev.clone(),
                &box_at,
                &Along::default(),
                Some("123456")
            ),
            Err(tisty_core::Error::ParcelAsksIfMine)
        ),
        "a locked parcel with no signature landed before anybody said whose it was"
    );

    let (landed, ops) = parcel::taken_answering(
        &fresh.paths,
        &fresh.state,
        &fresh.dev.clone(),
        &box_at,
        &Along::default(),
        Some("123456"),
        Some(Answer::Mine),
    )
    .unwrap();
    assert_eq!(landed.docs, 1);
    for op in ops {
        fresh.tell(op);
    }

    let acta = fresh.titled("Acta");
    assert!(!acta.guest, "my own writing came home as somebody else's");
    assert_eq!(fresh.state.author_of(acta), Some("rgdevment"));
}

#[test]
fn a_locked_parcel_cut_short_does_not_open_as_a_whole_one() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    // Long enough to be sealed in more than one block once zipped, so it has to be a body that
    // does not compress away: cutting it then leaves whole blocks behind.
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut body = String::from(
        "# Largo

",
    );
    for _ in 0..200_000 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        body.push(char::from(b'a' + ((seed >> 33) % 26) as u8));
    }
    here.doc(&body, None, None);
    let box_at = room.path().join("largo.tistyx");
    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    let whole = std::fs::read(&box_at).unwrap();
    assert!(whole.len() > 64 * 1024, "the parcel fit in a single block");

    let fresh = Room::new(room.path(), "fresh");
    let (landed, _) = parcel::taken_answering(
        &fresh.paths,
        &fresh.state,
        &fresh.dev.clone(),
        &box_at,
        &Along::default(),
        Some("123456"),
        Some(Answer::Mine),
    )
    .unwrap();
    assert_eq!(landed.docs, 1, "a parcel of several blocks did not open");

    std::fs::write(&box_at, &whole[..whole.len() - 4_000]).unwrap();
    let cut = Room::new(room.path(), "cut");
    assert!(
        parcel::taken(
            &cut.paths,
            &cut.state,
            &cut.dev.clone(),
            &box_at,
            &Along::default(),
            Some("123456")
        )
        .is_err(),
        "a parcel cut short opened as if it were whole"
    );
}

#[test]
fn a_lock_shuts_a_document_to_everything_and_the_archive_only_to_writing() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (shelved, away) = here.doc(
        "# Guardado

terminado",
        None,
        None,
    );
    let (bolted, shut) = here.doc(
        "# Cerrado

guardado",
        None,
        None,
    );
    here.tell(Op::DocArchive { id: shelved });
    here.tell(Op::DocLock { id: bolted });

    // Writing into either is refused, so an archived document reads and does not change.
    assert!(here.state.written_shut(shelved));
    assert!(here.state.written_shut(bolted));

    // Settling what two machines already wrote is not writing into it: only the lock bars that,
    // or an archived document caught in a conflict would have no way out of it.
    assert!(!here.state.shut_tight(&away));
    assert!(here.state.shut_tight(&shut));
}

#[test]
fn a_folder_the_archive_holds_crosses_in_a_parcel_and_lands_closed() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let gone = here.folder("Linio", None, "work");
    let under = here.folder("BOB", Some(gone), "robot");
    here.doc(
        "# Antifraude

contratos",
        Some(gone),
        None,
    );
    let (by_hand, _) = here.doc(
        "# Aparte

guardado antes",
        Some(gone),
        None,
    );
    here.doc(
        "# Despliegue

lo de bob",
        Some(under),
        None,
    );
    here.tell(Op::DocArchive { id: by_hand });
    here.tell(Op::FolderArchive { id: gone });

    let box_at = room.path().join("linio.tistybox");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    for name in ["Antifraude", "Aparte", "Despliegue"] {
        let landed = there.titled(name).id;
        assert!(
            there.state.stowed(landed),
            "{name} came out of the parcel into the open tree"
        );
    }

    let shelf = there.shelf("Linio").id;
    assert!(
        there.shelf("Linio").archived,
        "the folder itself did not land closed"
    );
    let held = there.shelf("BOB");
    assert!(
        !held.archived && there.state.folder_away(held.id),
        "the subfolder is away through the one above it, not by a mark of its own"
    );

    // Bringing it back has to give each document what it had, not what the folder gave it.
    there.tell(Op::FolderUnarchive { id: shelf });
    assert!(!there.state.stowed(there.titled("Antifraude").id));
    assert!(!there.state.stowed(there.titled("Despliegue").id));
    assert!(
        there.state.stowed(there.titled("Aparte").id),
        "the one archived by hand before the folder was shelved lost its own mark"
    );
}

#[test]
fn a_parcel_read_by_a_build_that_knows_nothing_of_shelved_folders_still_lands_closed() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let gone = here.folder("Linio", None, "work");
    here.doc(
        "# Antifraude

contratos",
        Some(gone),
        None,
    );
    here.tell(Op::FolderArchive { id: gone });

    let box_at = room.path().join("linio.tistybox");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    // What an older reader does with the two fields it has never heard of: drops them. Every
    // document still says it is in the archive on its own, which is the safe side to land on.
    reworded(&box_at, |manifest| {
        for shelf in manifest["folders"].as_array_mut().unwrap() {
            shelf.as_object_mut().unwrap().remove("archived");
        }
        for paper in manifest["docs"].as_array_mut().unwrap() {
            let paper = paper.as_object_mut().unwrap();
            paper.remove("by_folder");
            paper.remove("away_alone");
        }
    });

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let landed = there.titled("Antifraude").id;
    assert!(
        there.state.stowed(landed),
        "an older build would have poured the archive into the open tree"
    );
}

#[test]
fn a_parcel_that_wears_my_stores_name_without_its_seal_is_a_strangers() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let mine = tisty_core::store::identity(here.data().join("store")).unwrap();
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );
    let box_at = room.path().join("mio.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    // Anybody who was ever handed a parcel of mine knows that name.
    let mut there = Room::new(room.path(), "theirs");
    there.doc(
        "# Suyo

lo suyo",
        None,
        None,
    );
    let forged = room.path().join("forjado.tistyx");
    parcel::write(&there.paths, &there.state, &[], &forged, &Along::default()).unwrap();
    reworded(&forged, |manifest| {
        manifest["from"] = serde_json::Value::String(mine.clone());
    });

    here.take_in(&forged);
    assert!(
        here.titled("Suyo").guest,
        "a forged name was taken for writing born in this store"
    );

    // And what this store really wrote still comes home as its own.
    here.take_in(&box_at);
    for one in here
        .state
        .docs
        .values()
        .filter(|one| one.title.as_deref() == Some("Acta"))
    {
        assert!(!one.guest, "my own parcel stopped being mine");
    }
}

#[test]
fn a_parcel_cannot_ask_us_to_grind_whatever_it_likes() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );
    let box_at = room.path().join("hostil.tistyx");
    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    // The ninth byte is what the file says its key cost to make.
    let mut whole = std::fs::read(&box_at).unwrap();
    whole[8] = 30;
    std::fs::write(&box_at, &whole).unwrap();

    let fresh = Room::new(room.path(), "fresh");
    assert!(
        matches!(
            parcel::taken(
                &fresh.paths,
                &fresh.state,
                &fresh.dev.clone(),
                &box_at,
                &Along::default(),
                Some("123456")
            ),
            Err(tisty_core::Error::NotAParcel(_))
        ),
        "a file talked us into grinding a gigabyte on its say-so"
    );
}

#[test]
fn a_body_that_fills_its_blocks_exactly_comes_back_whole() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    // Sealed in blocks of 64 KiB, so a zip that lands on the boundary ends with a block of no
    // bytes at all — the one place the loop could drop the ending and not notice.
    for n in 0..40 {
        let mut seed = 0x2545_f491_4f6c_dd1du64 ^ n;
        let mut body = format!(
            "# Uno {n}

"
        );
        for _ in 0..4_000 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            body.push(char::from(b'a' + ((seed >> 33) % 26) as u8));
        }
        here.doc(&body, None, None);
    }
    let box_at = room.path().join("justo.tistyx");
    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    let fresh = Room::new(room.path(), "fresh");
    let (landed, _) = parcel::taken_answering(
        &fresh.paths,
        &fresh.state,
        &fresh.dev.clone(),
        &box_at,
        &Along::default(),
        Some("123456"),
        Some(Answer::Mine),
    )
    .unwrap();
    assert_eq!(landed.docs, 40);
    assert_eq!(landed.missed, 0);
}

#[test]
fn a_number_that_is_no_number_locks_nothing() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );
    let box_at = room.path().join("vacio.tistyx");

    assert!(
        matches!(
            parcel::written(
                &here.paths,
                &here.state,
                &[],
                &box_at,
                &Along::default(),
                Some("")
            ),
            Err(tisty_core::Error::WrongNumber)
        ),
        "a parcel locked with nothing at all says it is locked"
    );
    assert!(!box_at.exists(), "it left the parcel behind anyway");
}

#[test]
fn nothing_of_a_locked_parcel_is_left_in_the_clear_where_it_was_written() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );
    let out = room.path().join("salida");
    std::fs::create_dir_all(&out).unwrap();

    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &out.join("mudanza.tistyx"),
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    let left: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .filter_map(|one| one.ok())
        .map(|one| one.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(
        left,
        ["mudanza.tistyx"],
        "something other than the locked parcel stayed at the destination"
    );
    for at in std::fs::read_dir(here.data())
        .unwrap()
        .filter_map(|one| one.ok())
    {
        assert!(
            !at.file_name().to_string_lossy().starts_with(".packing-"),
            "the clear copy stayed inside the store"
        );
    }
}

#[test]
fn a_parcel_that_opens_and_then_comes_apart_is_not_a_wrong_number() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut body = String::from(
        "# Largo

",
    );
    for _ in 0..200_000 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        body.push(char::from(b'a' + ((seed >> 33) % 26) as u8));
    }
    here.doc(&body, None, None);
    let box_at = room.path().join("largo.tistyx");
    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    let mut whole = std::fs::read(&box_at).unwrap();
    let end = whole.len() - 1;
    whole[end] ^= 0x40;
    std::fs::write(&box_at, &whole).unwrap();

    let fresh = Room::new(room.path(), "fresh");
    assert!(
        matches!(
            parcel::taken(
                &fresh.paths,
                &fresh.state,
                &fresh.dev.clone(),
                &box_at,
                &Along::default(),
                Some("123456")
            ),
            Err(tisty_core::Error::ParcelTorn)
        ),
        "a parcel that came apart was blamed on the number"
    );
}

#[test]
fn a_guest_in_a_locked_parcel_is_still_a_guest_at_the_other_end() {
    let room = tmp();
    let mut theirs = Room::new(room.path(), "theirs");
    theirs.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    theirs.doc(
        "# Suyo

lo suyo",
        None,
        None,
    );
    let handed = room.path().join("suyo.tistyx");
    parcel::write(
        &theirs.paths,
        &theirs.state,
        &[],
        &handed,
        &Along::default(),
    )
    .unwrap();

    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    here.take_in(&handed);
    here.doc(
        "# Mio

lo mio",
        None,
        None,
    );

    let moving = room.path().join("mudanza.tistyx");
    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &moving,
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    let mut fresh = Room::new(room.path(), "fresh");
    let (_, ops) = parcel::taken_answering(
        &fresh.paths,
        &fresh.state,
        &fresh.dev.clone(),
        &moving,
        &Along::default(),
        Some("123456"),
        Some(Answer::Mine),
    )
    .unwrap();
    for op in ops {
        fresh.tell(op);
    }

    assert!(
        !fresh.titled("Mio").guest,
        "what I wrote did not come home as mine"
    );
    assert!(
        fresh.titled("Suyo").guest,
        "somebody else's writing turned into mine by riding along"
    );
    assert_eq!(
        fresh.state.author_of(fresh.titled("Suyo")),
        Some("fulanito")
    );
}

#[test]
fn a_guest_stays_a_guest_after_a_trip_out_and_back_through_my_own_store() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    here.doc(
        "# Acta

lo suyo",
        None,
        None,
    );
    let theirs = room.path().join("suyo.tistyx");
    parcel::write(&here.paths, &here.state, &[], &theirs, &Along::default()).unwrap();

    let mut mine = Room::new(room.path(), "theirs");
    std::fs::create_dir_all(mine.data().join("store")).unwrap();
    std::fs::write(
        mine.data().join("store").join(tisty_core::store::MARKER),
        "store-of-mine",
    )
    .unwrap();
    mine.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    mine.take_in(&theirs);
    assert!(mine.titled("Acta").guest, "it arrived as my own writing");

    let round = room.path().join("vuelta.tistyx");
    parcel::write(&mine.paths, &mine.state, &[], &round, &Along::default()).unwrap();
    mine.take_in(&round);

    for one in mine.state.docs.values() {
        assert!(
            one.guest,
            "a trip out of my own store and back made somebody else's writing mine"
        );
    }
    assert!(
        mine.state.mine_to_sign().is_empty(),
        "it offered to sign writing that is not mine"
    );
}

#[test]
fn what_was_never_signed_leaves_unsigned_however_i_sign_today() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Antes

sin firmar",
        None,
        None,
    );
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });

    let box_at = room.path().join("sin-firma.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    there.take_in(&box_at);

    assert_eq!(
        there.state.author_of(there.titled("Antes")),
        None,
        "what its writer chose to leave unsigned went out under their alias"
    );
}

#[test]
fn a_hand_of_mine_reads_as_the_alias_i_sign_with_now() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("mario".into()),
            ..Default::default()
        },
    });
    here.doc(
        "# Acta

lo suyo",
        None,
        None,
    );
    let acta = here.titled("Acta").id;
    here.tell(Op::DocSaid {
        id: acta,
        d: Said {
            with_task: None,
            with_task_agreed: false,
            knows_computers: false,
            key: None,
            brainstorm: false,
            diary: false,
            lang: None,
            title: "Acta".into(),
            bytes: Some(20),
            tags: Some(Vec::new()),
            by: Some("mario".into()),
            print: None,
            agreed: false,
        },
    });
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });

    let kept = &here.state.docs[&acta];
    assert_eq!(
        here.state.editor_of(kept),
        None,
        "the author signs it as well, so there is nothing to add"
    );
    assert_eq!(
        here.state.docs[&acta].edited_by.as_deref(),
        Some("mario"),
        "the log keeps the hand it was written with"
    );
}

#[test]
fn somebody_elses_hand_stays_theirs_however_i_sign() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );
    let acta = here.titled("Acta").id;
    here.tell(Op::DocSaid {
        id: acta,
        d: Said {
            with_task: None,
            with_task_agreed: false,
            knows_computers: false,
            key: None,
            brainstorm: false,
            diary: false,
            lang: None,
            title: "Acta".into(),
            bytes: Some(20),
            tags: Some(Vec::new()),
            by: Some("fulanito".into()),
            print: None,
            agreed: false,
        },
    });

    assert_eq!(
        here.state.editor_of(&here.state.docs[&acta]),
        Some("fulanito")
    );
}

#[test]
fn the_aliases_this_store_signed_with_are_kept_apart_from_the_ones_that_arrived() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    here.doc("# Suyo\n\nlo que escribio", None, None);
    let box_at = room.path().join("suyo.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    for alias in ["rgdevment", "mario", "rgdevment"] {
        there.tell(Op::Signed {
            d: tisty_core::event::Signature {
                alias: Some(alias.into()),
                ..Default::default()
            },
        });
    }
    there.take_in(&box_at);

    assert_eq!(
        there.state.signed_before,
        ["rgdevment", "mario", "rgdevment"],
        "going back to a name it had signed with before was not written down"
    );
    assert_eq!(there.state.signed.alias.as_deref(), Some("rgdevment"));
    assert_eq!(
        there.state.author_of(there.titled("Suyo")),
        Some("fulanito")
    );
}

#[test]
fn signing_with_the_same_name_as_a_guest_never_makes_their_writing_yours() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    here.doc("# Suyo\n\nlo suyo", None, None);
    let box_at = room.path().join("suyo.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);
    for alias in ["fulanito", "rgdevment"] {
        there.tell(Op::Signed {
            d: tisty_core::event::Signature {
                alias: Some(alias.into()),
                ..Default::default()
            },
        });
    }

    assert!(
        there.state.mine_to_sign().is_empty(),
        "taking somebody's alias handed you their writing"
    );
    for id in there.state.mine_to_sign() {
        there.tell(Op::DocSigned {
            id,
            d: "rgdevment".into(),
        });
    }
    assert_eq!(
        there.state.author_of(there.titled("Suyo")),
        Some("fulanito")
    );
}

#[test]
fn a_document_remembers_the_name_it_was_born_under_after_it_is_signed_again() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("mario".into()),
            ..Default::default()
        },
    });
    here.doc("# Acta\n\nlo mio", None, None);
    let acta = here.titled("Acta").id;

    assert_eq!(here.state.born_of(&here.state.docs[&acta]), None);

    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    here.tell(Op::DocSigned {
        id: acta,
        d: "rgdevment".into(),
    });

    let acta = &here.state.docs[&acta];
    assert_eq!(here.state.author_of(acta), Some("rgdevment"));
    assert_eq!(here.state.born_of(acta), Some("mario"));
}

#[test]
fn coming_home_under_the_same_name_leaves_no_mark_however_it_was_typed() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    here.doc("# Acta\n\nlo mio", None, None);
    let box_at = room.path().join("mio.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();
    here.take_in(&box_at);

    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("RGDEVMENT".into()),
            ..Default::default()
        },
    });

    assert!(
        here.state.mine_to_sign().is_empty(),
        "the same name in another case asked to be signed again"
    );
    assert_eq!(
        here.state.signed_before,
        ["rgdevment"],
        "the history kept the same name twice"
    );
    for one in here.state.docs.values() {
        assert_eq!(
            here.state.born_of(one),
            None,
            "it claimed a change that never happened"
        );
    }
}

#[test]
fn whoever_signs_first_owns_what_nobody_had_signed() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Huerfano\n\nsin dueño", None, None);
    let lone = here.titled("Huerfano").id;

    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    here.tell(Op::DocSigned {
        id: lone,
        d: "rgdevment".into(),
    });

    let lone = &here.state.docs[&lone];
    assert_eq!(here.state.author_of(lone), Some("rgdevment"));
    assert_eq!(
        lone.born_by.as_deref(),
        Some("rgdevment"),
        "nobody took it as their own"
    );
    assert_eq!(
        here.state.born_of(lone),
        None,
        "it says it changed hands when it never had any"
    );
}

#[test]
fn what_you_wrote_yourself_comes_home_as_yours_and_not_as_a_guest() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    here.doc("# Acta\n\nlo mio", None, None);
    let box_at = room.path().join("respaldo.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut fresh = Room::new(room.path(), "fresh");
    fresh.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("RgDevMent".into()),
            ..Default::default()
        },
    });
    fresh.take_in(&box_at);

    let acta = fresh.titled("Acta");
    assert_eq!(fresh.state.author_of(acta), Some("rgdevment"));
    assert_eq!(fresh.state.editor_of(acta), None);
    assert!(
        fresh.state.mine_to_sign().is_empty(),
        "it asked to be signed with the name it already carries"
    );
}

#[test]
fn a_parcel_from_a_store_that_never_signed_is_not_yours_to_claim() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Acta\n\nlo escribio alguien sin alias", None, None);
    let box_at = room.path().join("sin-firma.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    there.take_in(&box_at);

    let acta = there.titled("Acta").id;
    assert_eq!(
        there.state.author_of(&there.state.docs[&acta]),
        None,
        "an unsigned document was credited to whoever took it in"
    );
    assert!(
        there.state.mine_to_sign().is_empty(),
        "writing that came from another store could be claimed by signing it"
    );

    there.tell(Op::DocSigned {
        id: acta,
        d: "rgdevment".into(),
    });
    assert_eq!(
        there.state.author_of(&there.state.docs[&acta]),
        Some("rgdevment"),
        "a signature already in the history was undone"
    );
    assert!(
        !there.state.docs[&acta].guest,
        "a signature already in the history left it flagged as somebody else's"
    );
}

#[test]
fn a_parcel_that_carries_nothing_leaves_the_one_already_there_alone() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (_, gone) = here.doc(
        "# Solo

se va",
        None,
        None,
    );
    std::fs::remove_file(here.data().join("docs").join(format!("{gone}.md"))).unwrap();

    let box_at = room.path().join("copia.tistyx");
    std::fs::write(&box_at, b"lo de la semana pasada").unwrap();

    assert!(
        parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).is_err(),
        "it found something to carry where there was nothing"
    );
    assert_eq!(
        std::fs::read(&box_at).unwrap(),
        b"lo de la semana pasada",
        "a parcel that carried nothing took the last one down with it"
    );
}

#[test]
fn no_event_can_sign_over_what_somebody_else_wrote() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("fulanito".into()),
            ..Default::default()
        },
    });
    here.doc(
        "# Acta

lo suyo",
        None,
        None,
    );
    let box_at = room.path().join("suyo.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);
    let acta = there.titled("Acta").id;

    there.tell(Op::DocSigned {
        id: acta,
        d: "rgdevment".into(),
    });

    assert_eq!(
        there.state.author_of(&there.state.docs[&acta]),
        Some("fulanito"),
        "an event signed over somebody else's writing"
    );
}

#[test]
fn a_body_that_cannot_be_read_is_counted_rather_than_dropped_from_the_parcel() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Uno\n\nvivo", None, None);
    let (_, gone) = here.doc("# Dos\n\nse va", None, None);
    std::fs::remove_file(here.data().join("docs").join(format!("{gone}.md"))).unwrap();

    let box_at = room.path().join("corto.tistyx");
    let sent = parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    assert_eq!(sent.docs, 1);
    assert_eq!(sent.missed, 1, "a document left the parcel in silence");
}

#[test]
fn a_name_that_is_a_prefix_of_another_is_not_rewritten_in_the_middle() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    // The store hands out fixed-width names, so a prefix pair has to be written by hand.
    for (file, body) in [
        (
            "mine-0001",
            "# Corto

soy el corto",
        ),
        (
            "mine-00011",
            "# Largo

soy el largo",
        ),
    ] {
        std::fs::write(
            here.data().join("docs").join(format!("{file}.md")),
            docs::settled(body),
        )
        .unwrap();
        let id = Ulid::generate();
        here.tell(Op::DocAdd {
            id,
            d: DocAdd {
                file: file.into(),
                order: order::last_of(here.state.docs.values().map(|one| one.order.as_str())),
                said: Some(Said {
                    with_task: None,
                    with_task_agreed: false,
                    knows_computers: false,
                    key: None,
                    brainstorm: false,
                    diary: false,
                    lang: None,
                    title: docs::titled(body),
                    bytes: None,
                    tags: Some(Vec::new()),
                    by: None,
                    print: None,
                    agreed: false,
                }),
                ..Default::default()
            },
        });
    }
    here.doc(
        "# Libro

[a](tisty:doc/mine-0001#hoteles) y [b](tisty:doc/mine-00011)",
        None,
        None,
    );

    let box_at = room.path().join("prefijos.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();
    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let said = there.body(&there.titled("Libro").file);
    let corto = there.titled("Corto").file.clone();
    let largo = there.titled("Largo").file.clone();
    assert!(
        said.contains(&format!("tisty:doc/{corto}#hoteles)")),
        "a link to a heading keeps its heading under the new name: {said}"
    );
    assert!(!said.contains("doc/mine-"), "the old name survived: {said}");
    assert!(said.contains(&format!("tisty:doc/{largo})")), "{said}");
}

#[test]
fn everything_exported_lands_elsewhere_with_each_document_tied_to_those_it_names() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (_, trip) = here.doc("# Viaje\n\n## Hoteles\n\nCerca del mar.\n", None, None);
    let (book, book_file) = here.doc("# Libro\n", None, None);
    let (_, chapter) = here.doc("# Capítulo\n", None, Some(book));
    docs::write(
        &here.data().join("docs"),
        &book_file,
        &format!("# Libro\n\n![Capítulo](tisty:doc/{chapter})\n"),
    )
    .unwrap();
    let vet = Ulid::generate();
    here.doc(
        &format!(
            "# Plan\n\n![Viaje](tisty:doc/{trip})\n\nVer [los hoteles](tisty:doc/{trip}#hoteles), \
             [el capítulo](tisty:doc/{chapter}) y ![Vet](tisty:task/{vet}).\n"
        ),
        None,
        None,
    );
    let box_at = room.path().join("todo.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);
    let mut brain = tisty_core::links::Brain::open(there.paths.cache()).unwrap();
    brain
        .refresh(
            &there.state,
            &tisty_core::links::Docs::on_disk(&there.paths.docs()),
            "seen",
        )
        .unwrap();
    drop(brain);

    let (plan, trip, book, chapter) = (
        there.titled("Plan").file.clone(),
        there.titled("Viaje").file.clone(),
        there.titled("Libro").file.clone(),
        there.titled("Capítulo").file.clone(),
    );
    let db = rusqlite::Connection::open(there.paths.cache().join("brain.db")).unwrap();
    let mut asked = db
        .prepare("SELECT source, target, kind FROM edge ORDER BY source, target, kind")
        .unwrap();
    let edges: Vec<(String, String, String)> = asked
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let tie = |source: &str, target: &str, kind: &str| {
        (source.to_string(), target.to_string(), kind.to_string())
    };
    let mut wanted = vec![
        tie(&plan, &trip, "cite"),
        tie(&plan, &trip, "mention"),
        tie(&plan, &chapter, "mention"),
        tie(&plan, &vet.to_string(), "cite"),
        tie(&chapter, &book, "structure"),
    ];
    wanted.sort();
    assert_eq!(edges, wanted, "every link reaches the new names");
    let dangling: Vec<String> = db
        .prepare(
            "SELECT target FROM edge WHERE NOT EXISTS \
             (SELECT 1 FROM node WHERE node.id = edge.target OR node.uid = edge.target)",
        )
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        dangling,
        [vet.to_string()],
        "only the task waits, since tasks never travel in a parcel"
    );

    let citing = tisty_core::links::cited_by(
        &there.paths,
        &trip,
        &mut tisty_core::links::Headed::default(),
    )
    .expect("the base answers");
    assert_eq!(
        citing
            .iter()
            .map(|one| one.title.as_str())
            .collect::<Vec<_>>(),
        ["Plan"],
        "«Linked from» names the document that cites it under its new name"
    );
}

#[test]
fn a_landing_in_flight_survives_a_sweep_from_the_same_process() {
    let room = tmp();
    let data = room.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let mine = data.join(format!(".landing-{}", std::process::id()));
    let stale = data.join(".landing-999999");
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::create_dir_all(&stale).unwrap();

    parcel::swept(&data);

    assert!(mine.is_dir(), "a landing still in flight was swept away");
    assert!(!stale.exists(), "the leftovers of another one stayed");
}

#[test]
fn an_attachment_named_with_an_anchor_still_lands() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let shed = &here.data().join("attachments");
    std::fs::create_dir_all(shed).unwrap();
    std::fs::write(shed.join("foto-b2fa5802.png"), b"a picture").unwrap();
    here.doc(
        "# Con ancla\n\n![x](<attachments/ab/foto-b2fa5802.png#arriba>)",
        None,
        None,
    );

    let box_at = room.path().join("ancla.tistyx");
    let sent = parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();
    assert_eq!(sent.files, 1);

    let mut there = Room::new(room.path(), "theirs");
    let landed = there.take_in(&box_at);
    assert_eq!(landed.files, 1, "the picture was left behind: {landed:?}");
    assert_eq!(landed.missed, 0);
    let file = there.titled("Con ancla").file.clone();
    assert!(
        there.body(&file).contains("foto-b2fa5802.png#arriba>)"),
        "{}",
        there.body(&file)
    );
}

fn with_manifest(
    room: &std::path::Path,
    from: &std::path::Path,
    said: Vec<u8>,
) -> std::path::PathBuf {
    let held = std::fs::read(from).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(held)).unwrap();
    let at = room.join("swapped.tistyx");
    let mut out = zip::ZipWriter::new(std::fs::File::create(&at).unwrap());
    for i in 0..zip.len() {
        let mut one = zip.by_index(i).unwrap();
        let named = one.name().unwrap().to_string();
        let mut body = Vec::new();
        std::io::Read::read_to_end(&mut one, &mut body).unwrap();
        if named == "tisty-docs.json" {
            body = said.clone();
        }
        out.start_file(named, zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut out, &body).unwrap();
    }
    out.finish().unwrap();
    at
}

#[test]
fn a_manifest_past_the_size_a_parcel_may_carry_is_weighed_before_it_is_parsed() {
    const MANIFEST_AT_MOST: usize = 16 * 1024 * 1024;

    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Sola\n\nnada mas", None, None);
    let box_at = room.path().join("una.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let heavy = with_manifest(room.path(), &box_at, vec![b'a'; MANIFEST_AT_MOST + 1]);
    let mut there = Room::new(room.path(), "theirs");
    let refused = parcel::read(
        &there.paths,
        &there.state,
        &there.dev.clone(),
        &heavy,
        &Along::default(),
    );

    assert!(
        matches!(refused, Err(tisty_core::Error::TooBig)),
        "a manifest nobody could have written was read anyway: {refused:?}"
    );
    assert!(there.state.docs.is_empty());
    there.seq += 1;
}

#[test]
fn a_manifest_that_just_fits_is_read_rather_than_turned_away_for_its_weight() {
    const MANIFEST_AT_MOST: usize = 16 * 1024 * 1024;

    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Sola\n\nnada mas", None, None);
    let box_at = room.path().join("una.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let brim = with_manifest(room.path(), &box_at, vec![b'a'; MANIFEST_AT_MOST]);
    let mut there = Room::new(room.path(), "theirs");
    let refused = parcel::read(
        &there.paths,
        &there.state,
        &there.dev.clone(),
        &brim,
        &Along::default(),
    );

    assert!(
        !matches!(refused, Err(tisty_core::Error::TooBig)),
        "the last byte that fits was called one too many"
    );
    assert!(refused.is_err(), "it is still not a manifest");
    there.seq += 1;
}

fn manifest_of(docs: usize, folders: usize) -> Vec<u8> {
    let mut said = String::from(r#"{"kind":"tisty-docs","version":1,"from":"mine","folders":["#);
    for n in 0..folders {
        if n > 0 {
            said.push(',');
        }
        said.push_str(&format!(r#"{{"id":"f{n}","name":"n","order":"a0"}}"#));
    }
    said.push_str(r#"],"docs":["#);
    for n in 0..docs {
        if n > 0 {
            said.push(',');
        }
        said.push_str(&format!(r#"{{"file":"d{n}.md","order":"a0"}}"#));
    }
    said.push_str("]}");
    said.into_bytes()
}

fn turned_away(room: &tempfile::TempDir, said: Vec<u8>) -> Result<(), tisty_core::Error> {
    let mut here = Room::new(room.path(), "mine");
    here.doc("# Sola\n\nnada mas", None, None);
    let box_at = room.path().join("una.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let swapped = with_manifest(room.path(), &box_at, said);
    let mut there = Room::new(room.path(), "theirs");
    let out = parcel::read(
        &there.paths,
        &there.state,
        &there.dev.clone(),
        &swapped,
        &Along::default(),
    );
    there.seq += 1;
    out.map(|_| ())
}

#[test]
fn a_manifest_naming_more_documents_than_a_parcel_may_hold_is_turned_away() {
    const PAPERS_AT_MOST: usize = 50_000;

    let room = tmp();
    let refused = turned_away(&room, manifest_of(PAPERS_AT_MOST + 1, 0));

    assert!(
        matches!(refused, Err(tisty_core::Error::TooBig)),
        "a manifest with no end of documents was read anyway: {refused:?}"
    );
}

#[test]
fn a_manifest_naming_more_folders_than_a_parcel_may_hold_is_turned_away_too() {
    const PAPERS_AT_MOST: usize = 50_000;

    let room = tmp();
    let refused = turned_away(&room, manifest_of(0, PAPERS_AT_MOST + 1));

    assert!(
        matches!(refused, Err(tisty_core::Error::TooBig)),
        "the folders are counted against the same ceiling: {refused:?}"
    );
}

#[test]
fn a_manifest_naming_exactly_as_many_documents_as_fit_is_not_turned_away_for_its_count() {
    const PAPERS_AT_MOST: usize = 50_000;

    let room = tmp();
    let refused = turned_away(&room, manifest_of(PAPERS_AT_MOST, 0));

    assert!(
        !matches!(refused, Err(tisty_core::Error::TooBig)),
        "the last document that fits was counted as one too many"
    );

    let room = tmp();
    let refused = turned_away(&room, manifest_of(0, PAPERS_AT_MOST));

    assert!(
        !matches!(refused, Err(tisty_core::Error::TooBig)),
        "the last folder that fits was counted as one too many"
    );
}

fn locked_with_work(room: &std::path::Path, work: u8) -> std::path::PathBuf {
    let mut here = Room::new(room, "mine");
    here.doc("# Acta\n\nlo mio", None, None);
    let box_at = room.join(format!("work-{work}.tistyx"));
    parcel::written(
        &here.paths,
        &here.state,
        &[],
        &box_at,
        &Along::default(),
        Some("123456"),
    )
    .unwrap();

    let mut said = std::fs::read(&box_at).unwrap();
    said[8] = work;
    std::fs::write(&box_at, &said).unwrap();
    box_at
}

fn opened_with(room: &std::path::Path, at: &std::path::Path) -> Result<(), tisty_core::Error> {
    let mut fresh = Room::new(room, "fresh");
    let out = parcel::taken(
        &fresh.paths,
        &fresh.state,
        &fresh.dev.clone(),
        at,
        &Along::default(),
        Some("123456"),
    );
    fresh.seq += 1;
    out.map(|_| ())
}

#[test]
fn a_parcel_asking_for_more_work_than_anyone_would_have_written_is_turned_away() {
    let room = tmp();

    for said in [40u8, 19, 13, 0] {
        let at = locked_with_work(room.path(), said);
        let refused = opened_with(room.path(), &at);

        assert!(
            matches!(refused, Err(tisty_core::Error::NotAParcel(_))),
            "a stranger asked for work {said} and it was ground out anyway: {refused:?}"
        );
    }
}

#[test]
fn a_parcel_at_either_end_of_the_work_it_may_ask_for_is_read_rather_than_refused() {
    let room = tmp();

    for said in [14u8, 18] {
        let at = locked_with_work(room.path(), said);
        let refused = opened_with(room.path(), &at);

        assert!(
            matches!(refused, Err(tisty_core::Error::WrongNumber)),
            "work {said} is inside what a parcel may ask for, so it got as far as the key: {refused:?}"
        );
    }
}

#[test]
fn a_parcel_says_what_it_is_to_somebody_who_has_never_heard_of_tisty() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);

    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let file = std::fs::File::open(&box_at).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    let mut said = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("README.txt").unwrap(), &mut said).unwrap();

    assert!(said.contains("ordinary zip"), "{said}");
    assert!(said.contains("docs/"), "{said}");
    assert!(
        said.contains("https://github.com/rgdevment/Tisty"),
        "{said}"
    );
    assert!(said.contains("zip corriente"), "{said}");

    let mut there = Room::new(room.path(), "theirs");
    let landed = there.take_in(&box_at);
    assert_eq!((landed.docs, landed.pages, landed.folders), (3, 1, 2));
    assert_eq!(landed.missed, 0);
}

#[test]
fn a_parcel_from_before_pages_answered_for_themselves_lands_them_covered_and_not_marked() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (book, _) = here.doc("# Actas", None, None);
    here.doc("# Marzo", None, Some(book));
    here.tell(Op::DocArchive { id: book });
    let box_at = room.path().join("vieja.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let held = std::fs::read(&box_at).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(held)).unwrap();
    let mut said = Vec::new();
    {
        let mut one = zip.by_name("tisty-docs.json").unwrap();
        std::io::Read::read_to_end(&mut one, &mut said).unwrap();
    }
    let mut manifest: serde_json::Value = serde_json::from_slice(&said).unwrap();
    for one in manifest["docs"].as_array_mut().unwrap() {
        if one.get("page_of").is_some_and(|up| !up.is_null()) {
            one.as_object_mut().unwrap().remove("away_alone");
            one["archived"] = serde_json::json!(true);
        }
    }
    let older = with_manifest(room.path(), &box_at, serde_json::to_vec(&manifest).unwrap());

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&older);

    let landed = there.state.docs.values().find(|one| one.page_of.is_some());
    let page = landed.expect("the page came in with its document").id;
    assert!(
        !there.state.docs[&page].archived,
        "the old parcel said archived because the document was; a mark of its own outlives it"
    );
    let up = there.state.docs[&page].page_of.unwrap();
    there.tell(Op::DocUnarchive { id: up });
    assert!(
        !there.state.held_away(&there.state.docs[&page]),
        "bringing the document back has to wake what it covered"
    );
}

fn manifest_in(at: &std::path::Path) -> serde_json::Value {
    let held = std::fs::read(at).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(held)).unwrap();
    let mut said = Vec::new();
    let mut one = zip.by_name("tisty-docs.json").unwrap();
    std::io::Read::read_to_end(&mut one, &mut said).unwrap();
    serde_json::from_slice(&said).unwrap()
}

#[test]
fn a_page_put_away_on_its_own_comes_out_of_the_parcel_the_same_way() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (book, _) = here.doc("# Actas", None, None);
    let (march, _) = here.doc("# Marzo", None, Some(book));
    here.doc("# Abril", None, Some(book));
    here.tell(Op::DocArchive { id: march });
    let box_at = room.path().join("mixta.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    assert_eq!(
        manifest_in(&box_at)["version"],
        serde_json::json!(3),
        "a parcel says which Tisty wrote it"
    );

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let landed = there.titled("Marzo");
    assert!(landed.archived, "the page was apart, and it lands apart");
    let other = there.titled("Abril");
    assert!(
        !other.archived && !there.state.held_away(other),
        "and the one that was awake stays awake"
    );
    assert!(!there.titled("Actas").archived);
}

#[test]
fn every_parcel_says_it_speaks_tistys_own_words_so_an_older_tisty_turns_it_away() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (book, _) = here.doc("# Actas", None, None);
    here.doc("# Marzo", None, Some(book));
    let box_at = room.path().join("llana.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    assert_eq!(
        manifest_in(&box_at)["version"],
        serde_json::json!(3),
        "its documents are in Tisty's own words, which an older Tisty cannot read"
    );
}

fn parcel_with_a_document_at_level(
    room: &tempfile::TempDir,
    here: &mut Room,
    level: usize,
) -> PathBuf {
    let mut at = None;
    for n in 1..=level {
        at = Some(here.folder(&format!("nivel {n}"), at, "home"));
    }
    here.doc(
        "# Hondo

texto",
        at,
        None,
    );
    let box_at = room.path().join(format!("nivel-{level}.tistyx"));
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();
    box_at
}

#[test]
fn a_parcel_with_folders_no_deeper_than_the_fourth_level_is_written_as_version_three() {
    for level in [1, 4] {
        let room = tmp();
        let mut here = Room::new(room.path(), "mine");
        let box_at = parcel_with_a_document_at_level(&room, &mut here, level);

        assert_eq!(
            manifest_in(&box_at)["version"],
            serde_json::json!(3),
            "level {level} is within what an older Tisty holds"
        );
    }
}

#[test]
fn a_parcel_with_no_folders_at_all_is_written_as_version_three() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Suelto

texto",
        None,
        None,
    );
    let box_at = room.path().join("sin-carpetas.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    assert_eq!(manifest_in(&box_at)["version"], serde_json::json!(3));
}

#[test]
fn a_parcel_with_folders_on_the_fifth_or_sixth_level_is_written_as_version_four() {
    for level in [5, 6] {
        let room = tmp();
        let mut here = Room::new(room.path(), "mine");
        let box_at = parcel_with_a_document_at_level(&room, &mut here, level);

        assert_eq!(
            manifest_in(&box_at)["version"],
            serde_json::json!(4),
            "level {level} is deeper than an older Tisty holds"
        );
    }
}

#[test]
fn a_parcel_six_folders_deep_lands_with_all_six_levels() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = parcel_with_a_document_at_level(&room, &mut here, 6);

    let mut there = Room::new(room.path(), "theirs");
    let landed = there.take_in(&box_at);

    assert_eq!(landed.folders, 6);
    let sixth = there.shelf("nivel 6");
    assert_eq!(there.state.depth(Some(sixth.id)), 6);
    assert_eq!(there.titled("Hondo").folder, Some(sixth.id));
}

#[test]
fn a_parcel_that_only_a_newer_version_would_hold_is_turned_away_as_newer() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = parcel_with_a_document_at_level(&room, &mut here, 5);
    let ahead = room.path().join("ahead.tistyx");
    std::fs::copy(&box_at, &ahead).unwrap();
    reworded(&ahead, |manifest| {
        manifest["version"] = serde_json::json!(5)
    });

    let there = Room::new(room.path(), "theirs");
    let refused = parcel::read(
        &there.paths,
        &there.state,
        &there.dev.clone(),
        &ahead,
        &Along::default(),
    );
    assert!(matches!(refused, Err(tisty_core::Error::ParcelNewer(5))));
}

#[test]
fn what_an_assistant_marked_travels_with_the_document_it_marked() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let (doc, _) = here.doc("# Actas", None, None);
    here.tell(Op::DocFlag {
        id: doc,
        d: tisty_core::event::Flag::new("it has had its day"),
    });
    let box_at = room.path().join("marcada.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let landed = there.titled("Actas");
    assert_eq!(
        landed.flagged.as_ref().map(|one| one.body.as_str()),
        Some("it has had its day"),
        "the person still has it to answer wherever the parcel lands"
    );
    assert_ne!(
        landed.flagged.as_ref().map(|one| one.by.clone()),
        Some(here.dev.clone()),
        "a parcel goes to other people, and the machine that wrote the mark is not theirs to keep"
    );
}

#[test]
fn a_store_restored_elsewhere_no_longer_recognises_the_parcels_it_handed_out() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.tell(Op::Signed {
        d: tisty_core::event::Signature {
            alias: Some("rgdevment".into()),
            ..Default::default()
        },
    });
    let named = tisty_core::store::identity(here.paths.store()).unwrap();
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );
    let box_at = room.path().join("lo-que-reparti.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let zip = room.path().join("respaldo.zip");
    tisty_core::backup::write(here.data(), &zip, room.path(), None).unwrap();

    let there = tmp();
    let far = Paths::new(there.path().join("data"), there.path().join("config"));
    tisty_core::backup::read(&far, &zip).unwrap();
    assert_eq!(
        tisty_core::store::peek_identity(far.store()).as_deref(),
        Some(named.as_str()),
        "the copy did not bring the name of the store, so nothing below is being tested"
    );

    let mut back = Room::at(far, "back");
    back.take_in(&box_at);

    let acta = back.titled("Acta");
    assert_eq!(
        back.state.author_of(acta),
        Some("rgdevment"),
        "the alias inside the parcel is still read"
    );
    assert!(
        acta.guest,
        "a copy carries the store's name and not what proves it, so its own parcels land as a stranger's"
    );
}

#[test]
fn a_store_started_over_can_still_be_put_back_from_the_zip_alone() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let named = tisty_core::store::identity(here.paths.store()).unwrap();
    here.doc(
        "# Acta

lo mio",
        None,
        None,
    );

    let box_at = room.path().join("lo-que-reparti.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let zip = room.path().join("before-joining.zip");
    tisty_core::backup::reset(&here.paths, &zip, room.path(), None).unwrap();
    assert_eq!(
        tisty_core::store::peek_identity(here.paths.store()),
        None,
        "starting over kept the name of the store it replaced"
    );

    tisty_core::backup::read(&here.paths, &zip).unwrap();
    assert_eq!(
        tisty_core::store::peek_identity(here.paths.store()).as_deref(),
        Some(named.as_str()),
        "the zip did not bring the name of the store back"
    );

    let mut back = Room::at(here.paths.clone(), "back");
    back.take_in(&box_at);

    let acta = back.titled("Acta");
    assert!(
        !acta.guest,
        "the key is named after the store, so putting the store back is enough: nothing was set aside by hand and its own parcel still landed as a stranger's"
    );
}

#[test]
fn a_parcel_locked_by_an_earlier_build_still_opens_with_its_number() {
    let room = tmp();
    let mut fresh = Room::new(room.path(), "after");
    let sealed = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/locked-before-the-crypto-moved.tistyx");
    assert!(parcel::locked(&sealed));

    let (landed, ops) = parcel::taken_answering(
        &fresh.paths,
        &fresh.state,
        &fresh.dev.clone(),
        &sealed,
        &Along::default(),
        Some("123456"),
        Some(Answer::Mine),
    )
    .unwrap();
    assert_eq!(landed.docs, 1);
    for op in ops {
        fresh.tell(op);
    }

    let file = fresh.titled("Minutes").file.clone();
    assert!(
        fresh
            .body(&file)
            .contains("sealed before the crypto crates moved")
    );
}

#[test]
fn a_parcel_an_older_tisty_wrote_lands_in_tistys_own_words() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    here.doc(
        "# Viejo\n\n<mark data-pen=\"green\">ojo</mark> y <u>esto</u>",
        None,
        None,
    );
    let box_at = room.path().join("vieja.tistyx");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();
    let mut said = manifest_in(&box_at);
    said["version"] = serde_json::json!(2);
    let older = with_manifest(room.path(), &box_at, serde_json::to_vec(&said).unwrap());

    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&older);

    let file = there.titled("Viejo").file.clone();
    assert_eq!(there.body(&file), "# Viejo\n\n==ojo=={green} y ++esto++\n");
}

#[test]
fn a_document_in_two_languages_lands_in_two_languages_still_together() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let mut written = |body: &str| {
        let (id, _) = here.doc(body, None, None);
        here.tell(Op::DocSaid {
            id,
            d: Said::of(body),
        });
        id
    };
    let es = written("---\nlang: es\n---\n# Paseos\n");
    let en = written("---\nlang: en\n---\n# Walks\n");
    here.tell(Op::DocTongue {
        id: en,
        d: tisty_core::event::Tongue { of: Some(es) },
    });
    let box_at = room.path().join("both.tistyx");
    let files: Vec<String> = [es, en]
        .iter()
        .map(|id| here.state.docs[id].file.clone())
        .collect();

    parcel::write(&here.paths, &here.state, &files, &box_at, &Along::default()).unwrap();
    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let walks = there.titled("Walks").id;
    let langs: Vec<Option<String>> = there
        .state
        .tongues_of(walks)
        .iter()
        .map(|one| one.lang.clone())
        .collect();
    assert_eq!(langs, vec![Some("es".to_string()), Some("en".to_string())]);
}

#[test]
fn two_languages_that_travel_without_their_anchor_land_still_together() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let mut written = |body: &str| {
        let (id, _) = here.doc(body, None, None);
        here.tell(Op::DocSaid {
            id,
            d: Said::of(body),
        });
        id
    };
    let es = written("---\nlang: es\n---\n# Paseos\n");
    let en = written("---\nlang: en\n---\n# Walks\n");
    let pt = written("---\nlang: pt\n---\n# Passeios\n");
    for one in [en, pt] {
        here.tell(Op::DocTongue {
            id: one,
            d: tisty_core::event::Tongue { of: Some(es) },
        });
    }
    let box_at = room.path().join("two.tistyx");
    let files: Vec<String> = [en, pt]
        .iter()
        .map(|id| here.state.docs[id].file.clone())
        .collect();

    parcel::write(&here.paths, &here.state, &files, &box_at, &Along::default()).unwrap();
    let mut there = Room::new(room.path(), "theirs");
    there.take_in(&box_at);

    let walks = there.titled("Walks").id;
    assert_eq!(there.state.tongues_of(walks).len(), 2);
}

#[test]
fn a_parcel_never_carries_what_an_agent_noted_about_a_document() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    let obra = here.titled("Obra").id;
    here.tell(Op::DocGist {
        id: obra,
        d: tisty_core::event::Gist {
            print: "print".into(),
            summary: "solo para agentes".into(),
            notes: "tampoco esto".into(),
        },
    });
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let file = std::fs::File::open(&box_at).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    for i in 0..zip.len() {
        let mut one = zip.by_index(i).unwrap();
        let mut held = Vec::new();
        std::io::Read::read_to_end(&mut one, &mut held).unwrap();
        let said = String::from_utf8_lossy(&held);
        assert!(
            !said.contains("solo para agentes") && !said.contains("tampoco esto"),
            "{}: {said}",
            one.name().unwrap()
        );
    }
}

#[test]
fn a_parcel_never_carries_a_note_an_older_build_kept_on_this_machine() {
    let room = tmp();
    let mut here = Room::new(room.path(), "mine");
    let box_at = filled(&mut here);
    let obra = here.titled("Obra").file.clone();
    let cache = tisty_core::cache::Cache::open(here.paths.cache())
        .unwrap()
        .unwrap();
    let kept = tisty_core::docs::Gist {
        print: "print".into(),
        summary: "solo de este equipo".into(),
        notes: "tampoco esto".into(),
        at: jiff::Timestamp::UNIX_EPOCH,
        by: None,
    };
    assert!(cache.note_gist(&obra, &kept));
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    let file = std::fs::File::open(&box_at).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    for i in 0..zip.len() {
        let mut one = zip.by_index(i).unwrap();
        let mut held = Vec::new();
        std::io::Read::read_to_end(&mut one, &mut held).unwrap();
        let said = String::from_utf8_lossy(&held);
        assert!(
            !said.contains("solo de este equipo") && !said.contains("tampoco esto"),
            "{}: {said}",
            one.name().unwrap()
        );
    }
}

fn mother_in(room: &mut Room, id: Ulid) {
    room.tell(Op::TaskAdd {
        id,
        d: tisty_core::event::TaskAdd::new("Plan the trip", "a0"),
    });
}

fn with_its_mother(room: &mut Room, mother: Ulid) -> DocId {
    let body = format!("---\nwith_task: {mother}\n---\n# Viaje\n\nreservas\n");
    let (id, _) = room.doc(&body, None, None);
    room.tell(Op::DocSaid {
        id,
        d: Said::of(&body),
    });
    id
}

#[test]
fn a_task_line_that_comes_in_a_parcel_waits_for_the_person_before_it_puts_the_document_away() {
    let room = tmp();
    let mother = Ulid::generate();
    let mut here = Room::new(room.path(), "mine");
    mother_in(&mut here, mother);
    let doc = with_its_mother(&mut here, mother);
    here.tell(Op::TaskDone {
        id: mother,
        filled: false,
    });
    assert!(here.state.stowed(doc));

    let box_at = room.path().join("viaje.tistybox");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();

    // A line that came in a parcel is no word of the person's: it waits, in the library, and
    // a parcel cannot hide a document by itself.
    let mut there = Room::new(room.path(), "theirs");
    mother_in(&mut there, mother);
    there.tell(Op::TaskDone {
        id: mother,
        filled: false,
    });
    there.take_in(&box_at);
    let landed = there.titled("Viaje").id;
    assert_eq!(there.state.docs[&landed].with_task, Some(mother));
    assert!(!there.state.stowed(landed), "the line waits for the person");
    assert_eq!(there.state.docs[&landed].with_task_agreed, None);

    // The person's own word, or the next closing of the task, puts it away with the task.
    let body = there.body(&there.state.docs[&landed].file.clone());
    there.tell(Op::DocSaid {
        id: landed,
        d: Said::of(&body).with_task_agreed(),
    });
    assert!(there.state.stowed(landed));
    assert!(!there.state.docs[&landed].archived);
    there.tell(Op::TaskReopen { id: mother });
    assert!(
        !there.state.stowed(landed),
        "reopening the task returned it"
    );
    there.tell(Op::TaskDone {
        id: mother,
        filled: false,
    });
    assert!(there.state.stowed(landed));

    // Where the task is not known, it lands in the archive, as any archived document does.
    let mut apart = Room::new(room.path(), "apart");
    apart.take_in(&box_at);
    let alone = apart.titled("Viaje").id;
    assert!(apart.state.stowed(alone));
    assert!(apart.state.docs[&alone].archived);
}

#[test]
fn a_document_whose_task_is_open_travels_as_one_of_the_library() {
    let room = tmp();
    let mother = Ulid::generate();
    let mut here = Room::new(room.path(), "mine");
    mother_in(&mut here, mother);
    with_its_mother(&mut here, mother);

    let box_at = room.path().join("viaje.tistybox");
    parcel::write(&here.paths, &here.state, &[], &box_at, &Along::default()).unwrap();
    let mut there = Room::new(room.path(), "theirs");
    mother_in(&mut there, mother);
    there.take_in(&box_at);

    let landed = there.titled("Viaje").id;
    assert!(!there.state.stowed(landed));
}
