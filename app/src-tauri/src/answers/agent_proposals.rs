use tisty_core::api::mcp::hook_meter::Signal;
use tisty_core::api::syncing::agents::{Card, Kind, Ledger, Unfit, proposable};
use tisty_core::event::{Op, Proposal as Settled};

use super::agents_sync::{Line, compared};
use super::hook_signals;
use crate::{Answer, Refusal, Session};
use tisty_core::api::documents::docs;
use tisty_core::api::syncing::agents;

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    print: String,
    via: Option<String>,
    at: String,
    stale: bool,
    unfit: Option<&'static str>,
    lines: Vec<Line>,
    /// On a hook, what the lines are compared against: the script registered here, or the approved text.
    against: Option<&'static str>,
    /// On a hook, the script signals the proposal adds over what it is compared against; never a clean bill.
    signals: Vec<Signal>,
    /// On a hook whose trigger the proposal changes: when it ran and when it would run.
    retimed: Option<(String, String)>,
}

fn id_of(session: &Session, file: &str) -> Option<tisty_core::model::DocId> {
    session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .map(|one| one.id)
}

pub(crate) fn proposal_of(session: &Session, file: &str, approved: &str) -> Option<Proposal> {
    let waiting = session.state.proposals.get(&id_of(session, file)?)?;
    let print = docs::print_of_text(approved);
    let (lines, against, signals) = match is_hook(approved) {
        true => hook_read(session, file, approved, &waiting.body),
        false => (
            compared(approved.as_bytes(), waiting.body.as_bytes()),
            None,
            Vec::new(),
        ),
    };
    Some(Proposal {
        print: waiting.print.clone(),
        via: waiting.via.clone(),
        at: waiting.at.to_string(),
        stale: waiting.base.as_ref().is_some_and(|base| *base != print),
        unfit: fits(approved, &waiting.body).err(),
        lines,
        against,
        signals,
        retimed: retimed(approved, &waiting.body),
    })
}

fn retimed(approved: &str, proposed: &str) -> Option<(String, String)> {
    let trigger = |body: &str| Card::of(body)?.trigger.map(|one| one.lines());
    let (was, now) = (trigger(approved)?, trigger(proposed)?);
    (was != now).then_some((was, now))
}

fn is_hook(body: &str) -> bool {
    Card::of(body).is_some_and(|card| card.kind == Kind::Hook)
}

// What runs here is the bytes of this computer's yes, so a hook's proposal is read against them when they are kept.
fn registered_here(session: &Session, file: &str) -> Option<Vec<u8>> {
    let ledger = Ledger::open(session.paths.data(), &super::agents_sync::here());
    let yes = ledger.hook_yes(file)?;
    agents::script_kept(&ledger.scripts(session.paths.data()), yes)
}

type HookRead = (Vec<Line>, Option<&'static str>, Vec<Signal>);

fn hook_read(session: &Session, file: &str, approved: &str, proposed: &str) -> HookRead {
    let script = agents::rendered(proposed).ok();
    if let (Some(registered), Some(script)) = (registered_here(session, file), script.as_deref()) {
        let signals = hook_signals::added(&registered, script);
        return (compared(&registered, script), Some("registered"), signals);
    }
    // An approved text with no script to read counts as empty, so all the proposal brings reads as added.
    let before = agents::rendered(approved).unwrap_or_default();
    let signals = script.map_or_else(Vec::new, |after| hook_signals::added(&before, &after));
    (
        compared(approved.as_bytes(), proposed.as_bytes()),
        Some("approved"),
        signals,
    )
}

// What the person approves is the proposal the card showed, over the text it showed it against.
pub(crate) fn approve(session: &mut Session, file: &str, print: &str, over: &str) -> Answer<()> {
    let id = id_of(session, file).ok_or_else(|| Refusal::of("agentNoCard"))?;
    let body = waiting(session, id, print)?.body.clone();
    let now = docs::read(&session.paths.docs(), file)
        .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
    if docs::print_of_text(&now) != over {
        return Err(Refusal::of("agentDocChanged"));
    }
    // Lines the comparison shows as approved must be so, or approving would take them in unread.
    if session
        .state
        .docs
        .get(&id)
        .and_then(|one| one.agreed.as_deref())
        != Some(over)
    {
        return Err(Refusal::of("agentProposalOverUnagreed"));
    }
    fits(&now, &body).map_err(Refusal::of)?;
    super::papers::written_by_hand(
        session,
        file.to_string(),
        body.clone(),
        None,
        Some(over.to_string()),
    )?;
    let hand = crate::signing(&session.state);
    session.retell_written(file, &body, hand);
    settle(session, id, print, true)
}

// One reading for the card's warning and the refusal, or an old proposal takes back an old `agent:` line.
fn fits(now: &str, proposal: &str) -> Result<(), &'static str> {
    match proposable(now, proposal) {
        Ok(()) => Ok(()),
        Err(Unfit::NoCard | Unfit::Retargeted) => Err("agentProposalRetargeted"),
        Err(_) => Err("agentProposalUnfit"),
    }
}

pub(crate) fn discard(session: &mut Session, file: &str, print: &str) -> Answer<()> {
    let id = id_of(session, file).ok_or_else(|| Refusal::of("agentNoCard"))?;
    waiting(session, id, print)?;
    settle(session, id, print, false)
}

fn waiting<'a>(
    session: &'a Session,
    id: tisty_core::model::DocId,
    print: &str,
) -> Answer<&'a tisty_core::model::Proposed> {
    session
        .state
        .proposals
        .get(&id)
        .filter(|one| one.print == print)
        .ok_or_else(|| Refusal::of("agentProposalChanged"))
}

fn settle(
    session: &mut Session,
    id: tisty_core::model::DocId,
    print: &str,
    taken: bool,
) -> Answer<()> {
    session
        .commit(Op::DocProposal {
            id,
            d: Settled {
                body: None,
                base: None,
                settles: Some(print.to_string()),
                taken,
            },
        })
        .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))
}
