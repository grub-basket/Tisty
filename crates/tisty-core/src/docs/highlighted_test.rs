use super::*;

fn said(body: &str) -> Vec<(usize, String)> {
    highlighted(body)
        .into_iter()
        .map(|one| (one.line, one.said))
        .collect()
}

#[test]
fn bold_and_pens_come_as_written_with_their_line() {
    let body =
        "# Plan\n\nThe walk is **cached per file** and ==read once=={green}.\n\nPlain words.\n";
    assert_eq!(
        said(body),
        [
            (3, "**cached per file**".to_string()),
            (3, "==read once=={green}".to_string()),
        ]
    );
}

#[test]
fn a_pen_inside_bold_comes_once_with_the_bold() {
    let body = "**all of ==this== matters**\n";
    assert_eq!(said(body), [(1, "**all of ==this== matters**".to_string())]);
}

#[test]
fn marks_in_lists_and_callouts_count_and_code_does_not() {
    let body = "- one **item**\n\n> [!NOTE]\n> a ==quoted== line\n\n```\n**not bold**\n```\n\n`**nor this**`\n";
    assert_eq!(
        said(body),
        [(1, "**item**".to_string()), (4, "==quoted==".to_string())]
    );
}

#[test]
fn italics_strikes_and_underlines_are_no_marks() {
    assert!(said("*soft* ~~gone~~ ++under++ plain\n").is_empty());
}

const PAGE: &str = "---\ntask: 1\n---\n\n## Description\n\nA ==pen== line.\n\n## Estado\n\n**2026-12-12 01:09** · Claude Code\n\nState words.\n\n## Notas del asistente\n\n**2026-12-12 00:40** · Claude\n\nOJO: the lock is shared\n\nThis one is **bold passage** here.\n\n> [!IMPORTANT]\n> Never run it twice\n\n**2026-12-12 02:00** · Codex\n\nOJO: the lock is shared\n\nDECISIÓN: use the queue\n";

#[test]
fn a_task_page_marks_come_with_their_entry_and_never_a_signature() {
    let page = page_marks(PAGE);
    let said: Vec<&str> = page.marks.iter().map(|one| one.said.as_str()).collect();
    assert_eq!(
        said,
        ["==pen==", "**bold passage**", "Never run it twice"],
        "{page:?}"
    );
    assert!(page.marks.iter().all(|one| !one.said.contains('·')));
    // The pen sits above the notes: no entry. The others sit under the first signature.
    assert_eq!(page.marks[0].entry, None);
    let first = Entry {
        at: "2026-12-12 00:40".into(),
        by: "Claude".into(),
    };
    assert_eq!(page.marks[1].entry, Some(first.clone()));
    assert_eq!(page.marks[2].entry, Some(first));
}

#[test]
fn labelled_lines_of_the_notes_come_once_with_how_many_times_they_stand() {
    let page = page_marks(PAGE);
    let said: Vec<(&str, usize)> = page
        .labels
        .iter()
        .map(|one| (one.said.as_str(), one.times))
        .collect();
    assert_eq!(
        said,
        [
            ("OJO: the lock is shared", 2),
            ("DECISIÓN: use the queue", 1)
        ],
        "{page:?}"
    );
    assert_eq!(page.labels[0].entry.as_ref().unwrap().by, "Claude");
    assert_eq!(page.labels[1].entry.as_ref().unwrap().by, "Codex");
}

#[test]
fn entries_count_the_signatures_of_the_notes_by_hand() {
    let page = page_marks(PAGE);
    assert_eq!(page.entries.get("Claude"), Some(&1));
    assert_eq!(page.entries.get("Codex"), Some(&1));
    assert_eq!(page.entries.len(), 2, "{:?}", page.entries);
}

#[test]
fn a_label_outside_the_notes_is_no_label() {
    let page = page_marks("## Description\n\nOJO: not in the notes\n");
    assert!(page.labels.is_empty() && page.marks.is_empty());
}
