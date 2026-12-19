use serde_json::json;

use super::*;
use crate::places::{Making, Place as Where, Ruled};

#[test]
fn the_diary_is_declared_as_its_manifest_will_say_it() {
    assert_eq!(
        serde_json::to_value(&*DIARY).unwrap(),
        json!({
            "kind": "diary",
            "marker": { "field": "diary", "value": "on" },
            "made_by": "person",
            "write": { "mode": "append-dated", "signed": true, "rewrite": "no", "attach": false },
            "place": { "makes": false, "takes_pages": false, "moves": false, "copies": false, "goes": true },
            "policy": {
                "agents": "closed",
                "share": "never",
                "plugins": "own",
                "indices": { "brain": false, "alike": false, "review": false, "forgotten": false },
                "notes": false,
            },
            "texts": {
                "agents.marker": DIARY.texts["agents.marker"],
                "agents.rewrite": DIARY.texts["agents.rewrite"],
                "copies": "diaryIsOne",
                "makes": "diaryHoldsOnlyDays",
                "moves": "diaryStaysPut",
                "takes_pages": "diaryHoldsOnlyDays",
            },
        })
    );
}

#[test]
fn ideas_are_declared_as_their_manifest_will_say_it() {
    assert_eq!(
        serde_json::to_value(&*IDEAS).unwrap(),
        json!({
            "kind": "ideas",
            "marker": { "field": "brainstorm", "value": "on" },
            "made_by": "agents",
            "name": { "reserved": "Ideas", "one": true },
            "write": { "mode": "append-entries", "signed": false, "rewrite": "keep-entries", "attach": false },
            "entries": {
                "callout": "IDEA",
                "head": ["minute", "colour"],
                "at_most": 140,
                "per_call": 50,
                "markable": true,
                "marked_frozen": true,
                "leave_when_filed": true,
                "no_return": true,
            },
            "place": { "makes": false, "takes_pages": false, "moves": false, "copies": false, "goes": false },
            "policy": {
                "agents": "open",
                "share": "never",
                "plugins": "visible",
                "indices": { "brain": true, "alike": true, "review": true, "forgotten": false },
                "notes": true,
            },
            "texts": {
                "copies": "ideasAreOne",
                "goes": "ideasStay",
                "makes": "ideasHoldOnlyIdeas",
                "moves": "ideasStayPut",
                "takes_pages": "ideasHoldNoPages",
            },
        })
    );
}

#[test]
fn a_declaration_reads_back_from_its_manifest_form() {
    for one in built_in() {
        let said = serde_json::to_string(one).unwrap();
        let read: Declaration = serde_json::from_str(&said).unwrap();
        assert_eq!(&read, one);
    }
}

#[test]
fn what_each_built_in_proposes_is_what_the_policy_keeps_as_its_floor() {
    for one in built_in() {
        let floor = crate::policy::floor(&one.kind);
        assert_eq!(one.policy.agents, Some(floor.agents), "{}", one.kind);
        assert_eq!(one.policy.share, Some(floor.share), "{}", one.kind);
        assert_eq!(one.policy.plugins, Some(floor.plugins), "{}", one.kind);
        assert_eq!(one.policy.indices, Some(floor.indices), "{}", one.kind);
        assert_eq!(one.policy.notes, Some(floor.notes), "{}", one.kind);
    }
    assert_eq!(declared("diary"), Some(&*DIARY));
    assert_eq!(declared("ideas"), Some(&*IDEAS));
    assert_eq!(declared("doc"), None);
}

#[test]
fn the_places_of_the_diary_and_ideas_refuse_as_they_always_did() {
    let every = [
        Making::Doc,
        Making::Diagram,
        Making::Folder,
        Making::Import,
        Making::Parcel,
    ];
    for what in every {
        assert_eq!(Where::Diary.makes(what), Err(Ruled("diaryHoldsOnlyDays")));
        assert_eq!(Where::Ideas.makes(what), Err(Ruled("ideasHoldOnlyIdeas")));
        assert_eq!(Where::Plain.makes(what), Ok(()));
    }
    assert_eq!(Where::Diary.takes_pages(), Err(Ruled("diaryHoldsOnlyDays")));
    assert_eq!(Where::Diary.moves(), Err(Ruled("diaryStaysPut")));
    assert_eq!(Where::Diary.copies(), Err(Ruled("diaryIsOne")));
    assert_eq!(Where::Diary.goes(), Ok(()));
    assert_eq!(Where::Ideas.takes_pages(), Err(Ruled("ideasHoldNoPages")));
    assert_eq!(Where::Ideas.moves(), Err(Ruled("ideasStayPut")));
    assert_eq!(Where::Ideas.copies(), Err(Ruled("ideasAreOne")));
    assert_eq!(Where::Ideas.goes(), Err(Ruled("ideasStay")));
    assert_eq!(Where::Agents.makes(Making::Doc), Ok(()));
    assert_eq!(
        Where::Agents.makes(Making::Folder),
        Err(Ruled("agentsHoldOnlyRules"))
    );
    assert_eq!(Where::Agents.moves(), Ok(()));
}

#[test]
fn the_diary_is_told_by_its_mark_in_any_case_and_names_the_document_it_refuses() {
    assert!(DIARY.marks("---\ndiary: on\n---\n# Diario\n"));
    assert!(DIARY.marks("---\nDiary: ON\n---\n# Diario\n"));
    assert!(!DIARY.marks("---\ndiary: off\n---\n# Diario\n"));
    assert!(!DIARY.marks("# diary: on\n"));
    assert!(IDEAS.marks("---\nview: notes\nbrainstorm: on\n---\n# Ideas\n"));
    assert!(!IDEAS.marks("---\ndiary: on\n---\n"));
    for body in [
        "---\ndiary: on\n---\n",
        "---\nDiary: ON\n---\n",
        "---\ndiary: off\n---\n",
        "# diary: on\n",
        "",
    ] {
        assert_eq!(
            DIARY.marks(body),
            tisty_markdown::front::diary(body),
            "{body:?}"
        );
    }
    assert!(
        DIARY
            .said("agents.rewrite", "«Diario 2026»")
            .starts_with("«Diario 2026» is the person's diary")
    );
    assert_eq!(DIARY.said("nothing", "x"), "");
}
