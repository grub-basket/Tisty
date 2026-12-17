use std::path::{Path, PathBuf};
use std::sync::Arc;

use tisty_carrier::{Carrier, Here, Round, Way};
use tisty_core::Paths;
use tisty_core::config::Holds;

use super::*;
use crate::testing_cloud::{Machine, Provider};
use crate::{Desk, Ledger};

#[test]
fn a_missing_document_the_log_names_is_coming() {
    let room = tempfile::tempdir().unwrap();

    let refused = doc(room.path(), "dev_a-0001", || true).unwrap_err();

    assert_eq!(refused.code, "docComing");
    assert_eq!(refused.name.as_deref(), Some("dev_a-0001"));
}

#[test]
fn a_missing_document_nobody_names_is_missing() {
    let room = tempfile::tempdir().unwrap();

    let refused = doc(room.path(), "dev_a-0001", || false).unwrap_err();

    assert_eq!(refused.code, "noSuchDoc");
}

#[test]
fn a_document_that_is_there_comes_back_as_written() {
    let room = tempfile::tempdir().unwrap();
    tisty_core::docs::write(room.path(), "dev_a-0001", "# Plan\n\nlo primero\n").unwrap();

    let body = doc(room.path(), "dev_a-0001", || unreachable!()).unwrap();

    assert_eq!(body, "# Plan\n\nlo primero\n");
}

#[test]
fn sizes_are_weighed_in_decimal_units() {
    assert_eq!(weighed(999), "999 B");
    assert_eq!(weighed(1_500), "1.5 kB");
    assert_eq!(weighed(2_000_000), "2.0 MB");
}

#[test]
fn a_file_that_is_no_hole_is_told_as_unreadable() {
    let room = tempfile::tempdir().unwrap();
    let plain = room.path().join("a.png");
    std::fs::write(&plain, b"x").unwrap();

    assert_eq!(unopened(&plain, "attachments/a.png").code, "cannotRead");
}

fn an_attachment_up_in_the_cloud(room: &Path) -> (Machine, Machine, String, Vec<u8>) {
    let remote = Arc::new(Provider::at(room.join("provider")));
    let mut desktop = Machine::at(room, "desktop", &remote);
    let phone = Machine::at(room, "phone", &remote);
    desktop.vouches_for(&phone);
    phone.vouches_for(&desktop);
    let body = b"los bytes de una foto".to_vec();
    let source = room.join("foto-source.png");
    std::fs::write(&source, &body).unwrap();
    let kept = tisty_core::attach::keep(
        &source,
        desktop.desk.paths().data(),
        tisty_core::attach::COPIED_IN_DOC,
    )
    .unwrap();
    desktop
        .desk
        .commit_all(vec![kept.told(tisty_core::attach::Via::Window)])
        .unwrap();
    desktop.carry(Way::Both, Holds::Everywhere);
    phone.carry(Way::Pull, Holds::Mine);
    (desktop, phone, kept.at, body)
}

fn vouching() -> impl Fn(&Path, &str, Option<&str>) -> Option<bool> {
    |_, _, _| Some(true)
}

#[test]
fn an_attachment_brought_down_on_demand_stays_through_a_round_that_holds_mine() {
    let room = tempfile::tempdir().unwrap();
    let (_desktop, mut phone, reference, body) = an_attachment_up_in_the_cloud(room.path());
    let on_disk = tisty_core::attach::resolve(&reference, &phone.here.data).unwrap();
    assert!(!on_disk.exists(), "the phone had it before it was opened");
    let at = phone.looking(&reference);
    assert_eq!(at.weight, Some(body.len() as u64));

    let read = attachment(&reference, &at, &vouching()).unwrap();

    assert_eq!(read, body);
    assert!(on_disk.is_file(), "it was not kept after being opened");

    let moved = phone.carry(Way::Both, Holds::Mine);

    assert!(
        moved.let_go.is_empty(),
        "a Mine round let go: {:?}",
        moved.let_go
    );
    assert_eq!(std::fs::read(&on_disk).unwrap(), body);
    let again = attachment(&reference, &phone.looking(&reference), &vouching()).unwrap();
    assert_eq!(again, body);
}

#[test]
fn an_attachment_not_in_the_log_is_not_found_in_the_cloud() {
    let room = tempfile::tempdir().unwrap();
    let (_desktop, mut phone, _, _) = an_attachment_up_in_the_cloud(room.path());
    let at = phone.looking("attachments/nada-0123456789.png");

    let refused = attachment("attachments/nada-0123456789.png", &at, &vouching()).unwrap_err();

    assert_eq!(refused.code, "cloudLater");
}

struct Beside {
    desk: Ledger,
    carrier: tisty_carrier::Folder,
    here: Here,
    reference: String,
    _room: tempfile::TempDir,
}

fn holding_a_big_attachment_beside_a_folder() -> Beside {
    let room = tempfile::tempdir().unwrap();
    let base = room.path().join("desk");
    let paths = Paths::new(base.join("data"), base.join("config"));
    let mut desk = Ledger::open(paths.clone()).unwrap();
    let shared = room.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    let source = room.path().join("video-source.mp4");
    let big = usize::try_from(tisty_core::attach::COPIED_UP_TO).unwrap() + 1;
    std::fs::write(&source, vec![0u8; big]).unwrap();
    let kept =
        tisty_core::attach::keep(&source, paths.data(), tisty_core::attach::COPIED_IN_DOC).unwrap();
    desk.commit_all(vec![kept.told(tisty_core::attach::Via::Window)])
        .unwrap();
    Beside {
        here: Here {
            data: paths.data().to_path_buf(),
            aside: base.join("cache"),
            device: desk.config().device_id.0.clone(),
        },
        carrier: tisty_carrier::Folder::at(shared),
        reference: kept.at,
        desk,
        _room: room,
    }
}

impl Beside {
    fn carry(&self, holds: Holds) -> tisty_carrier::Moved {
        let mut saying = |_| {};
        self.carrier
            .carry(
                &self.here,
                Round {
                    way: Way::Both,
                    alive: &[],
                    holds,
                    saying: &mut saying,
                },
            )
            .unwrap()
    }

    fn here(&self) -> PathBuf {
        tisty_core::attach::resolve(&self.reference, &self.here.data).unwrap()
    }

    fn there(&self) -> PathBuf {
        tisty_core::attach::resolve(&self.reference, self.carrier.place().unwrap()).unwrap()
    }
}

#[test]
fn a_big_attachment_stays_through_a_folder_round_that_holds_mine() {
    let beside = holding_a_big_attachment_beside_a_folder();
    assert!(beside.here().is_file());

    let moved = beside.carry(Holds::Mine);

    assert!(
        moved.let_go.is_empty(),
        "a Mine round let go: {:?}",
        moved.let_go
    );
    assert!(beside.here().is_file(), "the big attachment was let go");
    assert!(beside.desk.state().kept.len() == 1);
}

#[test]
fn a_big_attachment_is_let_go_by_a_folder_round_that_holds_shared() {
    let beside = holding_a_big_attachment_beside_a_folder();

    let moved = beside.carry(Holds::Shared);

    assert_eq!(moved.let_go, std::slice::from_ref(&beside.reference));
    assert!(!beside.here().exists(), "the copy here was not let go");
    assert!(beside.there().is_file(), "the copy up there is missing");
}
