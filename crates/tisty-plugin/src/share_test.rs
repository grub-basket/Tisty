use super::*;
use crate::trust::Provenance;

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn hosts(names: &[&str]) -> Reach {
    Reach::Hosts(names.iter().map(|one| (*one).to_owned()).collect())
}

fn record(id: &str, provenance: Provenance, granted: Vec<Grant>) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Sender".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance,
        declared: granted.clone(),
        granted,
        guides: std::collections::BTreeMap::new(),
        linked: Vec::new(),
    }
}

fn full() -> Vec<Grant> {
    vec![
        grant(PROVIDER, Reach::Everything),
        grant(NETWORK, hosts(&["b.example.com", "a.example.com"])),
    ]
}

#[test]
fn a_ready_plugin_with_the_provider_and_network_grants_is_a_provider_over_its_sorted_hosts() {
    let one = record("sender-plugin", Provenance::Listed, full());
    assert_eq!(
        provider(&one, &[(1, 0)]),
        Ok(Provider {
            id: "sender-plugin".to_owned(),
            hosts: vec!["a.example.com".to_owned(), "b.example.com".to_owned()],
        })
    );
}

#[test]
fn hosts_granted_twice_are_listed_once() {
    let mut granted = full();
    granted.push(grant(NETWORK, hosts(&["a.example.com"])));
    let one = record("sender-plugin", Provenance::Listed, granted);
    assert_eq!(provider(&one, &[(1, 0)]).unwrap().hosts.len(), 2);
}

#[test]
fn a_plugin_whose_api_major_is_no_longer_served_is_disabled() {
    let one = record("sender-plugin", Provenance::Listed, full());
    assert_eq!(provider(&one, &[(2, 0)]), Err(Withheld::Disabled));
}

#[test]
fn a_plugin_with_an_unreadable_api_is_disabled() {
    let mut one = record("sender-plugin", Provenance::Listed, full());
    one.api = "garbage".to_owned();
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::Disabled));
}

#[test]
fn a_plugin_with_only_the_network_grant_is_no_provider() {
    let granted = vec![grant(NETWORK, hosts(&["a.example.com"]))];
    let one = record("sender-plugin", Provenance::Listed, granted);
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::NoProvider));
}

#[test]
fn a_plugin_with_only_the_provider_grant_has_no_network() {
    let granted = vec![grant(PROVIDER, Reach::Everything)];
    let one = record("sender-plugin", Provenance::Listed, granted);
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::NoNetwork));
}

#[test]
fn a_network_grant_with_no_hosts_has_no_network() {
    let granted = vec![
        grant(PROVIDER, Reach::Everything),
        grant(NETWORK, Reach::Hosts(Vec::new())),
    ];
    let one = record("sender-plugin", Provenance::Listed, granted);
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::NoNetwork));
}

#[test]
fn a_network_grant_that_does_not_name_hosts_has_no_network() {
    let granted = vec![
        grant(PROVIDER, Reach::Everything),
        grant(NETWORK, Reach::Everything),
    ];
    let one = record("sender-plugin", Provenance::Listed, granted);
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::NoNetwork));
}

#[test]
fn a_plugin_with_no_grants_is_no_provider() {
    let one = record("sender-plugin", Provenance::Listed, Vec::new());
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::NoProvider));
}

#[test]
fn grants_declared_but_not_granted_do_not_make_a_provider() {
    let mut one = record("sender-plugin", Provenance::Listed, Vec::new());
    one.declared = full();
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::NoProvider));
}

#[test]
fn a_loose_plugin_holding_risky_grants_beyond_its_ceiling_is_no_provider() {
    let one = record("sender-plugin", Provenance::Loose, full());
    assert_eq!(provider(&one, &[(1, 0)]), Err(Withheld::NoProvider));
}
