use super::*;

#[test]
fn a_name_that_does_not_exist_is_not_on_the_path() {
    assert_eq!(on_path("tisty-no-such-program-anywhere"), None);
}

#[test]
fn node_is_what_the_path_gives_for_node() {
    assert_eq!(node(), on_path("node"));
}
