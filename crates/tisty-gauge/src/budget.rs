use std::collections::BTreeMap;

use crate::timed::{Measured, Unit, middle};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Held {
    pub base: f64,
    #[serde(default)]
    pub margin: Option<f64>,
    #[serde(default)]
    pub why: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Pace {
    pub lines: Vec<String>,
    pub most: f64,
    #[serde(default)]
    pub why: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Budgets {
    pub margin: f64,
    pub floors: BTreeMap<String, f64>,
    pub held: BTreeMap<String, Held>,
    #[serde(default)]
    pub runners: BTreeMap<String, BTreeMap<String, f64>>,
    #[serde(default)]
    pub pace: Option<Pace>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Within,
    Over,
    Lower,
    Told,
    Unmeasured,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub name: String,
    pub unit: Unit,
    pub value: Option<f64>,
    pub p95: Option<f64>,
    pub base: Option<f64>,
    pub limit: Option<f64>,
    pub paced: bool,
    pub verdict: Verdict,
}

#[derive(Debug, Clone)]
pub struct Weighed {
    pub lines: Vec<Line>,
    pub pace: f64,
    pub measured_pace: Option<f64>,
}

fn unit_key(unit: Unit) -> &'static str {
    match unit {
        Unit::Ms => "ms",
        Unit::Bytes => "bytes",
        Unit::Count => "count",
        Unit::Ratio => "ratio",
    }
}

impl Budgets {
    fn floor(&self, unit: Unit) -> f64 {
        self.floors.get(unit_key(unit)).copied().unwrap_or(0.0)
    }

    fn judged(&self, one: &Measured, base: f64, margin: f64, pace: f64) -> Line {
        let floor = self.floor(one.unit);
        let paced = base * pace;
        let limit = (paced * margin).max(paced + floor);
        let verdict = match one.value {
            value if value > limit => Verdict::Over,
            value if value * margin < paced && paced - value > floor => Verdict::Lower,
            _ => Verdict::Within,
        };
        let unpaced = (base * margin).max(base + floor);
        Line {
            name: one.name.clone(),
            unit: one.unit,
            value: Some(one.value),
            p95: one.p95,
            base: Some(base),
            limit: Some(limit),
            paced: verdict == Verdict::Within && one.value > unpaced,
            verdict,
        }
    }

    pub fn pace_of(&self, measured: &[Measured], runner: &str) -> Option<f64> {
        let pace = self.pace.as_ref()?;
        let bases = self.runners.get(runner)?;
        let mut against: Vec<f64> = pace
            .lines
            .iter()
            .filter_map(|name| {
                let base = *bases.get(name)?;
                let one = measured
                    .iter()
                    .find(|one| &one.name == name && one.unit == Unit::Ms)?;
                (base > 0.0 && one.value.is_finite()).then(|| one.value / base)
            })
            .collect();
        if against.is_empty() {
            return None;
        }
        against.sort_by(f64::total_cmp);
        Some(middle(&against))
    }

    pub fn weigh(&self, measured: &[Measured], runner: &str) -> Weighed {
        let timed = self.runners.get(runner);
        let measured_pace = self.pace_of(measured, runner);
        let most = self.pace.as_ref().map_or(1.0, |pace| pace.most.max(1.0));
        let pace = measured_pace.map_or(1.0, |found| found.clamp(1.0, most));
        let mut lines: Vec<Line> = measured
            .iter()
            .map(|one| {
                if let Some(held) = self.held.get(&one.name) {
                    return self.judged(one, held.base, held.margin.unwrap_or(self.margin), 1.0);
                }
                if let Some(base) = timed.and_then(|bases| bases.get(&one.name)) {
                    let by = if one.unit == Unit::Ms { pace } else { 1.0 };
                    return self.judged(one, *base, self.margin, by);
                }
                Line {
                    name: one.name.clone(),
                    unit: one.unit,
                    value: Some(one.value),
                    p95: one.p95,
                    base: None,
                    limit: None,
                    paced: false,
                    verdict: Verdict::Told,
                }
            })
            .collect();
        let seen: std::collections::BTreeSet<&str> =
            measured.iter().map(|one| one.name.as_str()).collect();
        let unbased = timed.into_iter().flat_map(|bases| {
            self.pace
                .iter()
                .flat_map(|pace| pace.lines.iter())
                .filter(|name| !bases.contains_key(name.as_str()))
        });
        let expected = self
            .held
            .keys()
            .chain(timed.into_iter().flat_map(|bases| bases.keys()))
            .filter(|name| !seen.contains(name.as_str()))
            .chain(unbased);
        for name in expected {
            lines.push(Line {
                name: name.clone(),
                unit: Unit::Ms,
                value: None,
                p95: None,
                base: None,
                limit: None,
                paced: false,
                verdict: Verdict::Unmeasured,
            });
        }
        Weighed {
            lines,
            pace,
            measured_pace,
        }
    }

    pub fn base_for(&self, measured: &[Measured]) -> BTreeMap<String, f64> {
        measured
            .iter()
            .filter(|one| match one.unit {
                Unit::Ms => one.rounds > 1,
                Unit::Ratio => !self.held.contains_key(&one.name),
                Unit::Bytes | Unit::Count => false,
            })
            .map(|one| (one.name.clone(), (one.value * 100.0).round() / 100.0))
            .collect()
    }
}

pub fn failed(lines: &[Line]) -> Vec<&Line> {
    lines
        .iter()
        .filter(|one| matches!(one.verdict, Verdict::Over | Verdict::Unmeasured))
        .collect()
}

fn shown(value: Option<f64>, unit: Unit) -> String {
    match value {
        None => "—".into(),
        Some(value) => match unit {
            Unit::Ms => format!("{value:.2} ms"),
            Unit::Bytes => format!("{:.0} KB", value / 1024.0),
            Unit::Count => format!("{value:.0}"),
            Unit::Ratio => format!("{value:.2}×"),
        },
    }
}

fn paced_by(weighed: &Weighed) -> String {
    match weighed.measured_pace {
        None => "No reference line was measured, so the runner's times are held to their bases as they are.".into(),
        Some(found) if weighed.pace > 1.0 => format!(
            "This runner ran the reference lines at {found:.2}× their bases, so each time with a runner base is held to its base and limit times {:.2}.",
            weighed.pace
        ),
        Some(found) => format!(
            "This runner ran the reference lines at {found:.2}× their bases, so the runner's times are held to their bases as they are."
        ),
    }
}

pub fn summary(weighed: &Weighed, runner: &str) -> String {
    let mut out = format!(
        "### What a tick, a snapshot, a page and a sync round cost\n\nRunner `{runner}`: times are the median of the rounds, ratios divide the fastest rounds; held lines fail past their limit. {}\n\n| Measure | Median | p95 | Base | Limit | |\n| :-- | --: | --: | --: | --: | :-- |\n",
        paced_by(weighed)
    );
    for one in &weighed.lines {
        let mark = match one.verdict {
            Verdict::Within if one.paced => "ok at this runner's pace",
            Verdict::Within => "ok",
            Verdict::Over => "**over**",
            Verdict::Lower => "lower: the base can come down",
            Verdict::Told => "told",
            Verdict::Unmeasured => "**not measured**",
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {mark} |\n",
            one.name,
            shown(one.value, one.unit),
            shown(one.p95, one.unit),
            shown(one.base, one.unit),
            shown(one.limit, one.unit),
        ));
    }
    out
}

#[cfg(test)]
#[path = "budget_test.rs"]
mod tests;
