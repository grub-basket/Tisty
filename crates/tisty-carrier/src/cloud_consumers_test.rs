use super::super::{ASKED, BINNING, HOMING, PASSING, Turn};
use super::*;
use crate::Consumer;
use crate::Syncing;

impl Desk {
    fn round_by(&self, by: Consumer) -> Moved {
        let mut saying = |_| {};
        Syncing::by(self.carrier.clone(), by)
            .round(
                &self.here,
                Round {
                    way: Way::Both,
                    alive: &[],
                    holds: Holds::Everywhere,
                    saying: &mut saying,
                },
            )
            .unwrap()
    }
}

#[test]
fn only_the_person_s_own_turns_may_wait_on_a_provider_or_a_lock() {
    assert!(ASKED.waits());
    assert!(BINNING.waits());
    assert!(!PASSING.waits());
    assert!(!HOMING.waits());
    assert!(
        !Turn {
            by: Consumer::Tisty,
            ..ASKED
        }
        .waits()
    );
    assert!(
        !Turn {
            by: Consumer::Tisty,
            ..BINNING
        }
        .waits()
    );
}

#[test]
fn a_wait_the_provider_asked_for_holds_a_round_asked_by_tisty_with_no_request() {
    for (setting, fake) in each_kind(|fake| fake) {
        let who = &setting.name;
        let (one, _) = pair(&setting);
        one.wrote("lo de uno");
        fake.fail_next(Hitch::Limited {
            wait: Duration::from_secs(600),
        });
        assert_eq!(
            one.round_by(Consumer::Tisty).deferred.map(|one| one.reason),
            Some(Reason::Limit),
            "{who}"
        );
        fake.forget_counts();

        let again = one.round_by(Consumer::Tisty);

        let deferred = again.deferred.expect(who);
        assert_eq!(deferred.reason, Reason::Limit, "{who}");
        assert!(deferred.retry_after.is_some(), "{who}");
        assert_eq!(
            fake.counts().requests,
            0,
            "{who}: the provider was asked again before its wait"
        );
    }
}

#[test]
fn a_round_asked_by_the_person_keeps_the_provider_s_wait_too_while_what_they_open_goes_through() {
    for (setting, fake) in each_kind(|fake| fake) {
        let who = &setting.name;
        let (one, _) = pair(&setting);
        one.wrote("lo de uno");
        fake.fail_next(Hitch::Limited {
            wait: Duration::from_secs(600),
        });
        assert_eq!(
            one.round_by(Consumer::Person)
                .deferred
                .map(|one| one.reason),
            Some(Reason::Limit),
            "{who}"
        );
        fake.forget_counts();

        let again = one.round_by(Consumer::Person);

        assert_eq!(again.deferred.expect(who).reason, Reason::Limit, "{who}");
        assert_eq!(fake.counts().requests, 0, "{who}");
        let _ = one.carrier.both_papers(&one.here, DOC);
        assert!(
            fake.counts().requests > 0,
            "{who}: what the person asked for waited on the window's own pace"
        );
        waited_out(&setting, "dev_a");
        assert_eq!(one.round_by(Consumer::Tisty).deferred, None, "{who}");
    }
}

#[test]
fn a_round_is_charged_to_the_consumer_that_asked_for_it() {
    for (setting, _) in each_kind(|fake| fake) {
        let who = &setting.name;
        let (one, two) = pair(&setting);
        one.wrote("lo de uno");

        one.round_by(Consumer::Tisty);
        two.round_by(Consumer::Person);

        let (home_one, home_two) = (home_of(&setting, "dev_a"), home_of(&setting, "dev_b"));
        let by_tisty = crate::spent_by(&home_one, Consumer::Tisty);
        assert!(by_tisty.units > 0, "{who}");
        assert_eq!(
            crate::spent_by(&home_one, Consumer::Person).units,
            0,
            "{who}"
        );
        assert!(
            crate::spent_by(&home_two, Consumer::Person).units > 0,
            "{who}"
        );
        assert_eq!(
            crate::spent_by(&home_two, Consumer::Tisty).units,
            0,
            "{who}"
        );
        assert_eq!(units_spent(&setting, "dev_a"), by_tisty.units, "{who}");
    }
}

#[test]
fn bringing_everything_home_is_charged_to_the_person() {
    for (setting, _) in each_kind(|fake| fake) {
        let who = &setting.name;
        let (one, two) = pair(&setting);
        one.filed(DOC, "# Plan\n\nlo primero\n");
        one.round_by(Consumer::Tisty);
        let mut saying = |_| {};

        two.carrier
            .bring_home(
                &two.here,
                Round {
                    way: Way::Both,
                    alive: &[],
                    holds: Holds::Everywhere,
                    saying: &mut saying,
                },
            )
            .unwrap();

        let home = home_of(&setting, "dev_b");
        assert!(crate::spent_by(&home, Consumer::Person).units > 0, "{who}");
        assert_eq!(crate::spent_by(&home, Consumer::Tisty).units, 0, "{who}");
    }
}
