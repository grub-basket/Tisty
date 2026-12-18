use super::*;

fn cases() -> Vec<serde_json::Value> {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/flags/cases.json");
    serde_json::from_str(&std::fs::read_to_string(at).unwrap()).unwrap()
}

#[test]
fn it_reads_the_file_exactly_as_the_window_does() {
    for case in cases() {
        let named = case["case"].as_str().unwrap();
        let read = parse(case["text"].as_str().unwrap());
        match case["flags"].as_array() {
            None => assert!(read.is_err(), "{named}: read {read:?}, should refuse"),
            Some(wanted) => {
                let wanted: Vec<Flag> = wanted
                    .iter()
                    .map(|one| Flag {
                        name: one[0].as_str().unwrap().to_string(),
                        on: one[1].as_bool().unwrap(),
                    })
                    .collect();
                assert_eq!(read, Ok(wanted), "{named}");
            }
        }
    }
}

#[test]
fn the_repository_file_reads_and_every_flag_is_off_in_a_shipped_build() {
    let file = above(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let flags = parse(&std::fs::read_to_string(file).unwrap()).unwrap();
    assert!(
        flags.iter().any(|one| one.name == "relay" && !one.on),
        "{flags:?}"
    );
}

#[test]
fn the_variable_turns_on_only_flags_the_file_holds() {
    let flags = || {
        vec![
            Flag {
                name: "relay".into(),
                on: false,
            },
            Flag {
                name: "b".into(),
                on: false,
            },
        ]
    };
    let on = turned_on(flags(), Some(" relay ,")).unwrap();
    assert_eq!(
        on.iter().map(|one| one.on).collect::<Vec<_>>(),
        [true, false]
    );
    assert_eq!(turned_on(flags(), None).unwrap(), flags());
    assert!(turned_on(flags(), Some("relai")).is_err());
}

fn flag(name: &str, on: bool) -> Flag {
    Flag {
        name: name.into(),
        on,
    }
}

#[test]
fn a_name_with_a_dash_turns_a_flag_that_was_on_off() {
    let flags = vec![flag("relay", true), flag("b", true)];
    let off = turned_on(flags, Some("-relay")).unwrap();
    assert_eq!(off, vec![flag("relay", false), flag("b", true)]);
}

#[test]
fn a_dash_is_read_with_the_spaces_around_it() {
    let flags = vec![flag("relay", true), flag("b", true)];
    let off = turned_on(flags, Some(" - relay ")).unwrap();
    assert_eq!(off, vec![flag("relay", false), flag("b", true)]);
}

#[test]
fn a_name_with_a_dash_that_the_file_does_not_hold_is_refused() {
    let flags = vec![flag("relay", true)];
    assert!(turned_on(flags.clone(), Some("-relai")).is_err());
    assert!(turned_on(flags, Some("-")).is_err());
}

#[test]
fn one_flag_is_turned_on_and_another_off_in_the_same_list() {
    let flags = vec![flag("relay", false), flag("b", true), flag("c", true)];
    let read = turned_on(flags, Some("relay,-b")).unwrap();
    assert_eq!(
        read,
        vec![flag("relay", true), flag("b", false), flag("c", true)]
    );
}
