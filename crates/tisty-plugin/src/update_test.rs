use std::collections::BTreeMap;

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};

use super::*;
use crate::package::{LISTING, Package, REVIEW};
use crate::trust::{Level, Provenance, Roots, listed, reviewed};
use crate::{admit, manifest};

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn share() -> ShareKey {
    ShareKey::from_bytes(&[2; 32])
}

fn contents_with(
    id: &str,
    version: &str,
    permissions: &str,
    extra: &str,
) -> BTreeMap<String, Vec<u8>> {
    let manifest = format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","permissions":[{permissions}]{extra}}}"#
    );
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.into_bytes());
    all.insert("app.js".to_owned(), b"x".to_vec());
    all
}

#[derive(Clone, Copy)]
enum Seal {
    None,
    Listing,
    ReviewedToChangeTisty,
}

fn admitted(id: &str, version: &str, permissions: &[&str], seal: Seal) -> Admission {
    admitted_with(id, version, permissions, seal, "")
}

fn admitted_with(
    id: &str,
    version: &str,
    permissions: &[&str],
    seal: Seal,
    extra: &str,
) -> Admission {
    let permissions = permissions.join(",");
    let bare = Package::from_contents(contents_with(id, version, &permissions, extra)).unwrap();
    let parsed = manifest::read(bare.manifest()).unwrap();
    let mut all = contents_with(id, version, &permissions, extra);
    let at = Timestamp::from_second(1_000).unwrap();
    match seal {
        Seal::None => {}
        Seal::Listing => {
            let certificate = root(5).certify(&share().public(), at);
            let seal = listed(&share(), &certificate, &parsed, &bare).unwrap();
            all.insert(LISTING.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
        Seal::ReviewedToChangeTisty => {
            let certificate = root(1).certify(&share().public(), at);
            let level = Level::ReviewedToChangeTisty;
            let seal = reviewed(&share(), &certificate, level, &parsed, &bare).unwrap();
            all.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
    }
    let package = Package::from_contents(all).unwrap();
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    admit(
        &package,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
    .unwrap()
}

fn perm(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","required":{required}}}"#)
}

use crate::install::choose;

fn ids(grants: &[Grant]) -> Vec<&str> {
    grants.iter().map(|one| one.id.as_str()).collect()
}

fn loose(version: &str, permissions: &[&str]) -> Admission {
    admitted("kanban-board", version, permissions, Seal::None)
}

fn listed_at(version: &str, permissions: &[&str]) -> Admission {
    admitted("kanban-board", version, permissions, Seal::Listing)
}

fn installed(admission: &Admission, path: Path) -> Installed {
    choose(admission, path, true, &[]).unwrap().unwrap()
}

fn paused(result: Result<Update, Refusal>) -> Paused {
    match result.unwrap() {
        Update::Paused(paused) => paused,
        Update::Ready(_) => panic!("expected the update to pause"),
    }
}

fn ready(result: Result<Update, Refusal>) -> Installed {
    match result.unwrap() {
        Update::Ready(record) => record,
        Update::Paused(_) => panic!("expected the update to be ready"),
    }
}

#[test]
fn the_same_permissions_update_straight_away_keeping_what_was_granted() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::All);
    let incoming = loose("1.1.0", &[&a, &b]);

    let record = ready(update(&was, &incoming));

    assert_eq!(ids(&record.granted), ["store.own", "tasks.write"]);
    assert_eq!(record.version, "1.1.0");
    assert_eq!(record.print, incoming.print());
    assert_ne!(record.print, was.print);
}

#[test]
fn a_new_optional_permission_stays_off_without_pausing() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a]), Path::All);

    let record = ready(update(&was, &loose("1.1.0", &[&a, &b])));

    assert_eq!(ids(&record.granted), ["store.own"]);
    assert_eq!(
        record
            .off()
            .iter()
            .map(|one| one.id.as_str())
            .collect::<Vec<_>>(),
        ["tasks.write"]
    );
}

#[test]
fn a_new_required_permission_pauses_with_that_ask() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", true));
    let was = installed(&loose("1.0.0", &[&a]), Path::All);

    let paused = paused(update(&was, &loose("1.1.0", &[&a, &b])));

    assert_eq!(ids(&paused.asks), ["tasks.write"]);
    assert!(paused.asks[0].required);
}

#[test]
fn an_optional_refused_at_install_stays_refused_without_asking() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::RequiredOnly);

    let record = ready(update(&was, &loose("1.1.0", &[&a, &b])));

    assert_eq!(ids(&record.granted), ["store.own"]);
}

#[test]
fn an_optional_refused_at_install_that_turns_required_is_asked() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::RequiredOnly);
    let now = perm("tasks.write", true);

    let paused = paused(update(&was, &loose("1.1.0", &[&a, &now])));

    assert_eq!(ids(&paused.asks), ["tasks.write"]);
}

