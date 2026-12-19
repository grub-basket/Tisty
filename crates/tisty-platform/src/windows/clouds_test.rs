use std::path::{Path, PathBuf};

use super::{System, drive_of, shallowest, shared_as, stored_root};
use crate::CloudFolders;
use crate::contracts::clouds::cloud::{DRIVE, FILEN, PCLOUD, PROTON, SYNC_COM, TRESORIT};

#[test]
fn a_share_is_away_and_a_local_disk_is_not() {
    assert!(System.away(Path::new(r"\\nas\tasks")));
    assert!(System.away(Path::new("//nas/tasks")));
    assert!(!System.away(Path::new(r"D:\tasks")));
}

#[test]
fn google_drive_comes_first_on_windows() {
    assert_eq!(System.ordered().first().map(|(key, _)| *key), Some(DRIVE));
}

#[test]
fn a_drive_letter_is_told_by_the_share_behind_it() {
    let tresorit = Path::new(
        r"\\?\UNC\tresoritdrive_0a1b2c.drive.tresorit.com\Tresorit Drive(0000AAAA-1111)\",
    );
    assert_eq!(
        shared_as(tresorit),
        Some((
            "tresoritdrive_0a1b2c.drive.tresorit.com".into(),
            "Tresorit Drive(0000AAAA-1111)".into()
        ))
    );
    assert_eq!(
        shared_as(Path::new(r"\\Filen\Filen\")),
        Some(("Filen".into(), "Filen".into()))
    );
    assert_eq!(shared_as(Path::new(r"\\?\C:\Users")), None);
    assert_eq!(shared_as(Path::new(r"D:\tasks")), None);
}

#[test]
fn the_folder_every_machine_shares_wins_over_other_computers() {
    let mine = PathBuf::from(r"C:\Users\ana\Proton Drive\ana\My files");
    let other = PathBuf::from(r"C:\Users\ana\Proton Drive\ana\Other computers\Laptop");
    assert_eq!(shallowest(vec![other, mine.clone()]), Some(mine));
    assert_eq!(shallowest(Vec::new()), None);
}

#[test]
fn the_new_clouds_are_offered_after_the_known_ones() {
    let keys: Vec<_> = System.ordered().into_iter().map(|(key, _)| key).collect();
    assert_eq!(&keys[4..], &[PROTON, TRESORIT, FILEN, PCLOUD, SYNC_COM]);
}

#[test]
fn pcloud_is_on_the_letter_it_stored_or_on_p() {
    assert_eq!(drive_of("Q:"), PathBuf::from(r"Q:\"));
    assert_eq!(drive_of("q:\\"), PathBuf::from(r"Q:\"));
    assert_eq!(drive_of(""), PathBuf::from(r"P:\"));
    assert_eq!(drive_of("pCloud Drive"), PathBuf::from(r"P:\"));
}

#[test]
fn pcloud_says_its_letter_in_its_own_settings() {
    let room = tempfile::tempdir().unwrap();
    let kept = room.path().join("data.db");
    let made = rusqlite::Connection::open(&kept).unwrap();
    made.execute_batch(
        "CREATE TABLE setting (id VARCHAR(16) PRIMARY KEY, value TEXT);
         INSERT INTO setting VALUES ('fsroot', 'R:');",
    )
    .unwrap();
    drop(made);

    assert_eq!(stored_root(&kept).as_deref(), Some("R:"));
    assert_eq!(stored_root(&room.path().join("missing.db")), None);
}
