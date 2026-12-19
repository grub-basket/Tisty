use super::*;

fn registered(name: &str, uid: u32) -> Registered {
    Registered {
        name: name.to_owned(),
        uid,
        id: format!("id-{name}"),
    }
}

fn names(list: &[WslDistro]) -> Vec<&str> {
    list.iter().map(|one| one.name.as_str()).collect()
}

#[test]
fn listed_keeps_the_order_and_the_ids() {
    let list = listed(
        vec![registered("Ubuntu", 1000), registered("Debian", 1001)],
        &[],
    );
    assert_eq!(names(&list), ["Ubuntu", "Debian"]);
    assert_eq!(list[0].id, "id-Ubuntu");
    assert_eq!(list[1].id, "id-Debian");
}

#[test]
fn listed_marks_running_by_name() {
    let list = listed(
        vec![registered("Ubuntu", 1000), registered("Debian", 1001)],
        &["Debian".to_owned()],
    );
    assert!(!list[0].running);
    assert!(list[1].running);
}

#[test]
fn a_running_name_that_is_not_registered_never_appears() {
    let list = listed(vec![registered("Ubuntu", 1000)], &["Ghost".to_owned()]);
    assert_eq!(names(&list), ["Ubuntu"]);
    assert!(!list[0].running);
}

#[test]
fn listing_nothing_gives_nothing() {
    assert!(listed(Vec::new(), &[]).is_empty());
    assert!(listed(Vec::new(), &["Ubuntu".to_owned()]).is_empty());
}

#[test]
fn the_real_listing_never_panics_and_runs_only_what_is_registered() {
    let known: Vec<String> = Current
        .registered()
        .into_iter()
        .map(|one| one.name)
        .collect();
    for one in distros() {
        if one.running {
            assert!(known.contains(&one.name));
        }
    }
}

#[test]
fn a_distro_serializes_with_its_id_name_and_running() {
    let value = serde_json::to_value(WslDistro {
        id: "a".to_owned(),
        name: "Ubuntu".to_owned(),
        running: true,
    })
    .unwrap();
    assert_eq!(value["id"], "a");
    assert_eq!(value["name"], "Ubuntu");
    assert_eq!(value["running"], true);
}
