use std::cell::RefCell;
use std::collections::BTreeSet;

use serde_json::Value;
use tisty_core::api::documents::policy::asks::{self, Asking, Reach, Step};
use tisty_core::api::documents::policy::{self, Classes, Sight};
use tisty_core::model::{DocId, Kept};
use tisty_core::{DeviceId, Op, Paths, Pen, State, Store};

use crate::mcp::{Refused, hitch};

thread_local! {
    static SPENT_NOW: RefCell<BTreeSet<DocId>> = const { RefCell::new(BTreeSet::new()) };
    static UNSPENT: RefCell<Option<Refused>> = const { RefCell::new(None) };
}

// Each request starts with nothing spent, so a yes for once reaches only the call that spent it.
pub(in crate::mcp) fn afresh() {
    SPENT_NOW.with(|spent| spent.borrow_mut().clear());
    UNSPENT.with(|failed| failed.borrow_mut().take());
}

// Noted before the call's names are read, so a title already finds what a yes for once lets in.
pub(in crate::mcp) fn noted(paths: &Paths, name: &str, args: &Value) {
    if let Err(failed) = steps_written(paths, name, args) {
        UNSPENT.with(|unspent| *unspent.borrow_mut() = Some(failed));
    }
}

fn agent_here(paths: &Paths) -> Option<DeviceId> {
    tisty_core::Config::load_or_init(paths).ok()?.agent_id
}

pub(in crate::mcp) fn out_of_sight(paths: &Paths, state: &mut State, agent: Option<&DeviceId>) {
    let here = agent.cloned().or_else(|| agent_here(paths));
    SPENT_NOW.with(|spent| {
        policy::out_of_sight_for(&paths.docs(), state, here.as_ref(), &spent.borrow());
    });
}

pub(super) fn seen_here(paths: &Paths, state: &State, kept: &Kept, class: &str) -> bool {
    match policy::agents_see(state, class) {
        Sight::Shown => true,
        Sight::Hidden => false,
        Sight::Asks => {
            let book = asks::asked_for(state, kept.id);
            SPENT_NOW.with(|spent| spent.borrow().contains(&book))
                || agent_here(paths).is_some_and(|agent| {
                    asks::let_in(state, &agent, kept.id)
                        .is_some_and(|(_, reach)| reach == Reach::Always)
                })
        }
    }
}

fn asks_about(state: &State) -> bool {
    [policy::DOC, policy::IDEAS, policy::DIARY]
        .iter()
        .any(|class| policy::agents_see(state, class) == Sight::Asks)
}

// A title many documents share names none of them for sure, so it files no ask.
fn named<'a>(state: &'a State, which: &str) -> Option<&'a Kept> {
    let exact = state
        .docs
        .values()
        .find(|one| one.file == which || one.id.to_string() == which);
    let titled = || {
        let mut alike = state.docs.values().filter(|one| {
            one.title
                .as_deref()
                .is_some_and(|title| title.eq_ignore_ascii_case(which))
        });
        alike.next().filter(|_| alike.next().is_none())
    };
    exact.or_else(titled)
}

fn named_docs(args: &Value) -> Vec<&str> {
    crate::mcp::mistaken::NAMES_A_DOCUMENT
        .iter()
        .filter_map(|key| args.get(key))
        .flat_map(|one| match one {
            Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
            other => other.as_str().into_iter().collect::<Vec<_>>(),
        })
        .map(str::trim)
        .filter(|said| !said.is_empty())
        .collect()
}

// It never answers: a document an agent may only ask about reads as one that is not there, asked or not; only a spend it could not write refuses.
pub(super) fn asked(_paths: &Paths, _name: &str, _args: &Value) -> Result<Option<Value>, Refused> {
    match UNSPENT.with(|unspent| unspent.borrow_mut().take()) {
        Some(failed) => Err(failed),
        None => Ok(None),
    }
}

fn steps_written(paths: &Paths, name: &str, args: &Value) -> Result<(), Refused> {
    let named_here = named_docs(args);
    let Some(agent) = (!named_here.is_empty())
        .then(|| agent_here(paths))
        .flatten()
    else {
        return Ok(());
    };
    let state = tisty_core::cache::summarised(&paths.store(), paths.cache()).map_err(hitch)?;
    if !asks_about(&state) || !state.agents.contains(&agent) {
        return Ok(());
    }
    let classes = Classes::read(&paths.docs(), &state);
    let mut steps = Vec::new();
    for which in named_here {
        let Some(kept) = named(&state, which) else {
            continue;
        };
        let class = classes.of(kept);
        if policy::agents_see(&state, class) != Sight::Asks
            || super::kinds::refused_rewrite(name, args, class)
        {
            continue;
        }
        let book = asks::asked_for(&state, kept.id);
        match asks::let_in(&state, &agent, kept.id) {
            Some((id, Reach::Once)) => steps.push((id, Step::Spend, book)),
            Some((_, Reach::Always)) => {}
            None if asks::may_ask(&state, &agent, book) => {
                steps.push((ulid::Ulid::generate(), Step::Ask { doc: book }, book));
            }
            None => {}
        }
    }
    if steps.is_empty() {
        return Ok(());
    }
    let still = |fresh: &State, (id, step, book): &(ulid::Ulid, Step, DocId)| match step {
        Step::Spend => asks::let_in(fresh, &agent, *book) == Some((*id, Reach::Once)),
        _ => asks::may_ask(fresh, &agent, *book),
    };
    let ops = steps
        .iter()
        .map(|(id, d, _)| Op::DocAsk(Asking { id: *id, d: *d }))
        .collect();
    let spent_still = RefCell::new(BTreeSet::new());
    let written = Store::open(paths.store(), agent.clone())
        .map(|store| {
            store
                .signing_with(tisty_core::signing::mine(paths, &agent))
                .speaking_through(crate::mcp::jsonrpc::speaking_through())
        })
        .and_then(|mut store| {
            store.write_unless(ops, |held| {
                let fresh = State::replay(held);
                spent_still.borrow_mut().extend(
                    steps
                        .iter()
                        .filter(|one| one.1 == Step::Spend && still(&fresh, one))
                        .map(|one| one.2),
                );
                !steps.iter().any(|one| still(&fresh, one))
            })
        });
    let spent = spent_still.into_inner();
    let spends = steps.iter().any(|one| one.1 == Step::Spend);
    match written {
        Ok(Some(_)) => {
            SPENT_NOW.with(|now| now.borrow_mut().extend(spent));
            Ok(())
        }
        Err(e) if spends => Err(hitch(e)),
        _ => Ok(()),
    }
}
