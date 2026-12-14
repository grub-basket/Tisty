use super::*;

fn file_with(bytes: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let at = dir.path().join("note.txt");
    std::fs::write(&at, bytes).unwrap();
    (dir, at)
}

#[test]
fn a_part_skips_takes_and_says_when_more_follows() {
    let (_dir, at) = file_with(b"abcdefghij");

    let got = part(&at, 2, 3).unwrap();

    assert_eq!(got.text, "cde");
    assert_eq!(got.skipped, 2);
    assert!(got.more);
    assert_eq!(got.broken_at, None);
}

#[test]
fn a_part_that_reaches_the_end_has_no_more() {
    let (_dir, at) = file_with(b"abcdefghij");

    let got = part(&at, 7, 3).unwrap();

    assert_eq!(got.text, "hij");
    assert!(!got.more);
}

#[test]
fn a_part_counts_characters_and_not_bytes() {
    let (_dir, at) = file_with("añoé∑😀z".as_bytes());

    let got = part(&at, 2, 3).unwrap();

    assert_eq!(got.text, "oé∑");
    assert!(got.more);
}

#[test]
fn a_character_straddling_the_chunk_boundary_is_read_whole() {
    let mut bytes = vec![b'a'; CHUNK - 1];
    bytes.extend_from_slice("é".as_bytes());
    bytes.extend_from_slice("😀end".as_bytes());
    let (_dir, at) = file_with(&bytes);

    let got = part(&at, CHUNK - 2, 6).unwrap();

    assert_eq!(got.text, "aé😀end");
    assert_eq!(got.broken_at, None);
    assert!(!got.more);
}

#[test]
fn a_four_byte_character_split_across_the_boundary_is_read_whole() {
    let mut bytes = vec![b'a'; CHUNK - 2];
    bytes.extend_from_slice("😀b".as_bytes());
    let (_dir, at) = file_with(&bytes);

    let got = part(&at, CHUNK - 2, 10).unwrap();

    assert_eq!(got.text, "😀b");
    assert_eq!(got.broken_at, None);
}

#[test]
fn a_leading_byte_order_mark_is_dropped_and_not_counted() {
    let (_dir, at) = file_with("\u{feff}hello".as_bytes());

    let got = part(&at, 0, 100).unwrap();

    assert_eq!(got.text, "hello");

    let later = part(&at, 1, 100).unwrap();
    assert_eq!(later.text, "ello");
}

#[test]
fn an_invalid_byte_at_the_start_breaks_at_zero_with_no_text() {
    let (_dir, at) = file_with(&[0xff, 0xfe, b'a', b'b']);

    let got = part(&at, 0, 100).unwrap();

    assert_eq!(got.text, "");
    assert_eq!(got.broken_at, Some(0));
    assert!(!got.more);
}

#[test]
fn an_invalid_byte_mid_file_keeps_the_text_before_it() {
    let (_dir, at) = file_with(b"abc\xffdef");

    let got = part(&at, 0, 100).unwrap();

    assert_eq!(got.text, "abc");
    assert_eq!(got.broken_at, Some(3));
}

#[test]
fn a_sequence_cut_short_at_the_end_of_the_file_is_broken() {
    let mut bytes = b"ab".to_vec();
    bytes.extend_from_slice(&"é".as_bytes()[..1]);
    let (_dir, at) = file_with(&bytes);

    let got = part(&at, 0, 100).unwrap();

    assert_eq!(got.text, "ab");
    assert_eq!(got.broken_at, Some(2));
}

#[test]
fn skipping_past_the_end_skips_all_and_has_no_more() {
    let (_dir, at) = file_with(b"abcde");

    let got = part(&at, 50, 10).unwrap();

    assert_eq!(got.text, "");
    assert_eq!(got.skipped, 5);
    assert!(!got.more);
    assert_eq!(got.broken_at, None);
}

#[test]
fn an_empty_file_is_an_empty_part() {
    let (_dir, at) = file_with(b"");

    assert_eq!(part(&at, 0, 10).unwrap(), Part::default());
}

#[test]
fn a_missing_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();

    assert!(part(&dir.path().join("nope.txt"), 0, 10).is_err());
}

#[test]
fn kind_is_lower_cased_and_a_name_without_one_is_file() {
    assert_eq!(kind_of("Report.MD"), "md");
    assert_eq!(kind_of("a.tar.GZ"), "gz");
    assert_eq!(kind_of("README"), "file");
    assert_eq!(kind_of("trailing."), "file");
}

#[test]
fn only_text_kinds_are_read_as_text() {
    assert!(read_as_text("NOTES.TXT"));
    assert!(read_as_text("data.Csv"));
    assert!(read_as_text("page.HTM"));
    assert!(!read_as_text("scan.pdf"));
    assert!(!read_as_text("README"));
    assert!(!read_as_text("txt"));
}
