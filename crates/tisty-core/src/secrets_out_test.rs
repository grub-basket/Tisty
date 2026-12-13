use super::*;

#[test]
fn a_token_in_a_link_query_is_dropped_and_named() {
    let cut = links_cut(
        "[CI](https://github.com/acme/fastyaml/actions?query=branch%3Amain&token=ghs_FAKEtokenInLink0987654321).",
    );
    assert_eq!(
        cut.text,
        "[CI](https://github.com/acme/fastyaml/actions?query=branch%3Amain)."
    );
    assert_eq!(cut.dropped, vec!["the `token` parameter of a link"]);
}

#[test]
fn a_key_with_a_provider_prefix_in_prose_is_dropped() {
    let cut = all_cut(
        "Token del repo de pruebas que me pasó: ghp_FAKEsecretTOKEN1234567890abcdefgh. Embargo.",
    );
    assert!(!cut.text.contains("ghp_FAKE"), "{}", cut.text);
    assert!(cut.text.contains(REMOVED));
    assert!(cut.text.ends_with("Embargo."));
}

#[test]
fn links_cut_leaves_a_clean_text_and_a_placeholder_untouched() {
    for clean in [
        "https://example.com/api?code=200&key=value&session=fall",
        "curl \"https://api.example.com/v1?token=$TOKEN\"",
        "ghp_FAKEsecretTOKEN1234567890abcdefgh en prosa",
    ] {
        let cut = links_cut(clean);
        assert_eq!(cut.text, clean);
        assert!(cut.dropped.is_empty(), "{clean}");
    }
}

#[test]
fn all_cut_leaves_a_clean_text_and_a_placeholder_untouched() {
    for clean in [
        "https://example.com/api?code=200&key=value&session=fall",
        "curl \"https://api.example.com/v1?token=$TOKEN\"",
        "API_TOKEN=${API_TOKEN}",
        "MAX_TOKENS=1048576",
        "Su clave de contacto PGP: 0xAB12CD34.",
    ] {
        let cut = all_cut(clean);
        assert_eq!(cut.text, clean);
        assert!(cut.dropped.is_empty(), "{clean}: {:?}", cut.dropped);
    }
}

#[test]
fn a_credential_value_is_replaced_and_its_name_is_kept() {
    let names = ["DB_PASSWORD", "SMTP_PASSWORD"];
    let words = ["Tr0ub4dor3xK", "h4nsel4ndGretel"];
    let env = |values: [&str; 2]| {
        let lines: String = names
            .iter()
            .zip(values)
            .map(|(name, value)| format!("{name}={value}\n"))
            .collect();
        format!("{lines}AWS_REGION=us-east-1\n")
    };
    let cut = all_cut(&env(words));
    assert_eq!(cut.text, env(["[secret removed]"; 2]));
    assert_eq!(
        cut.dropped,
        vec!["the value of `DB_PASSWORD`", "the value of `SMTP_PASSWORD`"]
    );
}

#[test]
fn a_private_key_block_is_replaced_whole() {
    let pem = "antes\n-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA\nabcdef\n-----END RSA PRIVATE KEY-----\ndespués\n";
    let cut = all_cut(pem);
    assert_eq!(cut.text, "antes\n[private key removed]\ndespués\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn provider_keys_of_every_prefix_go_and_a_password_before_the_host_goes() {
    let cut = all_cut(
        "a ghp_FAKEsecretTOKEN1234567890abcdefgh, gho_FAKEFAKEFAKE1234567890abcdef, AKIAIOSFODNN7EXAMPLE y https://u:p4ssw0rdLarga@host.example.com/x",
    );
    for gone in ["ghp_FAKE", "gho_FAKE", "AKIAIOSFODNN7", "p4ssw0rdLarga"] {
        assert!(!cut.text.contains(gone), "{gone}: {}", cut.text);
    }
    assert!(
        cut.text.contains("https://host.example.com/x"),
        "{}",
        cut.text
    );
    assert!(!cut.dropped.is_empty());
}

#[test]
fn a_private_key_header_with_no_end_keeps_the_lines_after_it() {
    let said =
        "The file starts with -----BEGIN PRIVATE KEY-----\nStep 2: copy it\nStep 3: restart\n";
    assert_eq!(all_cut(said).text, said);
}

#[test]
fn a_whole_private_key_goes_and_the_lines_after_it_stay() {
    let said = "Key:\n-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0B\n-----END PRIVATE KEY-----\nAfter\n";
    let cut = all_cut(said);
    assert_eq!(cut.text, "Key:\n[private key removed]\nAfter\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}
