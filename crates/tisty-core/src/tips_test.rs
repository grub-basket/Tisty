use super::*;
use crate::event::{DocAdd, Event, Op, TaskAdd};
use crate::model::DateSpec;

const NOW_S: i64 = 1_800_000_000;
const DAY_S: i64 = 86_400;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(seconds).unwrap()
}

fn now() -> Timestamp {
    at(NOW_S)
}

fn ago(days: i64) -> Timestamp {
    at(NOW_S - days * DAY_S)
}

fn hours_ago(hours: i64) -> Timestamp {
    at(NOW_S - hours * 3_600)
}

fn a_day() -> DateSpec {
    DateSpec::all_day("2026-12-03".parse().unwrap(), "UTC")
}

fn utc() -> TimeZone {
    TimeZone::UTC
}

fn never_nothing() -> (Vec<String>, BTreeMap<String, Timestamp>) {
    (Vec::new(), BTreeMap::new())
}

fn eager() -> Facts {
    Facts {
        skills: true,
        agent_task_days: 3,
        ..Facts::default()
    }
}

fn due_with(
    facts: &Facts,
    never: &[String],
    ok: &BTreeMap<String, Timestamp>,
    shown_at: Option<Timestamp>,
    since: Option<Timestamp>,
) -> Option<&'static str> {
    due(
        facts,
        Seen {
            never,
            ok,
            shown_at,
            since,
        },
        now(),
    )
}

fn plain_due(facts: &Facts, since: Option<Timestamp>) -> Option<&'static str> {
    let (never, ok) = never_nothing();
    due_with(facts, &never, &ok, None, since)
}

#[test]
fn nothing_is_due_before_the_first_week_is_over() {
    assert_eq!(plain_due(&eager(), Some(ago(0))), None);
    assert_eq!(plain_due(&eager(), Some(hours_ago(24 * 7 - 1))), None);
    assert_eq!(plain_due(&eager(), Some(ago(3))), None);
}

#[test]
fn the_first_week_ends_exactly_at_seven_days() {
    assert_eq!(plain_due(&eager(), Some(ago(7))), Some("skill-task"));
    assert_eq!(plain_due(&eager(), Some(ago(30))), Some("skill-task"));
}

#[test]
fn without_a_day_one_nothing_is_due() {
    assert_eq!(plain_due(&eager(), None), None);
}

#[test]
fn a_since_in_the_future_is_never_trusted() {
    let future = at(NOW_S + 1);
    assert_eq!(plain_due(&eager(), Some(future)), None);
    assert_eq!(plain_due(&eager(), Some(at(NOW_S + 400 * DAY_S))), None);
}

#[test]
fn a_since_of_exactly_now_is_still_the_first_day() {
    assert_eq!(plain_due(&eager(), Some(now())), None);
}

#[test]
fn a_tip_shown_less_than_a_week_ago_holds_the_next_one_back() {
    let (never, ok) = never_nothing();
    let since = Some(ago(60));

    assert_eq!(due_with(&eager(), &never, &ok, Some(now()), since), None);
    assert_eq!(
        due_with(&eager(), &never, &ok, Some(hours_ago(24 * 7 - 1)), since),
        None
    );
    assert_eq!(due_with(&eager(), &never, &ok, Some(ago(3)), since), None);
}

#[test]
fn a_tip_shown_a_week_ago_lets_the_next_one_through() {
    let (never, ok) = never_nothing();
    let since = Some(ago(60));

    assert_eq!(
        due_with(&eager(), &never, &ok, Some(ago(7)), since),
        Some("skill-task")
    );
    assert_eq!(
        due_with(&eager(), &never, &ok, Some(ago(40)), since),
        Some("skill-task")
    );
}

#[test]
fn a_shown_at_in_the_future_does_not_hold_anything_back() {
    let (never, ok) = never_nothing();
    let since = Some(ago(60));

    assert_eq!(
        due_with(&eager(), &never, &ok, Some(at(NOW_S + 1)), since),
        Some("skill-task")
    );
    assert_eq!(
        due_with(&eager(), &never, &ok, Some(at(NOW_S + 90 * DAY_S)), since),
        Some("skill-task")
    );
}

#[test]
fn a_tip_marked_never_is_skipped_for_the_next_wanted_one() {
    let facts = Facts {
        agent_doc_days: 3,
        ..eager()
    };
    let (_, ok) = never_nothing();
    let never = vec!["skill-task".to_string()];

    assert_eq!(
        due_with(&facts, &never, &ok, None, Some(ago(60))),
        Some("skill-define")
    );
}

#[test]
fn when_every_wanted_tip_is_never_nothing_is_due() {
    let (_, ok) = never_nothing();
    let never = vec!["skill-task".to_string()];

    assert_eq!(due_with(&eager(), &never, &ok, None, Some(ago(60))), None);
}

