use super::*;

fn address(at: &str) -> reqwest::Url {
    reqwest::Url::parse(at).unwrap()
}

#[test]
fn a_redirect_into_this_machine_or_its_network_is_never_followed() {
    for inside in [
        "http://127.0.0.1:8080/",
        "http://10.0.0.1/",
        "http://10.255.3.4/",
        "http://192.168.1.1/",
        "http://192.168.200.7/",
        "http://169.254.169.254/latest",
        "http://[::1]/",
        "http://localhost/",
        "http://localhost:3000/",
    ] {
        assert!(!follows(0, &address(inside)), "{inside}");
    }
}

#[test]
fn a_redirect_to_a_public_address_is_followed_until_the_cap() {
    for outside in ["https://1.1.1.1/", "https://[2606:4700::1111]/"] {
        assert!(follows(0, &address(outside)), "{outside}");
        assert!(follows(REDIRECTS - 1, &address(outside)), "{outside}");
    }
}

#[test]
fn a_redirect_past_the_cap_is_not_followed_even_to_a_public_address() {
    for outside in ["https://1.1.1.1/", "https://[2606:4700::1111]/"] {
        assert!(!follows(REDIRECTS, &address(outside)), "{outside}");
        assert!(!follows(REDIRECTS + 1, &address(outside)), "{outside}");
        assert!(!follows(usize::MAX, &address(outside)), "{outside}");
    }
}

#[test]
fn an_address_that_only_wears_another_one_is_still_inside() {
    for inside in [
        "http://198.18.0.1/",
        "http://198.19.255.254/",
        "http://192.0.0.1/",
        "http://240.0.0.1/",
        "http://255.255.255.255/",
        "http://[fec0::1]/",
        "http://[64:ff9b::a00:1]/",
        "http://[2002:c0a8:101::1]/",
        "http://[::a00:1]/",
        "http://[::7f00:1]/",
        "http://[64:ff9b:1::1]/",
    ] {
        assert!(!reaches_outside(&address(inside)), "{inside}");
    }
}

#[test]
fn a_public_address_wearing_another_one_is_still_outside() {
    for outside in ["http://[64:ff9b::101:101]/", "http://[2002:101:101::1]/"] {
        assert!(reaches_outside(&address(outside)), "{outside}");
    }
}

fn ips(all: &[&str]) -> Vec<IpAddr> {
    all.iter().map(|one| one.parse().unwrap()).collect()
}

#[test]
fn a_name_answering_only_public_addresses_is_pinned_to_exactly_those() {
    for public in ["1.1.1.1", "2606:4700::1111"] {
        let asked = ips(&[public]);
        let pinned = pinned(asked.clone()).unwrap();
        assert_eq!(pinned.iter().map(|one| one.ip()).collect::<Vec<_>>(), asked);
    }
}

#[test]
fn a_name_answering_any_local_address_is_refused() {
    for local in [
        "127.0.0.1",
        "10.0.0.1",
        "192.168.1.1",
        "169.254.169.254",
        "::1",
        "::ffff:127.0.0.1",
        "::ffff:10.0.0.1",
        "64:ff9b::a00:1",
        "fe80::1",
        "fc00::1",
    ] {
        assert!(pinned(ips(&[local])).is_err(), "{local}");
    }
}

#[test]
fn a_name_answering_a_public_and_a_local_address_is_refused() {
    assert!(pinned(ips(&["1.1.1.1", "10.0.0.1"])).is_err());
    assert!(pinned(ips(&["127.0.0.1", "1.1.1.1"])).is_err());
}

#[test]
fn a_name_answering_nothing_is_refused() {
    assert!(pinned(Vec::new()).is_err());
}

fn resolving(answer: &'static [&'static str]) -> Result<Vec<IpAddr>, String> {
    let resolver = Pinned {
        lookup: Arc::new(move |_| Ok(ips(answer))),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let outcome = runtime.block_on(reqwest::dns::Resolve::resolve(
        &resolver,
        "rebind.test".parse().unwrap(),
    ));
    let outcome = outcome
        .map(|addrs| addrs.map(|one| one.ip()).collect())
        .map_err(|error| error.to_string());
    drop(runtime);
    outcome
}

#[test]
fn the_resolver_hands_back_a_public_answer() {
    assert_eq!(resolving(&["1.1.1.1"]).unwrap(), ips(&["1.1.1.1"]));
}

#[test]
fn the_resolver_refuses_a_local_answer() {
    assert!(resolving(&["127.0.0.1"]).is_err());
}

#[test]
fn the_resolver_refuses_a_mixed_answer() {
    assert!(resolving(&["1.1.1.1", "127.0.0.1"]).is_err());
}

fn nothing_connected(listener: &std::net::TcpListener) {
    listener.set_nonblocking(true).unwrap();
    let error = listener.accept().unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::WouldBlock);
}

#[test]
fn a_name_that_turns_local_after_being_checked_is_never_connected_to() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let lookup: Arc<Lookup> = Arc::new(move |_| {
        let before = calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(ips(if before == 0 {
            &["1.1.1.1"]
        } else {
            &["127.0.0.1"]
        }))
    });
    let checked = lookup("rebind.test").unwrap();
    assert!(checked.iter().all(|one| public_address(*one)));
    let client = client_looking_up(Duration::from_secs(5), lookup).unwrap();
    assert!(
        client
            .get(format!("http://rebind.test:{port}/"))
            .send()
            .is_err()
    );
    nothing_connected(&listener);
}

#[test]
fn a_name_answering_a_public_and_a_local_address_is_never_connected_to() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let lookup: Arc<Lookup> = Arc::new(|_| Ok(ips(&["1.1.1.1", "127.0.0.1"])));
    let client = client_looking_up(Duration::from_secs(5), lookup).unwrap();
    assert!(
        client
            .get(format!("http://rebind.test:{port}/"))
            .send()
            .is_err()
    );
    nothing_connected(&listener);
}
