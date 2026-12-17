use super::*;

fn ring() -> Ring {
    Ring {
        task: "01KA7B3VJ9RZ0Q8M5N2X4Y6W1T".to_string(),
        at: "2026-08-12T14:00:00.250Z".parse().unwrap(),
        heading: "Recordatorio".to_string(),
        title: "tomar la pastilla".to_string(),
        heard: true,
        urgent: false,
    }
}

#[test]
fn an_alarm_keeps_what_the_ring_says() {
    let ring = ring();

    let alarm = alarm_of(&ring);

    assert_eq!(alarm.key, ring.key());
    assert_eq!(alarm.at, ring.at.as_millisecond());
    assert_eq!(alarm.at % 1000, 250);
    assert_eq!(alarm.heading, "Recordatorio");
    assert_eq!(alarm.title, "tomar la pastilla");
    assert_eq!(alarm.task, "01KA7B3VJ9RZ0Q8M5N2X4Y6W1T");
    assert!(alarm.heard);
}

#[test]
fn an_alarm_of_a_silent_ring_is_not_heard() {
    let ring = Ring {
        heard: false,
        ..ring()
    };

    assert!(!alarm_of(&ring).heard);
}

#[test]
fn spanish_gets_its_heading() {
    assert_eq!(heading("es"), "Recordatorio");
}

#[test]
fn any_other_language_gets_the_english_heading() {
    assert_eq!(heading("en"), "Reminder");
    assert_eq!(heading("fr"), "Reminder");
    assert_eq!(heading(""), "Reminder");
}