#[test]
fn a_folder_widened_to_the_whole_workspace_is_asked() {
    let narrow = r#"{"id":"docs.read","required":true,"folder":"A"}"#;
    let wide = perm("docs.read", true);
    let was = installed(&loose("1.0.0", &[narrow]), Path::All);

    let paused = paused(update(&was, &loose("1.1.0", &[&wide])));

    assert_eq!(ids(&paused.asks), ["docs.read"]);
    assert!(paused.record.granted.is_empty());
}

#[test]
fn an_optional_folder_widened_is_turned_off_not_asked() {
    let narrow = r#"{"id":"docs.read","required":false,"folder":"A"}"#;
    let wide = perm("docs.read", false);
    let was = installed(&loose("1.0.0", &[narrow]), Path::All);

    let record = ready(update(&was, &loose("1.1.0", &[&wide])));

    assert!(record.granted.is_empty());
    assert_eq!(record.off().len(), 1);
}

#[test]
fn more_network_hosts_are_asked() {
    let few = r#"{"id":"network","required":true,"hosts":["a.com"]}"#;
    let more = r#"{"id":"network","required":true,"hosts":["a.com","b.com"]}"#;
    let was = installed(&listed_at("1.0.0", &[few]), Path::All);

    let paused = paused(update(&was, &listed_at("1.1.0", &[more])));

    assert_eq!(ids(&paused.asks), ["network"]);
}

#[test]
fn a_permission_dropped_in_the_update_is_no_longer_granted() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::All);

    let record = ready(update(&was, &loose("1.1.0", &[&a])));

    assert_eq!(ids(&record.granted), ["store.own"]);
    assert_eq!(ids(&record.declared), ["store.own"]);
}

#[test]
fn an_optional_permission_turned_required_keeps_its_grant_without_asking() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::All);
    let now = perm("tasks.write", true);

    let record = ready(update(&was, &loose("1.1.0", &[&a, &now])));

    assert_eq!(ids(&record.granted), ["store.own", "tasks.write"]);
}

#[test]
fn an_update_for_another_plugin_is_refused() {
    let a = perm("store.own", true);
    let was = installed(&loose("1.0.0", &[&a]), Path::All);
    let other = admitted("other-board", "2.0.0", &[&a], Seal::None);

    assert_eq!(
        update(&was, &other),
        Err(Refusal::OtherPlugin("other-board".to_owned()))
    );
}

#[test]
fn the_same_or_a_lower_version_is_not_newer() {
    let a = perm("store.own", true);
    let was = installed(&loose("1.2.0", &[&a]), Path::All);

    assert_eq!(
        update(&was, &loose("1.2.0", &[&a])),
        Err(Refusal::NotNewer("1.2.0".to_owned()))
    );
    assert_eq!(
        update(&was, &loose("1.1.0", &[&a])),
        Err(Refusal::NotNewer("1.1.0".to_owned()))
    );
    assert_eq!(
        update(&was, &loose("1.2.0+again", &[&a])),
        Err(Refusal::NotNewer("1.2.0+again".to_owned()))
    );
}

#[test]
fn a_loose_update_over_a_listed_install_is_refused() {
    let a = perm("store.own", true);
    let was = installed(&listed_at("1.0.0", &[&a]), Path::All);

    assert_eq!(
        update(&was, &loose("1.1.0", &[&a])),
        Err(Refusal::LowerProvenance {
            installed: Provenance::Listed,
            incoming: Provenance::Loose,
        })
    );
}

fn two_asks() -> Paused {
    let (a, b, c) = (
        perm("store.own", true),
        perm("tasks.write", false),
        perm("sync.round", true),
    );
    let was = installed(&listed_at("1.0.0", &[&a]), Path::All);
    paused(update(&was, &listed_at("1.1.0", &[&a, &b, &c])))
}

#[test]
fn approving_all_grants_every_ask() {
    let record = approve(two_asks(), Path::All, true).unwrap().unwrap();
    assert_eq!(ids(&record.granted), ["store.own", "sync.round"]);
    assert_eq!(
        record
            .off()
            .iter()
            .map(|one| one.id.as_str())
            .collect::<Vec<_>>(),
        ["tasks.write"]
    );
}

#[test]
fn an_optional_left_off_can_be_allowed_later_within_the_ceiling() {
    let record = approve(two_asks(), Path::All, true).unwrap().unwrap();
    let off = record.off()[0].clone();

    let record = allow(record, &off, false).unwrap();

    assert_eq!(
        ids(&record.granted),
        ["store.own", "sync.round", "tasks.write"]
    );
    assert!(record.off().is_empty());
    assert_eq!(
        allow(record, &off, false),
        Err(Refusal::NotOffered("tasks.write".to_owned()))
    );
}

#[test]
fn an_optional_over_the_ceiling_cannot_be_allowed() {
    let (a, b) = (perm("store.own", true), perm("sync.round", false));
    let record = installed(&loose("1.0.0", &[&a, &b]), Path::All);
    let over = record.declared[1].clone();

    assert!(record.off().is_empty());
    assert_eq!(
        allow(record, &over, true),
        Err(Refusal::NotOffered("sync.round".to_owned()))
    );
}

