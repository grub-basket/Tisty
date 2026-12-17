use std::collections::BTreeMap;

use crate::timed::{Measured, Unit};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Held {
    pub base: f64,
    #[serde(default)]
    pub margin: Option<f64>,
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
    pub verdict: Verdict,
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

    fn judged(&self, one: &Measured, base: f64, margin: f64) -> Line {
        let floor = self.floor(one.unit);
        let limit = (base * margin).max(base + floor);
        let verdict = match one.value {
            value if value > limit => Verdict::Over,
            value if value * margin < base && base - value > floor => Verdict::Lower,
            _ => Verdict::Within,
        };
        Line {
            name: one.name.clone(),
            unit: one.unit,
            value: Some(one.value),
            p95: one.p95,
            base: Some(base),
            limit: Some(limit),
            verdict,
        }
    }

    pub fn weigh(&self, measured: &[Measured], runner: &str) -> Vec<Line> {
        let timed = self.runners.get(runner);
        let mut lines: Vec<Line> = measured
            .iter()
            .map(|one| {
                if let Some(held) = self.held.get(&one.name) {
                    return self.judged(one, held.base, held.margin.unwrap_or(self.margin));
                }
                if let Some(base) = timed.and_then(|bases| bases.get(&one.name)) {
                    return self.judged(one, *base, self.margin);
                }
                Line {
                    name: one.name.clone(),
                    unit: one.unit,
                    value: Some(one.value),
                    p95: one.p95,
                    base: None,
                    limit: None,
                    verdict: Verdict::Told,
                }
            })
            .collect();
        let seen: std::collections::BTreeSet<&str> =
            measured.iter().map(|one| one.name.as_str()).collect();
        let expected = self
            .held
            .keys()
            .chain(timed.into_iter().flat_map(|bases| bases.keys()))
            .filter(|name| !seen.contains(name.as_str()));
        for name in expected {
            lines.push(Line {
                name: name.clone(),
                unit: Unit::Ms,
                value: None,
                p95: None,
                base: None,
                limit: None,
                verdict: Verdict::Unmeasured,
            });
        }
        lines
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

pub fn summary(lines: &[Line], runner: &str) -> String {
    let mut out = format!(
        "### What a tick, a snapshot, a page and a sync round cost\n\nRunner `{runner}`: times are the median of the rounds, ratios divide the fastest rounds; held lines fail past their limit.\n\n| Measure | Median | p95 | Base | Limit | |\n| :-- | --: | --: | --: | --: | :-- |\n"
    );
    for one in lines {
        let mark = match one.verdict {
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
