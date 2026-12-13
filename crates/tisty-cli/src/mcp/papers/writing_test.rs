use super::not_spoken;

#[test]
fn a_refusal_names_an_unknown_icon_and_the_nearest_names() {
    let said = not_spoken("HTML", "un ::dgo:: y <div>x</div>");
    assert!(
        said.starts_with("No icon is called `dgo`; near it: dog"),
        "{said}"
    );
    assert!(said.contains("icons/<family or word>"), "{said}");
}

#[test]
fn a_refusal_with_no_unknown_icon_opens_with_the_language() {
    assert!(not_spoken("HTML", "::dog:: <div>x</div>").starts_with("Tisty does not keep"));
}
