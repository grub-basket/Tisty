use crate::refusing::{Behind, behind_words, download_page};

const STRANGER: &str = "dev_f0ztyvwj";

#[test]
fn what_a_machine_left_behind_is_told_says_what_to_do_not_what_broke() {
    for lang in ["es", "en"] {
        for itself in [true, false] {
            for written_by in ["", STRANGER] {
                let (said, yes, no) = behind_words(Behind {
                    lang,
                    itself,
                    written_by,
                    from_the_store: false,
                });
                let plain = said.replace(STRANGER, "");
                assert!(!said.contains("schema"), "{said}");
                assert!(!plain.chars().any(|one| one.is_ascii_digit()), "{said}");
                assert!(!yes.is_empty() && !no.is_empty());
                assert_eq!(
                    itself,
                    !said.contains("instaló") && !said.contains("installed"),
                    "a copy something else updates has to be told so: {said}"
                );
            }
        }
    }
    assert_eq!(download_page("es"), "https://www.tisty.app/es/#download");
    assert_eq!(download_page("es-CL"), "https://www.tisty.app/es/#download");
    assert_eq!(download_page("en"), "https://www.tisty.app/#download");
    assert_eq!(download_page("fr"), "https://www.tisty.app/#download");
}

#[test]
fn the_machine_that_wrote_ahead_is_named() {
    for lang in ["es", "en"] {
        let (said, ..) = behind_words(Behind {
            lang,
            itself: true,
            written_by: STRANGER,
            from_the_store: false,
        });
        assert!(said.contains(&format!("«{STRANGER}»")), "{said}");
        assert!(!said.contains("Store"), "{said}");
    }
}

#[test]
fn a_store_copy_is_told_another_install_on_this_computer_may_have_written_ahead() {
    for lang in ["es", "en"] {
        let (said, ..) = behind_words(Behind {
            lang,
            itself: false,
            written_by: STRANGER,
            from_the_store: true,
        });
        assert!(said.contains("Microsoft Store"), "{said}");
        assert!(said.contains(&format!("«{STRANGER}»")), "{said}");

        let (unnamed, ..) = behind_words(Behind {
            lang,
            itself: false,
            written_by: "",
            from_the_store: true,
        });
        assert!(
            !unnamed.contains("Microsoft Store"),
            "without a machine to name there is nothing to point at: {unnamed}"
        );
    }
}

#[test]
fn a_move_that_did_not_go_through_is_told_in_the_persons_language_and_says_nothing_was_lost() {
    let spanish = crate::refusing::not_moved_words("es", "access denied");
    let english = crate::refusing::not_moved_words("en", "access denied");

    assert!(spanish.contains("Nada se perdió") && spanish.ends_with("access denied"));
    assert!(english.contains("Nothing was lost") && english.ends_with("access denied"));
}
