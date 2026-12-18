use std::collections::{BTreeMap, BTreeSet};

use tisty_core::api::syncing::agents::{self, Card, Gate, Kind};

pub const LEVELS: [&str; 2] = ["codex", "dsh"];
pub const LEVEL: &str = LEVELS[0];

pub fn shared(card: &Card) -> bool {
    card.kind == Kind::Skill && LEVELS.contains(&card.level.as_str())
}

pub fn address_of(level: &str, kind: Kind, name: &str) -> String {
    let level = match kind == Kind::Skill && LEVELS.contains(&level) {
        true => LEVEL,
        false => level,
    };
    format!("{level}/{}/{name}", kind.word())
}

pub fn address(card: &Card) -> String {
    address_of(&card.level, card.kind, &card.name)
}

type Files = BTreeSet<(String, String, Vec<u8>)>;

#[derive(Default)]
struct Side {
    files: Files,
    docs: Vec<String>,
}

#[derive(Default)]
struct Twins {
    sides: BTreeMap<String, Side>,
    unreadable: bool,
}

fn marks(card: &Card) -> String {
    format!("{:?}/{}/{}", card.endings, card.bom, card.open_end)
}

pub fn twins(gate: &Gate) -> Vec<BTreeSet<String>> {
    let mut groups: BTreeMap<(Option<String>, String), Twins> = BTreeMap::new();
    let pieces = gate
        .admitted()
        .iter()
        .filter(|one| shared(one.card()) && !agents::builtin(one.file()));
    for piece in pieces {
        let card = piece.card();
        let group = (
            card.computer.as_ref().map(|one| one.0.clone()),
            agents::skill_of(&card.name).to_lowercase(),
        );
        let twins = groups.entry(group).or_default();
        let side = twins.sides.entry(card.level.clone()).or_default();
        side.docs.push(piece.file().to_string());
        match agents::rendered(piece.body()) {
            Ok(bytes) => {
                side.files.insert((card.name.clone(), marks(card), bytes));
            }
            Err(_) => twins.unreadable = true,
        }
    }
    groups
        .into_values()
        .filter(|twins| !twins.unreadable && twins.sides.len() == LEVELS.len())
        .filter(|twins| {
            let mut all = twins.sides.values().map(|side| &side.files);
            all.next()
                .is_some_and(|first| all.all(|other| other == first))
        })
        .map(|twins| {
            twins
                .sides
                .into_values()
                .flat_map(|side| side.docs)
                .collect()
        })
        .collect()
}

pub fn alike(gate: &Gate) -> BTreeSet<String> {
    twins(gate).into_iter().flatten().collect()
}

pub fn twins_of(gate: &Gate, file: &str) -> BTreeSet<String> {
    let Some(name) = gate.card_here(file).map(|card| card.name.to_lowercase()) else {
        return BTreeSet::new();
    };
    twins(gate)
        .into_iter()
        .find(|group| group.contains(file))
        .unwrap_or_default()
        .into_iter()
        .filter(|one| {
            gate.card_here(one)
                .is_some_and(|card| card.name.to_lowercase() == name)
        })
        .collect()
}

#[cfg(test)]
#[path = "shared_skills_test.rs"]
mod tests;