#[test]
fn a_never_for_an_unknown_id_changes_nothing() {
    let (_, ok) = never_nothing();
    let never = vec!["nothing".to_string()];

    assert_eq!(
        due_with(&eager(), &never, &ok, None, Some(ago(60))),
        Some("skill-task")
    );
}

#[test]
fn a_tip_okd_less_than_thirty_days_ago_waits() {
    let never = Vec::new();
    let since = Some(ago(90));

    for days in [0, 1, 15, 29] {
        let ok = BTreeMap::from([("skill-task".to_string(), ago(days))]);
        assert_eq!(
            due_with(&eager(), &never, &ok, None, since),
            None,
            "{days} days"
        );
    }
    let ok = BTreeMap::from([("skill-task".to_string(), hours_ago(24 * 30 - 1))]);
    assert_eq!(due_with(&eager(), &never, &ok, None, since), None);
}

#[test]
fn a_tip_okd_thirty_days_ago_comes_back() {
    let never = Vec::new();
    let since = Some(ago(90));

    for days in [30, 31, 80] {
        let ok = BTreeMap::from([("skill-task".to_string(), ago(days))]);
        assert_eq!(
            due_with(&eager(), &never, &ok, None, since),
            Some("skill-task"),
            "{days} days"
        );
    }
}

#[test]
fn an_ok_in_the_future_still_holds_the_tip_back_no_longer() {
    let never = Vec::new();
    let ok = BTreeMap::from([("skill-task".to_string(), at(NOW_S + DAY_S))]);

    assert_eq!(
        due_with(&eager(), &never, &ok, None, Some(ago(90))),
        Some("skill-task")
    );
}

#[test]
fn an_okd_tip_gives_way_to_the_next_wanted_one() {
    let facts = Facts {
        agent_doc_days: 3,
        ..eager()
    };
    let never = Vec::new();
    let ok = BTreeMap::from([("skill-task".to_string(), ago(2))]);

    assert_eq!(
        due_with(&facts, &never, &ok, None, Some(ago(90))),
        Some("skill-define")
    );
}

#[test]
fn the_catalog_order_decides_between_two_wanted_tips() {
    let facts = Facts {
        skills: true,
        agent_task_days: 3,
        agent_doc_days: 3,
        closed_days: 5,
        agent_docs_written: 3,
        person_task_days: 4,
        person_tasks: 10,
        papers: 30,
        ..Facts::default()
    };
    let mut never = Vec::new();
    let ok = BTreeMap::new();
    let mut order = Vec::new();

    while let Some(id) = due_with(&facts, &never, &ok, None, Some(ago(90))) {
        order.push(id);
        never.push(id.to_string());
    }

    assert_eq!(
        order,
        vec![
            "skill-task",
            "skill-define",
            "skill-daily",
            "earlier",
            "quick-capture",
            "natural",
            "palette",
            #[cfg(tisty_flag = "brainsty_plugin")]
            "brainsty"
        ]
    );
}

#[test]
fn a_later_tip_is_offered_when_an_earlier_one_is_not_wanted() {
    let facts = Facts {
        agent_docs_written: 3,
        ..Facts::default()
    };

    assert_eq!(plain_due(&facts, Some(ago(60))), Some("earlier"));
}

#[test]
fn nothing_wanted_means_nothing_due() {
    assert_eq!(plain_due(&Facts::default(), Some(ago(60))), None);
}

#[test]
fn the_catalog_has_eleven_distinct_ids_and_a_quiet_word() {
    assert_eq!(CATALOG.len(), 11);
    let distinct: BTreeSet<_> = CATALOG.iter().collect();
    assert_eq!(distinct.len(), 11);
    assert_eq!(QUIET, "tips");
}

#[test]
fn palette_and_brainsty_wait_for_two_weeks_at_home() {
    let facts = Facts {
        papers: 30,
        ..Facts::default()
    };

    assert_eq!(plain_due(&facts, Some(ago(13))), None);
    assert_eq!(plain_due(&facts, Some(hours_ago(24 * 14 - 1))), None);
    assert_eq!(plain_due(&facts, Some(ago(14))), Some("palette"));
    assert_eq!(plain_due(&facts, Some(ago(100))), Some("palette"));
}

#[cfg(tisty_flag = "brainsty_plugin")]
#[test]
fn brainsty_is_due_at_fifteen_papers_and_palette_waits_for_twenty() {
    let few = Facts {
        papers: 15,
        ..Facts::default()
    };
    let many = Facts {
        papers: 20,
        ..Facts::default()
    };

    assert_eq!(plain_due(&few, Some(ago(14))), Some("brainsty"));
    assert_eq!(plain_due(&many, Some(ago(14))), Some("palette"));
}

