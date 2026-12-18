use super::*;

fn ask(method: Method, path: &str) -> Request<Vec<u8>> {
    Request::builder()
        .method(method)
        .uri(format!("{ORIGIN}{path}"))
        .body(Vec::new())
        .unwrap()
}

fn get(live: &Live, path: &str) -> Response<Vec<u8>> {
    serve(live, &ask(Method::GET, path))
}

fn package() -> (tempfile::TempDir, Live) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<p>hi</p>").unwrap();
    std::fs::write(dir.path().join("app.js"), "1").unwrap();
    std::fs::write(dir.path().join(".hidden"), "x").unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("sub").join("a.css"), "b{}").unwrap();
    let live = Live::default();
    assert!(live.open("demo", dir.path().to_path_buf()));
    (dir, live)
}

#[test]
fn an_id_with_two_dashes_in_a_row_is_refused() {
    assert!(!id_well_formed("a--b"));
}

#[test]
fn malformed_ids_are_refused_by_the_check_and_by_open() {
    let long = "a".repeat(41);
    let live = Live::default();
    for id in [
        "ab",
        "A-b",
        "a-",
        "a--b",
        "1ab",
        long.as_str(),
        "",
        "a_b",
        "abé",
    ] {
        assert!(!id_well_formed(id), "{id}");
        assert!(!live.open(id, PathBuf::from(".")), "{id}");
    }
    assert!(id_well_formed("abc"));
    assert!(id_well_formed("a-b1"));
    assert!(id_well_formed(&"a".repeat(40)));
}

