//! What the gate to Folio does today with the diary and the Ideas sheet, before any document policy reads it.

#[allow(dead_code)]
mod common;

use common::{Home, asked};
use tisty_core::Op;
use tisty_core::model::DocId;
use tisty_sharing::{Asked, Desk, Told, Unshared, citable, gathered};

const DIARY: &str = "---\ndiary: on\n---\n\n# Diario 2026\n";
const IDEAS: &str = "---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n";
const BOTH: &str = "---\ndiary: on\nbrainstorm: on\n---\n\n# Las dos\n";

fn home() -> (tempfile::TempDir, Home) {
    let tmp = tempfile::tempdir().unwrap();
    let home = Home::at(tmp.path());
    (tmp, home)
}

fn desk(home: &Home) -> Desk<'_> {
    Desk {
        paths: &home.paths,
        state: &home.state,
        also: None,
        turned: &|_| None,
        maker: None,
    }
}

fn refused(home: &Home, id: DocId) -> Option<Unshared> {
    gathered(&desk(home), &asked(id)).err()
}

#[test]
fn the_diary_never_goes_whether_or_not_agents_may_read_it() {
    let (_tmp, mut home) = home();
    let book = home.wrote(DIARY, None);
    assert!(matches!(refused(&home, book), Some(Unshared::Diary)));
    home.commit(Op::DiaryAgents { open: true });
    assert!(home.state.diary_open);
    assert!(matches!(refused(&home, book), Some(Unshared::Diary)));
}

#[test]
fn a_month_of_the_diary_is_refused_as_a_page() {
    let (_tmp, mut home) = home();
    let book = home.wrote(DIARY, None);
    let month = home.wrote("# Diciembre\n", Some(book));
    assert!(matches!(
        refused(&home, month),
        Some(Unshared::NotADocument)
    ));
}

#[test]
fn the_ideas_sheet_never_goes() {
    let (_tmp, mut home) = home();
    let sheet = home.wrote(IDEAS, None);
    assert!(matches!(refused(&home, sheet), Some(Unshared::Brainstorm)));
}

#[test]
fn a_body_with_both_marks_is_refused_as_ideas_first() {
    let (_tmp, mut home) = home();
    let both = home.wrote(BOTH, None);
    let kept = &home.state.docs[&both];
    assert!(
        kept.diary && kept.brainstorm,
        "both marks are kept from the body"
    );
    assert!(matches!(refused(&home, both), Some(Unshared::Brainstorm)));
}

#[test]
fn a_plain_document_goes() {
    let (_tmp, mut home) = home();
    let plain = home.wrote("# Paseos\n", None);
    assert!(refused(&home, plain).is_none());
}

#[test]
fn the_diary_and_ideas_are_never_offered_to_go_along_with_a_document_that_names_them() {
    let (_tmp, mut home) = home();
    home.wrote(DIARY, None);
    home.wrote(IDEAS, None);
    let other = home.wrote("# Viajes\n", None);
    let doc = home.wrote(
        "# Paseos\n\n[[Diario 2026]], [[Ideas]] y [[Viajes]]\n",
        None,
    );
    let offered = citable(&desk(&home), doc).unwrap();
    assert_eq!(offered, vec![other], "only the plain document is offered");
}

#[test]
fn a_diary_or_ideas_ticked_to_go_along_is_left_behind_as_its_words() {
    let (_tmp, mut home) = home();
    let book = home.wrote(DIARY, None);
    let sheet = home.wrote(IDEAS, None);
    let doc = home.wrote("# Paseos\n", None);
    let ticked = Asked {
        cited: vec![book, sheet],
        ..asked(doc)
    };
    let gathered = gathered(&desk(&home), &ticked).unwrap();
    let left: Vec<&str> = gathered
        .told()
        .iter()
        .filter_map(|one| match one {
            Told::CitedLeftBehind { document } => Some(document.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(left, vec!["Diario 2026", "Ideas"]);
}