#[test]
fn the_other_tips_do_not_wait_for_two_weeks() {
    let facts = Facts {
        agent_docs_written: 3,
        ..Facts::default()
    };

    assert_eq!(plain_due(&facts, Some(ago(7))), Some("earlier"));
}

fn on(id: &str, facts: &Facts, at_home: bool) -> bool {
    wanted(id, facts, at_home)
}

#[test]
fn skill_task_wants_skills_and_three_agent_days() {
    let base = Facts {
        skills: true,
        agent_task_days: 3,
        ..Facts::default()
    };

    assert!(on("skill-task", &base, false));
    assert!(!on(
        "skill-task",
        &Facts {
            agent_task_days: 2,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "skill-task",
        &Facts {
            skills: false,
            ..base
        },
        false
    ));
}

#[test]
fn skill_plan_wants_skills_and_three_agent_doc_days() {
    let base = Facts {
        skills: true,
        agent_doc_days: 3,
        ..Facts::default()
    };

    assert!(on("skill-define", &base, false));
    assert!(!on(
        "skill-define",
        &Facts {
            agent_doc_days: 2,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "skill-define",
        &Facts {
            skills: false,
            ..base
        },
        false
    ));
}

#[test]
fn skill_idea_wants_five_ideas_none_written_by_an_agent_and_skills() {
    let base = Facts {
        skills: true,
        ideas: 5,
        ..Facts::default()
    };

    assert!(on("skill-idea", &base, false));
    assert!(!on(
        "skill-idea",
        &Facts {
            ideas: 4,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "skill-idea",
        &Facts {
            ideas_by_agent: true,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "skill-idea",
        &Facts {
            skills: false,
            ..base
        },
        false
    ));
}

#[test]
fn skill_daily_wants_five_closed_days_and_an_agent_at_work() {
    let by_task = Facts {
        skills: true,
        closed_days: 5,
        agent_task_days: 1,
        ..Facts::default()
    };
    let by_doc = Facts {
        skills: true,
        closed_days: 5,
        agent_doc_days: 1,
        ..Facts::default()
    };

    assert!(on("skill-daily", &by_task, false));
    assert!(on("skill-daily", &by_doc, false));
    assert!(!on(
        "skill-daily",
        &Facts {
            closed_days: 4,
            ..by_task.clone()
        },
        false
    ));
    assert!(!on(
        "skill-daily",
        &Facts {
            agent_task_days: 0,
            ..by_task.clone()
        },
        false
    ));
    assert!(!on(
        "skill-daily",
        &Facts {
            skills: false,
            ..by_task
        },
        false
    ));
}

#[test]
fn skill_bug_wants_three_bug_tasks_of_the_person_and_skills() {
    let base = Facts {
        skills: true,
        person_bugs: 3,
        ..Facts::default()
    };

    assert!(on("skill-bug", &base, false));
    assert!(!on(
        "skill-bug",
        &Facts {
            person_bugs: 2,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "skill-bug",
        &Facts {
            skills: false,
            ..base
        },
        false
    ));
}

#[test]
fn skill_report_wants_two_reports_of_the_person_and_skills() {
    let base = Facts {
        skills: true,
        person_reports: 2,
        ..Facts::default()
    };

    assert!(on("skill-report", &base, false));
    assert!(!on(
        "skill-report",
        &Facts {
            person_reports: 1,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "skill-report",
        &Facts {
            skills: false,
            ..base
        },
        false
    ));
}

#[test]
fn earlier_wants_three_docs_written_by_an_agent() {
    let base = Facts {
        agent_docs_written: 3,
        ..Facts::default()
    };

    assert!(on("earlier", &base, false));
    assert!(!on(
        "earlier",
        &Facts {
            agent_docs_written: 2,
            ..base
        },
        false
    ));
}

#[test]
fn quick_capture_wants_four_days_of_tasks_and_the_shortcut_on() {
    let base = Facts {
        person_task_days: 4,
        ..Facts::default()
    };

    assert!(on("quick-capture", &base, false));
    assert!(!on(
        "quick-capture",
        &Facts {
            person_task_days: 3,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "quick-capture",
        &Facts {
            quick_off: true,
            ..base
        },
        false
    ));
}

#[test]
fn natural_wants_ten_tasks_and_fewer_than_two_dated() {
    let base = Facts {
        person_tasks: 10,
        person_dated: 1,
        ..Facts::default()
    };

    assert!(on("natural", &base, false));
    assert!(on(
        "natural",
        &Facts {
            person_dated: 0,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "natural",
        &Facts {
            person_tasks: 9,
            ..base.clone()
        },
        false
    ));
    assert!(!on(
        "natural",
        &Facts {
            person_dated: 2,
            ..base
        },
        false
    ));
}

#[test]
fn palette_wants_twenty_papers_and_two_weeks() {
    let base = Facts {
        papers: 20,
        ..Facts::default()
    };

    assert!(on("palette", &base, true));
    assert!(!on("palette", &base, false));
    assert!(!on("palette", &Facts { papers: 19, ..base }, true));
}

#[cfg(tisty_flag = "brainsty_plugin")]
#[test]
fn brainsty_wants_fifteen_papers_and_two_weeks() {
    let base = Facts {
        papers: 15,
        ..Facts::default()
    };

    assert!(on("brainsty", &base, true));
    assert!(!on("brainsty", &base, false));
    assert!(!on("brainsty", &Facts { papers: 14, ..base }, true));
}

#[cfg(not(tisty_flag = "brainsty_plugin"))]
#[test]
fn brainsty_is_never_wanted_without_its_plugin() {
    let base = Facts {
        papers: 30,
        ..Facts::default()
    };

    assert!(!on("brainsty", &base, true));
}

#[test]
fn an_unknown_id_is_never_wanted() {
    let everything = Facts {
        skills: true,
        agent_task_days: 99,
        agent_doc_days: 99,
        agent_docs_written: 99,
        person_task_days: 99,
        person_tasks: 99,
        closed_days: 99,
        papers: 99,
        ideas: 99,
        ..Facts::default()
    };

    assert!(!on("nothing", &everything, true));
    assert!(!on("", &everything, true));
}

#[test]
fn the_first_ok_records_the_time_and_keeps_the_tip_on() {
    let (mut never, mut ok) = never_nothing();

    settled(&mut never, &mut ok, "earlier", false, now());

    assert_eq!(ok.get("earlier"), Some(&now()));
    assert!(never.is_empty());
}

#[test]
fn the_second_ok_moves_the_tip_to_never() {
    let (mut never, mut ok) = never_nothing();
    settled(&mut never, &mut ok, "earlier", false, ago(40));

    settled(&mut never, &mut ok, "earlier", false, now());

    assert!(ok.is_empty());
    assert_eq!(never, vec!["earlier".to_string()]);
}

#[test]
fn forever_moves_the_tip_to_never_at_once() {
    let (mut never, mut ok) = never_nothing();

    settled(&mut never, &mut ok, "natural", true, now());

    assert!(ok.is_empty());
    assert_eq!(never, vec!["natural".to_string()]);
}

#[test]
fn forever_clears_an_earlier_ok_and_does_not_repeat_the_never() {
    let (mut never, mut ok) = never_nothing();
    settled(&mut never, &mut ok, "natural", false, ago(40));
    settled(&mut never, &mut ok, "natural", true, ago(10));
    settled(&mut never, &mut ok, "natural", true, now());

    assert!(ok.is_empty());
    assert_eq!(never, vec!["natural".to_string()]);
}

#[test]
fn settling_an_unknown_id_records_no_never() {
    let (mut never, mut ok) = never_nothing();

    settled(&mut never, &mut ok, "nothing", true, now());

    assert!(never.is_empty());
    assert!(ok.is_empty());
}

#[test]
fn settling_leaves_the_other_tips_alone() {
    let (mut never, mut ok) = never_nothing();
    settled(&mut never, &mut ok, "earlier", false, ago(5));

    settled(&mut never, &mut ok, "natural", false, now());

    assert_eq!(ok.len(), 2);
    assert!(never.is_empty());
}

#[test]
fn using_a_feature_moves_its_tip_to_never() {
    let mut never = Vec::new();

    used(&mut never, "palette");

    assert_eq!(never, vec!["palette".to_string()]);
}

#[test]
fn using_a_feature_twice_says_it_once() {
    let mut never = Vec::new();

    used(&mut never, "palette");
    used(&mut never, "palette");
    used(&mut never, "brainsty");

    assert_eq!(never, vec!["palette".to_string(), "brainsty".to_string()]);
}

#[test]
fn an_id_outside_the_catalog_is_not_kept() {
    let mut never = Vec::new();

    used(&mut never, "nothing");
    used(&mut never, "");

    assert!(never.is_empty());
}

#[test]
fn every_catalog_id_can_be_used() {
    let mut never = Vec::new();

    for id in CATALOG {
        used(&mut never, id);
    }

    assert_eq!(never.len(), CATALOG.len());
}

#[test]
fn each_client_has_its_way_of_calling_a_skill() {
    assert_eq!(calling("codex"), Calling::Dollar);
    assert_eq!(calling("opencode"), Calling::At);
    for client in ["claude-code", "vscode", "antigravity", "qwen", "windsurf"] {
        assert_eq!(calling(client), Calling::Slash, "{client}");
    }
}

#[test]
fn any_other_client_says_the_skill_in_words() {
    for client in [
        "cursor",
        "zed",
        "gemini-cli",
        "claude-desktop",
        "kimi",
        "",
        "Codex",
        "nothing",
    ] {
        assert_eq!(calling(client), Calling::Said, "{client}");
    }
}

#[test]
fn a_calling_is_written_in_lowercase() {
    assert_eq!(serde_json::to_string(&Calling::Slash).unwrap(), "\"slash\"");
    assert_eq!(
        serde_json::to_string(&Calling::Dollar).unwrap(),
        "\"dollar\""
    );
    assert_eq!(serde_json::to_string(&Calling::At).unwrap(), "\"at\"");
    assert_eq!(serde_json::to_string(&Calling::Said).unwrap(), "\"said\"");
}

#[test]
fn only_the_skill_tips_are_skills() {
    let skills: Vec<_> = CATALOG.iter().filter(|id| is_skill(id)).collect();

    assert_eq!(
        skills,
        vec![
            &"skill-task",
            &"skill-define",
            &"skill-idea",
            &"skill-daily",
            &"skill-bug",
            &"skill-report"
        ]
    );
    assert!(!is_skill("skill"));
    assert!(!is_skill(""));
}

struct Desk {
    state: State,
    person: DeviceId,
    agent: DeviceId,
    clock: i64,
}

impl Desk {
    fn new() -> Self {
        let mut state = State::default();
        let agent = DeviceId("dev_agent".into());
        state.agents.insert(agent.clone());
        Self {
            state,
            person: DeviceId("dev_person".into()),
            agent,
            clock: NOW_S - 100 * DAY_S,
        }
    }

    fn apply(&mut self, by: &DeviceId, via: Option<&str>, op: Op) {
        self.clock += 1;
        let mut event = Event::new(by.clone(), at(self.clock), op);
        event.via = via.map(str::to_string);
        self.state.apply(&event);
    }

    fn task(
        &mut self,
        by: &DeviceId,
        via: Option<&str>,
        days_ago: i64,
        shape: impl FnOnce(&mut TaskAdd),
    ) -> ulid::Ulid {
        let ms = u64::try_from((NOW_S - days_ago * DAY_S) * 1_000).unwrap();
        let id = ulid::Ulid::from_parts(ms, u128::try_from(self.clock).unwrap());
        let mut d = TaskAdd::new("a task", format!("a{}", self.clock));
        shape(&mut d);
        self.apply(by, via, Op::TaskAdd { id, d });
        id
    }

    fn agent_task(&mut self, days_ago: i64) -> ulid::Ulid {
        let by = self.agent.clone();
        self.task(&by, None, days_ago, |_| {})
    }

    fn person_task(&mut self, days_ago: i64) -> ulid::Ulid {
        let by = self.person.clone();
        self.task(&by, None, days_ago, |_| {})
    }

    fn closed(&mut self, id: ulid::Ulid, days_ago: i64) {
        let by = self.person.clone();
        self.clock = NOW_S - days_ago * DAY_S - 1;
        self.apply(&by, None, Op::TaskDone { id, filled: false });
    }

    fn doc(
        &mut self,
        by: &DeviceId,
        via: Option<&str>,
        made_days_ago: i64,
        wrote_days_ago: i64,
        shape: impl FnOnce(&mut DocAdd),
    ) -> ulid::Ulid {
        let id = ulid::Ulid::generate();
        let file = format!("file-{}", self.clock);
        let mut d = DocAdd {
            file: file.clone(),
            order: file,
            made: Some(ago(made_days_ago)),
            wrote: Some(ago(wrote_days_ago)),
            ..DocAdd::default()
        };
        shape(&mut d);
        self.apply(by, via, Op::DocAdd { id, d });
        id
    }

    fn agent_doc(&mut self, made_days_ago: i64, wrote_days_ago: i64) -> ulid::Ulid {
        let by = self.agent.clone();
        self.doc(&by, None, made_days_ago, wrote_days_ago, |_| {})
    }

    fn facts(&self) -> Facts {
        facts(&self.state, now(), &utc())
    }
}

#[test]
fn an_empty_state_gives_empty_facts() {
    assert_eq!(Desk::new().facts(), Facts::default());
}

#[test]
fn agent_tasks_count_by_distinct_days_not_by_tasks() {
    let mut desk = Desk::new();
    for _ in 0..5 {
        desk.agent_task(2);
    }
    desk.agent_task(5);

    let facts = desk.facts();

    assert_eq!(facts.agent_task_days, 2);
    assert_eq!(facts.person_task_days, 0);
    assert_eq!(facts.person_tasks, 0);
}

#[test]
fn person_tasks_count_apart_from_the_agent_ones() {
    let mut desk = Desk::new();
    desk.person_task(1);
    desk.person_task(1);
    desk.person_task(3);
    desk.agent_task(4);

    let facts = desk.facts();

    assert_eq!(facts.person_task_days, 2);
    assert_eq!(facts.person_tasks, 3);
    assert_eq!(facts.agent_task_days, 1);
}

#[test]
fn the_creation_day_comes_from_the_ulid_not_from_the_event_time() {
    let mut desk = Desk::new();
    desk.clock = NOW_S - 100 * DAY_S;
    desk.agent_task(1);

    assert_eq!(desk.facts().agent_task_days, 1);
}

#[test]
fn task_days_use_the_window_of_fourteen_days() {
    let mut desk = Desk::new();
    desk.agent_task(0);
    desk.agent_task(13);
    desk.person_task(0);
    desk.person_task(13);
    desk.agent_task(14);
    desk.agent_task(40);
    desk.person_task(14);
    desk.person_task(40);

    let facts = desk.facts();

    assert_eq!(facts.agent_task_days, 2);
    assert_eq!(facts.person_task_days, 2);
    assert_eq!(facts.person_tasks, 4);
}

#[test]
fn a_task_from_the_future_is_not_a_day_of_use() {
    let mut desk = Desk::new();
    desk.agent_task(-1);
    desk.person_task(-3);

    let facts = desk.facts();

    assert_eq!(facts.agent_task_days, 0);
    assert_eq!(facts.person_task_days, 0);
    assert_eq!(facts.person_tasks, 1);
}

#[test]
fn the_day_is_the_one_in_the_given_zone() {
    let mut desk = Desk::new();
    let by = desk.agent.clone();
    let morning = NOW_S - 3 * DAY_S;
    for (seed, seconds) in [(1, morning), (2, morning + 14 * 3_600)] {
        let ms = u64::try_from(seconds * 1_000).unwrap();
        desk.apply(
            &by,
            None,
            Op::TaskAdd {
                id: ulid::Ulid::from_parts(ms, seed),
                d: TaskAdd::new("a task", "a"),
            },
        );
    }

    let here = facts(&desk.state, now(), &utc());
    let west = facts(&desk.state, now(), &TimeZone::fixed(jiff::tz::offset(-12)));

    assert_eq!(here.agent_task_days, 1);
    assert_eq!(west.agent_task_days, 2);
}

#[test]
fn a_task_dated_or_with_a_deadline_counts_as_dated() {
    let mut desk = Desk::new();
    let by = desk.person.clone();
    desk.task(&by, None, 1, |d| d.date = Some(a_day()));
    desk.task(&by, None, 1, |d| d.deadline = Some(a_day()));
    desk.person_task(2);
    let agent = desk.agent.clone();
    desk.task(&agent, None, 1, |d| d.date = Some(a_day()));

    let facts = desk.facts();

    assert_eq!(facts.person_tasks, 3);
    assert_eq!(facts.person_dated, 2);
}

#[test]
fn a_bug_task_counts_by_a_word_of_its_title_within_thirty_days_and_only_the_persons() {
    let mut desk = Desk::new();
    let by = desk.person.clone();
    for title in [
        "Bug: photo import",
        "El error al guardar",
        "Falla el sync",
        "Debugging notes",
    ] {
        desk.task(&by, None, 5, |d| d.title = title.into());
    }
    desk.task(&by, None, 40, |d| d.title = "Old bug".into());
    let agent = desk.agent.clone();
    desk.task(&agent, None, 5, |d| d.title = "Bug of the agent".into());

    assert_eq!(desk.facts().person_bugs, 3);
}

#[test]
fn a_report_counts_by_a_word_of_its_title_when_the_person_made_it_and_it_is_no_page() {
    let mut desk = Desk::new();
    let by = desk.person.clone();
    let agent = desk.agent.clone();
    let titled = |desk: &mut Desk, by: &DeviceId, made: i64, title: &str, page: bool| {
        let id = desk.doc(by, None, made, made, |_| {});
        let doc = desk.state.docs.get_mut(&id).unwrap();
        doc.title = Some(title.into());
        if page {
            doc.page_of = Some(ulid::Ulid::generate());
        }
    };
    titled(&mut desk, &by, 3, "Informe: importación", false);
    titled(&mut desk, &by, 3, "Audit of the sync", false);
    titled(&mut desk, &by, 3, "Report page", true);
    titled(&mut desk, &by, 40, "Old report", false);
    titled(&mut desk, &agent, 3, "Informe del agente", false);

    assert_eq!(desk.facts().person_reports, 2);
}

#[test]
fn a_task_by_nobody_known_counts_for_neither_side() {
    let mut desk = Desk::new();
    let id = desk.person_task(1);
    desk.state.tasks.get_mut(&id).unwrap().created_by = None;

    let facts = desk.facts();

    assert_eq!(facts.person_tasks, 0);
    assert_eq!(facts.person_task_days, 0);
    assert_eq!(facts.agent_task_days, 0);
}

#[test]
fn closed_days_count_distinct_days_within_fourteen() {
    let mut desk = Desk::new();
    let one = desk.person_task(30);
    let two = desk.person_task(30);
    let three = desk.person_task(30);
    let four = desk.person_task(30);
    let five = desk.person_task(30);
    let six = desk.person_task(30);
    desk.closed(one, 1);
    desk.closed(two, 1);
    desk.closed(three, 4);
    desk.closed(four, 13);
    desk.closed(five, 14);
    desk.closed(six, 60);

    assert_eq!(desk.facts().closed_days, 3);
}

#[test]
fn a_task_that_was_never_closed_has_no_closed_day() {
    let mut desk = Desk::new();
    desk.person_task(2);

    assert_eq!(desk.facts().closed_days, 0);
}

#[test]
fn a_closed_agent_task_counts_as_a_closed_day_too() {
    let mut desk = Desk::new();
    let id = desk.agent_task(2);
    desk.closed(id, 1);

    assert_eq!(desk.facts().closed_days, 1);
}

#[test]
fn agent_doc_days_join_what_it_made_and_what_it_wrote() {
    let mut desk = Desk::new();
    desk.agent_doc(2, 2);
    desk.agent_doc(3, 3);
    desk.agent_doc(10, 4);

    assert_eq!(desk.facts().agent_doc_days, 4);
}

#[test]
fn agent_doc_days_are_distinct_days_not_documents() {
    let mut desk = Desk::new();
    for _ in 0..6 {
        desk.agent_doc(2, 2);
    }

    assert_eq!(desk.facts().agent_doc_days, 1);
}

#[test]
fn agent_doc_days_use_the_window_of_thirty_days() {
    let mut desk = Desk::new();
    desk.agent_doc(29, 29);
    desk.agent_doc(30, 30);
    desk.agent_doc(60, 60);

    assert_eq!(desk.facts().agent_doc_days, 1);
}

#[test]
fn a_doc_made_by_a_person_adds_no_agent_day() {
    let mut desk = Desk::new();
    let by = desk.person.clone();
    desk.doc(&by, None, 2, 2, |_| {});

    let facts = desk.facts();

    assert_eq!(facts.agent_doc_days, 0);
    assert_eq!(facts.agent_docs_written, 0);
}

#[test]
fn what_an_agent_wrote_on_a_persons_doc_still_counts() {
    let mut desk = Desk::new();
    let by = desk.person.clone();
    let id = desk.doc(&by, None, 40, 40, |_| {});
    let agent = desk.agent.clone();
    let doc = desk.state.docs.get_mut(&id).unwrap();
    doc.wrote_by = Some(agent);
    doc.wrote = Some(ago(2));

    let facts = desk.facts();

    assert_eq!(facts.agent_doc_days, 1);
    assert_eq!(facts.agent_docs_written, 1);
}

#[test]
fn docs_written_by_an_agent_count_only_within_seven_days() {
    let mut desk = Desk::new();
    desk.agent_doc(1, 0);
    desk.agent_doc(1, 6);
    desk.agent_doc(1, 7);
    desk.agent_doc(1, 20);

    let facts = desk.facts();

    assert_eq!(facts.agent_docs_written, 2);
    assert_eq!(facts.agent_doc_days, 5);
}

#[test]
fn a_doc_written_in_the_future_is_not_counted() {
    let mut desk = Desk::new();
    desk.agent_doc(-1, -1);

    let facts = desk.facts();

    assert_eq!(facts.agent_docs_written, 0);
    assert_eq!(facts.agent_doc_days, 0);
}

#[test]
fn via_is_the_client_that_wrote_most() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("codex"), 1, |_| {});
    desk.task(&agent, Some("claude-code"), 1, |_| {});
    desk.task(&agent, Some("claude-code"), 2, |_| {});
    desk.doc(&agent, Some("codex"), 3, 3, |_| {});
    desk.doc(&agent, Some("codex"), 4, 4, |_| {});

    assert_eq!(desk.facts().via.as_deref(), Some("codex"));
}

#[test]
fn via_adds_tasks_and_documents_together() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("claude-code"), 1, |_| {});
    desk.task(&agent, Some("claude-code"), 2, |_| {});
    desk.doc(&agent, Some("opencode"), 3, 3, |_| {});
    desk.doc(&agent, Some("opencode"), 4, 4, |_| {});
    desk.doc(&agent, Some("opencode"), 5, 5, |_| {});

    assert_eq!(desk.facts().via.as_deref(), Some("opencode"));
}

#[test]
fn a_tie_in_via_goes_to_the_name_that_sorts_first() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("opencode"), 1, |_| {});
    desk.task(&agent, Some("codex"), 1, |_| {});
    desk.task(&agent, Some("vscode"), 1, |_| {});

    assert_eq!(desk.facts().via.as_deref(), Some("codex"));
}

#[test]
fn via_names_the_client_by_its_id_whatever_it_called_itself() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("codex-mcp-client"), 1, |_| {});

    assert_eq!(desk.facts().via.as_deref(), Some("codex"));
}

