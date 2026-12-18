use std::collections::BTreeMap;
use std::io::{Cursor, Write};

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::*;
use crate::package::LISTING;
use crate::trust::{Provenance, Roots, listed};

const MANIFEST: &[u8] =
    br#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0","permissions":[]}"#;

fn options(method: CompressionMethod) -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(method)
}

fn zipped(entries: &[(&str, &[u8])], method: CompressionMethod) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in entries {
        if name.ends_with('/') {
            writer.add_directory(*name, options(method)).unwrap();
        } else {
            writer.start_file(*name, options(method)).unwrap();
            writer.write_all(body).unwrap();
        }
    }
    writer.finish().unwrap().into_inner()
}

fn plain(entries: &[(&str, &[u8])]) -> Vec<u8> {
    zipped(entries, CompressionMethod::Stored)
}

fn with_manifest(name: &str) -> Vec<u8> {
    plain(&[("manifest.json", MANIFEST), (name, b"x")])
}

fn refused(bytes: &[u8], limits: Limits) -> Refusal {
    unzip(bytes, limits).unwrap_err()
}

fn roomy(files: usize, file_bytes: u64, total_bytes: u64) -> Limits {
    Limits {
        files,
        file_bytes,
        total_bytes,
        ratio: 100,
    }
}

fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let mut out = bytes.to_vec();
    for at in 0..=out.len() - from.len() {
        if &out[at..at + from.len()] == from {
            out[at..at + from.len()].copy_from_slice(to);
        }
    }
    out
}

fn contents() -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), MANIFEST.to_vec());
    all.insert("app.js".to_owned(), b"console.log(1)".to_vec());
    all
}

fn roots() -> (String, String) {
    let root = |n: u8| Root::from_bytes(&[n; 32]);
    (root(1).person().shown(), root(5).person().shown())
}

#[test]
fn a_valid_zip_unzips_into_the_package_of_the_same_files() {
    let bytes = plain(&[
        ("manifest.json", MANIFEST),
        ("assets/", b""),
        ("app.js", b"console.log(1)"),
    ]);

    let package = unzip(&bytes, LIMITS).unwrap();

    assert_eq!(package, Package::from_contents(contents()).unwrap());
}

#[test]
fn a_deflated_zip_unzips_the_same_as_a_stored_one() {
    let entries: [(&str, &[u8]); 2] = [
        ("manifest.json", MANIFEST),
        ("app.js", b"console.log(1)console.log(1)console.log(1)"),
    ];

    let stored = unzip(&plain(&entries), LIMITS).unwrap();
    let deflated = unzip(&zipped(&entries, CompressionMethod::Deflated), LIMITS).unwrap();

    assert_eq!(stored, deflated);
}