#[test]
fn a_plugin_nobody_opened_is_not_found() {
    let live = Live::default();
    assert_eq!(
        get(&live, "/demo/index.html").status(),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn a_plugin_that_was_closed_is_not_found_again() {
    let (_dir, live) = package();
    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::OK);
    live.close("demo");
    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_served_file_carries_its_type_and_the_isolation_headers() {
    let (_dir, live) = package();
    let reply = get(&live, "/demo/app.js");
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(reply.body(), b"1");
    let header = |name: &str| {
        reply
            .headers()
            .get(name)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(header("Content-Type"), "text/javascript; charset=utf-8");
    assert_eq!(header("Content-Security-Policy"), policy("demo"));
    assert_eq!(header("Access-Control-Allow-Origin"), "*");
    assert_eq!(header("X-Content-Type-Options"), "nosniff");
    assert_eq!(header("Referrer-Policy"), "no-referrer");
}

#[test]
fn an_empty_file_path_serves_the_index_page() {
    let (_dir, live) = package();
    let reply = get(&live, "/demo/");
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(reply.body(), b"<p>hi</p>");
    assert_eq!(
        reply.headers().get("Content-Type").unwrap(),
        "text/html; charset=utf-8"
    );
}

#[test]
fn a_plugin_named_without_its_closing_slash_is_not_found() {
    let (_dir, live) = package();
    assert_eq!(get(&live, "/demo").status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_file_in_a_subfolder_is_served() {
    let (_dir, live) = package();
    let reply = get(&live, "/demo/sub/a.css");
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(
        reply.headers().get("Content-Type").unwrap(),
        "text/css; charset=utf-8"
    );
}

#[test]
fn anything_but_a_get_is_not_allowed() {
    let (_dir, live) = package();
    for method in [
        Method::POST,
        Method::PUT,
        Method::DELETE,
        Method::HEAD,
        Method::OPTIONS,
    ] {
        let reply = serve(&live, &ask(method.clone(), "/demo/app.js"));
        assert_eq!(reply.status(), StatusCode::METHOD_NOT_ALLOWED, "{method}");
        assert!(reply.body().is_empty());
    }
}

#[test]
fn paths_that_could_leave_the_package_or_hide_in_it_are_not_found() {
    let (_dir, live) = package();
    for path in [
        "/demo/../app.js",
        "/demo/sub/../app.js",
        "/demo/.hidden",
        "/demo/sub/.x",
        "/demo/%2e%2e/app.js",
        "/demo/%2E%2E/app.js",
        "/demo/a%2fb",
        "/demo//app.js",
        "/demo/sub//a.css",
        "/demo/caf%C3%A9.js",
        "/demo/a%5Cb",
    ] {
        assert_eq!(get(&live, path).status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[test]
fn a_path_with_a_backslash_or_a_non_ascii_letter_has_no_inner_part() {
    for path in ["/demo/a\\b", "/demo/..\\x", "/demo/é.js", "/demo/a b"] {
        assert!(inner(path).is_none(), "{path}");
    }
    assert!(inner("demo/app.js").is_none());
    assert!(inner("/ab/app.js").is_none());
}

#[test]
fn a_path_over_the_longest_allowed_is_not_found() {
    let (_dir, live) = package();
    let name = "a".repeat(LONGEST_PATH);
    assert!(inner(&format!("/demo/{name}")).is_none());
    assert_eq!(
        get(&live, &format!("/demo/{name}")).status(),
        StatusCode::NOT_FOUND
    );
    let fits = format!("/demo/{}", "a".repeat(LONGEST_PATH - "/demo/".len()));
    assert_eq!(fits.len(), LONGEST_PATH);
    assert!(inner(&fits).is_some());
}

#[test]
fn a_folder_or_a_missing_file_is_not_found() {
    let (_dir, live) = package();
    assert_eq!(get(&live, "/demo/sub").status(), StatusCode::NOT_FOUND);
    assert_eq!(get(&live, "/demo/nope.js").status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_plugin_cannot_read_the_package_of_another_plugin() {
    let (_dir, live) = package();
    let other = tempfile::tempdir().unwrap();
    std::fs::write(other.path().join("secret.txt"), "s").unwrap();
    assert!(live.open("other", other.path().to_path_buf()));
    assert_eq!(
        get(&live, "/demo/secret.txt").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(get(&live, "/other/secret.txt").status(), StatusCode::OK);
}

#[test]
fn the_policy_of_a_plugin_names_only_its_own_path_and_no_loose_source() {
    let mine = policy("demo");
    let own = format!("{ORIGIN}/demo/");
    assert!(mine.contains(&own));
    assert!(!mine.contains("/other/"));
    assert!(!policy("other").contains("/demo/"));
    assert!(!mine.contains("'self'"));
    assert!(!mine.contains("'unsafe-eval'"));
    assert!(mine.starts_with("default-src 'none'"));
    assert!(
        mine.ends_with("; webrtc 'block'; sandbox allow-scripts"),
        "a plugin page shown outside its frame would keep an origin of its own"
    );
    for part in mine.split(';') {
        assert!(
            !part.split_whitespace().any(|source| source == "*"),
            "{part}"
        );
    }
}

#[test]
fn a_link_inside_the_package_that_points_outside_is_not_followed() {
    let (dir, live) = package();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.txt"), "s").unwrap();
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(dir.path().join("link"))
        .arg(outside.path())
        .output()
        .map(|done| done.status.success())
        .unwrap_or(false);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(outside.path(), dir.path().join("link")).is_ok();
    assert!(made, "the test could not make a link inside the package");
    assert_eq!(
        get(&live, "/demo/link/secret.txt").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::OK);
}

#[test]
fn a_plugin_never_reads_a_file_outside_its_folder() {
    let (dir, _live) = package();
    let segments = vec!["..".to_string(), "x".to_string()];
    assert!(read_without_leaving(dir.path(), &segments).is_none());
    let parent = dir.path().parent().unwrap().to_path_buf();
    let escape = vec![
        "..".to_string(),
        parent.file_name().unwrap().to_string_lossy().into_owned(),
    ];
    assert!(read_without_leaving(dir.path(), &escape).is_none());
}

#[test]
fn keeping_the_open_plugins_serves_those_alone() {
    let (dir, live) = package();
    live.keep([
        ("other".to_owned(), dir.path().to_path_buf()),
        ("Not-An-Id".to_owned(), dir.path().to_path_buf()),
    ]);

    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::NOT_FOUND);
    assert_eq!(get(&live, "/other/app.js").status(), StatusCode::OK);
    assert_eq!(
        get(&live, "/Not-An-Id/app.js").status(),
        StatusCode::NOT_FOUND
    );
}