#[test]
fn via_ignores_a_client_nobody_knows_and_a_person_who_spoke_through_one() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    let person = desk.person.clone();
    desk.task(&agent, Some("mystery"), 1, |_| {});
    desk.task(&agent, None, 1, |_| {});
    desk.task(&person, Some("codex"), 1, |_| {});

    assert_eq!(desk.facts().via, None);
}

#[test]
fn only_the_clients_that_read_skills_say_so() {
    for client in [
        "claude-code",
        "codex",
        "vscode",
        "gemini-cli",
        "cursor",
        "deepseek-harness",
        "opencode",
        "antigravity",
        "qwen",
        "windsurf",
    ] {
        assert!(reads_skills(client), "{client}");
    }
    for client in [
        "claude-desktop",
        "zed",
        "kimi",
        "openclaw",
        "vibe",
        "crush",
        "",
        "Codex",
        "nothing",
    ] {
        assert!(!reads_skills(client), "{client}");
    }
}

#[test]
fn every_client_that_has_its_own_way_of_calling_a_skill_reads_them() {
    for client in [
        "codex",
        "opencode",
        "claude-code",
        "vscode",
        "antigravity",
        "qwen",
        "windsurf",
    ] {
        assert!(reads_skills(client), "{client}");
    }
}

#[test]
fn a_client_that_reads_no_skills_never_becomes_the_via_however_much_it_wrote() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    for _ in 0..5 {
        desk.task(&agent, Some("claude-desktop"), 1, |_| {});
    }
    desk.doc(&agent, Some("zed"), 2, 2, |_| {});
    desk.doc(&agent, Some("kimi"), 3, 3, |_| {});
    desk.task(&agent, Some("codex"), 1, |_| {});

    assert_eq!(desk.facts().via.as_deref(), Some("codex"));
}