#[test]
fn an_unzipped_plugin_without_a_seal_is_admitted_loose() {
    let package = unzip(
        &plain(&[("manifest.json", MANIFEST), ("app.js", b"x")]),
        LIMITS,
    )
    .unwrap();
    let (maker, directory) = roots();

    let admission = crate::admit(
        &package,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
    .unwrap();

    assert_eq!(admission.provenance(), Provenance::Loose);
}

#[test]
fn an_unzipped_plugin_with_a_signed_listing_is_admitted_listed() {
    let bare = Package::from_contents(BTreeMap::from([
        ("manifest.json".to_owned(), MANIFEST.to_vec()),
        ("app.js".to_owned(), b"x".to_vec()),
    ]))
    .unwrap();
    let manifest = crate::manifest::read(bare.manifest()).unwrap();
    let share = ShareKey::from_bytes(&[2; 32]);
    let at = Timestamp::from_second(1_000).unwrap();
    let certificate = Root::from_bytes(&[5; 32]).certify(&share.public(), at);
    let listing =
        serde_json::to_vec(&listed(&share, &certificate, &manifest, &bare).unwrap()).unwrap();
    let bytes = plain(&[
        ("manifest.json", MANIFEST),
        ("app.js", b"x"),
        (LISTING, &listing),
    ]);
    let (maker, directory) = roots();

    let package = unzip(&bytes, LIMITS).unwrap();
    let admission = crate::admit(
        &package,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
    .unwrap();

    assert_eq!(admission.provenance(), Provenance::Listed);
}

#[test]
fn names_that_climb_out_or_cannot_be_files_are_refused() {
    let names = [
        "../evil.js",
        "a/../../evil.js",
        "/etc/x",
        "C:/x",
        "C:x",
        "a\\b.js",
        "con.txt",
        "NUL",
        "aux.js",
        "dir/LPT1.txt",
        "a\0b.js",
        "a\u{7}b.js",
        "x.",
        "\u{e9}.js",
    ];
    for name in names {
        let bytes = with_manifest(name);

        assert_eq!(
            refused(&bytes, LIMITS),
            Refusal::BadPath(name.to_owned()),
            "{name:?}"
        );
    }
}

#[test]
fn two_entries_with_the_exact_same_name_are_refused() {
    let bytes = plain(&[("manifest.json", MANIFEST), ("a.js", b"1"), ("b.js", b"2")]);
    let bytes = replaced(&bytes, b"b.js", b"a.js");

    assert!(matches!(
        refused(&bytes, LIMITS),
        Refusal::ArchiveUnreadable(_)
    ));
}

#[test]
fn a_comment_after_the_directory_is_still_read() {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    writer.set_comment("PK\u{5}\u{6} not the end").unwrap();
    for (name, body) in [("manifest.json", MANIFEST), ("a.js", b"1".as_slice())] {
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut writer, body).unwrap();
    }
    let bytes = writer.finish().unwrap().into_inner();

    assert_eq!(unzip(&bytes, LIMITS).unwrap().files().len(), 2);
}

#[test]
fn names_that_differ_only_in_case_are_refused() {
    let bytes = plain(&[
        ("manifest.json", MANIFEST),
        ("App.js", b"1"),
        ("app.js", b"2"),
    ]);

    assert_eq!(
        refused(&bytes, LIMITS),
        Refusal::SamePath("app.js".to_owned())
    );
}

#[test]
fn a_symlink_entry_is_refused_by_name() {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file("manifest.json", options(CompressionMethod::Stored))
        .unwrap();
    writer.write_all(MANIFEST).unwrap();
    writer
        .add_symlink("link", "/etc/passwd", options(CompressionMethod::Stored))
        .unwrap();
    let bytes = writer.finish().unwrap().into_inner();

    assert_eq!(
        refused(&bytes, LIMITS),
        Refusal::ArchiveLink("link".to_owned())
    );
}

#[test]
fn a_zip_without_a_manifest_is_refused() {
    let bytes = plain(&[("app.js", b"x"), ("assets/", b"")]);

    assert_eq!(refused(&bytes, LIMITS), Refusal::NoManifest);
}

#[test]
fn bytes_that_are_not_a_zip_are_unreadable() {
    for bytes in [&b"this is not a zip at all"[..], &b""[..]] {
        assert!(matches!(
            refused(bytes, LIMITS),
            Refusal::ArchiveUnreadable(_)
        ));
    }
}

#[test]
fn a_truncated_zip_is_unreadable() {
    let bytes = plain(&[("manifest.json", MANIFEST), ("app.js", b"x")]);

    let cut = &bytes[..bytes.len() / 2];

    assert!(matches!(
        refused(cut, LIMITS),
        Refusal::ArchiveUnreadable(_)
    ));
}

#[test]
fn more_entries_than_the_limit_are_refused_and_directories_count() {
    let bytes = plain(&[
        ("manifest.json", MANIFEST),
        ("app.js", b"x"),
        ("assets/", b""),
    ]);

    assert_eq!(
        refused(&bytes, roomy(2, 1000, 1000)),
        Refusal::ArchiveTooBig("files")
    );
    assert!(unzip(&bytes, roomy(3, 1000, 1000)).is_ok());
}

#[test]
fn one_file_over_the_file_limit_is_refused() {
    let big = vec![b'a'; 501];
    let bytes = plain(&[("manifest.json", MANIFEST), ("big.js", &big)]);

    assert_eq!(
        refused(&bytes, roomy(10, 500, 5000)),
        Refusal::ArchiveTooBig("file")
    );
}

#[test]
fn files_that_fit_alone_but_pass_the_total_are_refused() {
    let (one, two) = (vec![b'a'; 700], vec![b'b'; 700]);
    let bytes = plain(&[("manifest.json", MANIFEST), ("a.js", &one), ("b.js", &two)]);

    assert_eq!(
        refused(&bytes, roomy(10, 1000, 1400)),
        Refusal::ArchiveTooBig("total")
    );
    assert!(unzip(&bytes, roomy(10, 1000, 1600)).is_ok());
}

#[test]
fn a_deflated_bomb_is_refused_for_its_ratio() {
    let zeros = vec![0u8; 4 << 20];
    let bytes = zipped(
        &[("manifest.json", MANIFEST), ("bomb.bin", &zeros)],
        CompressionMethod::Deflated,
    );

    assert_eq!(
        refused(&bytes, roomy(10, 8 << 20, 16 << 20)),
        Refusal::ArchiveTooBig("ratio")
    );
}

#[test]
fn a_small_file_that_compresses_well_is_not_refused_for_ratio() {
    let zeros = vec![0u8; 512 << 10];
    let bytes = zipped(
        &[("manifest.json", MANIFEST), ("pad.bin", &zeros)],
        CompressionMethod::Deflated,
    );

    let package = unzip(&bytes, roomy(10, 8 << 20, 16 << 20)).unwrap();

    assert!(package.files().contains_key("pad.bin"));
}

#[test]
fn a_header_that_understates_the_size_is_unreadable_not_trusted() {
    let body: Vec<u8> = (0..4000u32).map(|n| (n % 7) as u8).collect();
    let bytes = zipped(&[("app.js", &body)], CompressionMethod::Deflated);
    let mut lying = bytes.clone();
    for signature in [[0x50, 0x4b, 0x03, 0x04], [0x50, 0x4b, 0x01, 0x02]] {
        let at = lying.windows(4).position(|w| w == signature).unwrap();
        let size = if signature[2] == 3 { 22 } else { 24 };
        lying[at + size..at + size + 4].copy_from_slice(&10u32.to_le_bytes());
    }

    let outcome = refused(&lying, roomy(10, 100, 1000));

    assert!(matches!(outcome, Refusal::ArchiveUnreadable(_)));
}

#[test]
fn the_default_limits_accept_an_ordinary_plugin() {
    let page = vec![b'<'; 50_000];
    let bytes = zipped(
        &[
            ("manifest.json", MANIFEST),
            ("index.html", &page),
            ("src/", b""),
            ("src/app.js", b"console.log(1)"),
            ("src/style.css", b"body{}"),
        ],
        CompressionMethod::Deflated,
    );

    let package = unzip(&bytes, LIMITS).unwrap();

    assert_eq!(package.files().len(), 4);
}

#[test]
fn an_entry_whose_local_header_names_another_file_is_refused() {
    let bytes = plain(&[("manifest.json", MANIFEST), ("main.js", b"1")]);
    let at = bytes
        .windows(7)
        .position(|window| window == b"main.js")
        .unwrap();
    let mut bytes = bytes;
    bytes[at..at + 7].copy_from_slice(b"read.me");

    assert!(matches!(
        refused(&bytes, LIMITS),
        Refusal::ArchiveUnreadable(why) if why.contains("local header")
    ));
}

#[test]
fn data_before_the_archive_does_not_hide_the_local_names() {
    let mut bytes = b"not part of the zip".to_vec();
    bytes.extend(plain(&[("manifest.json", MANIFEST), ("main.js", b"1")]));

    assert_eq!(unzip(&bytes, LIMITS).unwrap().files().len(), 2);
}
