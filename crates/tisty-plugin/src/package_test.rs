use super::*;

const MANIFEST_BYTES: &[u8] = b"{\"id\":\"abc\"}";

fn contents(extra: &[(&str, &[u8])]) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    all.insert(MANIFEST.to_owned(), MANIFEST_BYTES.to_vec());
    for (path, bytes) in extra {
        all.insert((*path).to_owned(), bytes.to_vec());
    }
    all
}

fn parts(extra: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    files.insert(MANIFEST.to_owned(), sha256(MANIFEST_BYTES));
    for (path, print) in extra {
        files.insert((*path).to_owned(), (*print).to_owned());
    }
    files
}

fn from_parts(files: BTreeMap<String, String>) -> Result<Package, Refusal> {
    Package::from_parts(files, MANIFEST_BYTES.to_vec(), None, None)
}

#[test]
fn a_package_without_a_manifest_is_refused() {
    let mut all = BTreeMap::new();
    all.insert("a.js".to_owned(), b"x".to_vec());

    assert_eq!(Package::from_contents(all), Err(Refusal::NoManifest));
}

#[test]
fn a_manifest_that_does_not_match_its_own_entry_is_refused() {
    let files = parts(&[]);

    assert_eq!(
        Package::from_parts(files, b"another".to_vec(), None, None),
        Err(Refusal::NoManifest)
    );
}

#[test]
fn a_manifest_missing_from_the_file_map_is_refused() {
    assert_eq!(
        Package::from_parts(BTreeMap::new(), MANIFEST_BYTES.to_vec(), None, None),
        Err(Refusal::NoManifest)
    );
}

#[test]
fn a_path_that_cannot_be_a_file_under_the_folder_is_refused() {
    let print = sha256(b"x");
    for path in [
        "../x",
        "/x",
        "a//b",
        "a\\b",
        "C:x",
        "a/./b",
        "a/../b",
        "con.txt",
        "LPT1",
        "x.",
        "x ",
        "",
        "a*b",
        "a\nb",
        "CONOUT$",
        "conin$.txt",
        "\u{e9}.js",
        "COM\u{b9}",
    ] {
        assert_eq!(
            from_parts(parts(&[(path, &print)])),
            Err(Refusal::BadPath(path.to_owned())),
            "{path:?}"
        );
    }
}

#[test]
fn ordinary_nested_paths_are_accepted() {
    let print = sha256(b"x");

    assert!(from_parts(parts(&[("src/app.js", &print), ("a/b.c.d", &print)])).is_ok());
}

#[test]
fn the_seal_files_cannot_be_listed_among_the_files() {
    let print = sha256(b"x");
    for path in [REVIEW, LISTING, "Review.json", "LISTING.JSON"] {
        assert_eq!(
            from_parts(parts(&[(path, &print)])),
            Err(Refusal::BadPath(path.to_owned()))
        );
    }
}

#[test]
fn two_paths_that_differ_only_in_case_are_the_same_file() {
    let print = sha256(b"x");

    assert!(matches!(
        from_parts(parts(&[("A.js", &print), ("a.js", &print)])),
        Err(Refusal::SamePath(_))
    ));
}

#[test]
fn a_hash_that_is_not_lowercase_hex_sha256_is_refused() {
    let upper = sha256(b"x").to_uppercase();

    assert_eq!(
        from_parts(parts(&[("a.js", &upper)])),
        Err(Refusal::BadHash("a.js".to_owned()))
    );
    assert_eq!(
        from_parts(parts(&[("a.js", "abcd")])),
        Err(Refusal::BadHash("a.js".to_owned()))
    );
}

#[test]
fn the_seals_are_taken_out_of_the_files_and_kept_apart() {
    let package =
        Package::from_contents(contents(&[(REVIEW, b"r"), (LISTING, b"l"), ("a.js", b"x")]))
            .unwrap();

    assert_eq!(package.review(), Some(&b"r"[..]));
    assert_eq!(package.listing(), Some(&b"l"[..]));
    assert!(!package.files().contains_key(REVIEW));
    assert!(!package.files().contains_key(LISTING));
    assert_eq!(package.manifest(), MANIFEST_BYTES);
}

#[test]
fn the_seals_do_not_change_the_print() {
    let bare = Package::from_contents(contents(&[("a.js", b"x")])).unwrap();
    let sealed =
        Package::from_contents(contents(&[("a.js", b"x"), (REVIEW, b"r"), (LISTING, b"l")]))
            .unwrap();

    assert_eq!(bare.print(), sealed.print());
    assert_eq!(bare.files(), sealed.files());
}

#[test]
fn changing_any_file_changes_the_print() {
    let one = Package::from_contents(contents(&[("a.js", b"x"), ("b.js", b"y")])).unwrap();
    let other = Package::from_contents(contents(&[("a.js", b"x"), ("b.js", b"z")])).unwrap();
    let extra = Package::from_contents(contents(&[("a.js", b"x")])).unwrap();

    assert_ne!(one.print(), other.print());
    assert_ne!(one.print(), extra.print());
}

#[test]
fn the_same_contents_always_give_the_same_print() {
    let one = Package::from_contents(contents(&[("a.js", b"x")])).unwrap();
    let two = Package::from_contents(contents(&[("a.js", b"x")])).unwrap();

    assert_eq!(one.print(), two.print());
    assert_eq!(one.print().len(), 64);
}

#[test]
fn a_sha256_is_lowercase_hex() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}