#[test]
fn allowing_a_risky_optional_needs_the_warning() {
    let (a, b) = (perm("store.own", true), perm("sync.round", false));
    let record = installed(&listed_at("1.0.0", &[&a, &b]), Path::RequiredOnly);
    let off = record.off()[0].clone();

    assert_eq!(
        allow(record.clone(), &off, false),
        Err(Refusal::WarningUnread("sync.round".to_owned()))
    );
    assert!(allow(record, &off, true).is_ok());
}

#[test]
fn approving_required_only_grants_just_the_required_asks() {
    let record = approve(two_asks(), Path::RequiredOnly, true)
        .unwrap()
        .unwrap();
    assert_eq!(ids(&record.granted), ["store.own", "sync.round"]);
}

#[test]
fn declining_the_asks_installs_nothing() {
    assert_eq!(approve(two_asks(), Path::DontInstall, true), Ok(None));
}

#[test]
fn a_risky_ask_without_the_warning_is_refused() {
    assert_eq!(
        approve(two_asks(), Path::All, false),
        Err(Refusal::WarningUnread("sync.round".to_owned()))
    );
}

fn changing_tisty(version: &str, permissions: &[&str]) -> Admission {
    admitted(
        "kanban-board",
        version,
        permissions,
        Seal::ReviewedToChangeTisty,
    )
}

#[test]
fn a_new_required_permission_still_pauses_a_plugin_reviewed_to_change_tisty() {
    let (a, b) = (perm("store.own", true), perm("settings.tisty", true));
    let was = installed(&changing_tisty("1.0.0", &[&a]), Path::All);
    assert_eq!(was.provenance, Provenance::ReviewedToChangeTisty);

    let paused = paused(update(&was, &changing_tisty("1.1.0", &[&a, &b])));

    assert_eq!(ids(&paused.asks), ["settings.tisty"]);
    assert_eq!(ids(&paused.record.granted), ["store.own"]);
}

#[test]
fn one_more_network_host_pauses_a_plugin_reviewed_to_change_tisty() {
    let few = r#"{"id":"network","required":true,"hosts":["a.com"]}"#;
    let more = r#"{"id":"network","required":true,"hosts":["a.com","b.com"]}"#;
    let was = installed(&changing_tisty("1.0.0", &[few]), Path::All);

    let paused = paused(update(&was, &changing_tisty("1.1.0", &[more])));

    assert_eq!(ids(&paused.asks), ["network"]);
}

const SKILLS: &str = "{home}/.claude/skills/**";
const AGENTS: &str = "{env:CODEX_HOME}/skills/**";
const PROMPTS: &str = "{env:CODEX_HOME}/prompts/**";

fn linking(version: &str, named: &[&str]) -> Admission {
    let list = named
        .iter()
        .map(|one| format!("\"{one}\""))
        .collect::<Vec<_>>()
        .join(",");
    admitted_with(
        "kanban-board",
        version,
        &[&perm("linked.read", true)],
        Seal::ReviewedToChangeTisty,
        &format!(r#","linked":[{list}]"#),
    )
}

fn approved(named: &[&str], approve: &[&str]) -> Installed {
    let mut record = installed(&linking("1.0.0", named), Path::All);
    let named: Vec<String> = named.iter().map(|one| (*one).to_owned()).collect();
    let approve: Vec<String> = approve.iter().map(|one| (*one).to_owned()).collect();
    record.approve_linked(&named, &approve).unwrap();
    record
}

#[test]
fn an_update_keeps_the_approved_linked_patterns_the_new_manifest_still_names() {
    let was = approved(&[SKILLS, AGENTS], &[SKILLS, AGENTS]);

    let record = ready(update(&was, &linking("1.1.0", &[SKILLS, AGENTS])));

    assert_eq!(record.linked, was.linked);
    assert_eq!(record.linked.len(), 2);
}

#[test]
fn an_update_drops_the_approved_linked_patterns_the_new_manifest_no_longer_names() {
    let was = approved(&[SKILLS, AGENTS], &[SKILLS, AGENTS]);

    let record = ready(update(&was, &linking("1.1.0", &[AGENTS])));

    assert_eq!(record.linked, [AGENTS]);
}

#[test]
fn an_update_does_not_approve_a_linked_pattern_it_newly_adds() {
    let was = approved(&[SKILLS], &[SKILLS]);

    let record = ready(update(&was, &linking("1.1.0", &[SKILLS, PROMPTS])));

    assert_eq!(record.linked, [SKILLS]);
}

#[test]
fn an_update_of_a_plugin_with_nothing_approved_approves_nothing() {
    let was = approved(&[SKILLS], &[]);

    let record = ready(update(&was, &linking("1.1.0", &[SKILLS, PROMPTS])));

    assert!(record.linked.is_empty());
}
