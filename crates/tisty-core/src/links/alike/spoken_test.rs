use super::*;

#[test]
fn the_little_words_tell_spanish_from_english() {
    assert_eq!(guessed(&["Pagar la cuenta del agua"]), Some("es"));
    assert_eq!(guessed(&["Pay the water bill"]), Some("en"));
}

#[test]
fn every_text_of_a_task_counts() {
    assert_eq!(
        guessed(&["Router", "Call the company", "and ask for a new one"]),
        Some("en")
    );
}

#[test]
fn a_tie_is_spanish_only_when_it_carries_a_spanish_mark() {
    assert_eq!(guessed(&["Revisión anual"]), Some("es"));
    assert_eq!(guessed(&["¿Router?"]), Some("es"));
    assert_eq!(guessed(&["Router"]), None);
    assert_eq!(guessed(&[]), None);
}

#[test]
fn capitals_do_not_hide_a_little_word() {
    assert_eq!(guessed(&["THE ROUTER"]), Some("en"));
    assert_eq!(guessed(&["EL ROUTER"]), Some("es"));
}