#[test]
fn there_is_no_via_when_only_clients_that_read_no_skills_wrote() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("claude-desktop"), 1, |_| {});
    desk.doc(&agent, Some("zed"), 2, 2, |_| {});

    assert_eq!(desk.facts().via, None);
}

#[test]
fn a_client_that_reads_no_skills_adds_nothing_to_the_count_of_one_that_does() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("opencode"), 1, |_| {});
    desk.task(&agent, Some("opencode"), 2, |_| {});
    desk.task(&agent, Some("claude-code"), 1, |_| {});
    for _ in 0..3 {
        desk.doc(&agent, Some("claude-desktop"), 3, 3, |_| {});
    }

    assert_eq!(desk.facts().via.as_deref(), Some("opencode"));
}

#[test]
fn a_client_that_reads_no_skills_still_counts_as_a_day_of_the_agent_at_work() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("claude-desktop"), 1, |_| {});
    desk.doc(&agent, Some("zed"), 2, 2, |_| {});

    let facts = desk.facts();

    assert_eq!(facts.agent_task_days, 1);
    assert_eq!(facts.agent_doc_days, 1);
}

#[test]
fn via_counts_what_is_older_than_the_windows_too() {
    let mut desk = Desk::new();
    let agent = desk.agent.clone();
    desk.task(&agent, Some("codex"), 200, |_| {});

    assert_eq!(desk.facts().via.as_deref(), Some("codex"));
}

#[test]
fn papers_leave_out_pages_and_archived_documents() {
    let mut desk = Desk::new();
    let by = desk.person.clone();
    let first = desk.doc(&by, None, 5, 5, |_| {});
    desk.doc(&by, None, 5, 5, |_| {});
    desk.doc(&by, None, 5, 5, move |d| d.page_of = Some(first));
    let gone = desk.doc(&by, None, 5, 5, |_| {});
    desk.apply(&by, None, Op::DocArchive { id: gone });

    assert_eq!(desk.state.docs.len(), 4);
    assert_eq!(desk.facts().papers, 2);
}

#[test]
fn the_facts_leave_what_the_app_fills_in_for_the_app() {
    let mut desk = Desk::new();
    desk.agent_task(1);

    let facts = desk.facts();

    assert!(!facts.skills);
    assert!(!facts.quick_off);
    assert_eq!(facts.ideas, 0);
    assert!(!facts.ideas_by_agent);
}
