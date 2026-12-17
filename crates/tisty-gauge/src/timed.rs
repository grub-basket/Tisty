use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Ms,
    Bytes,
    Count,
    Ratio,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Measured {
    pub name: String,
    pub unit: Unit,
    pub value: f64,
    pub p95: Option<f64>,
    #[serde(skip)]
    pub least: Option<f64>,
    pub rounds: usize,
}

impl Measured {
    pub fn once(name: impl Into<String>, unit: Unit, value: f64) -> Self {
        Self {
            name: name.into(),
            unit,
            value,
            p95: None,
            least: None,
            rounds: 1,
        }
    }

    pub fn of_times(name: impl Into<String>, times: &[Duration]) -> Self {
        let mut ms: Vec<f64> = times
            .iter()
            .map(|one| one.as_secs_f64() * 1_000.0)
            .collect();
        ms.sort_by(f64::total_cmp);
        Self {
            name: name.into(),
            unit: Unit::Ms,
            value: middle(&ms),
            p95: Some(p95(&ms)),
            least: ms.first().copied(),
            rounds: ms.len(),
        }
    }
}

pub fn middle(sorted: &[f64]) -> f64 {
    match sorted.len() {
        0 => f64::NAN,
        n if n % 2 == 1 => sorted[n / 2],
        n => (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0,
    }
}

pub fn p95(sorted: &[f64]) -> f64 {
    match sorted.len() {
        0 => f64::NAN,
        n => sorted[(n * 95).div_ceil(100).max(1) - 1],
    }
}

pub fn timed<T>(work: impl FnOnce() -> T) -> (Duration, T) {
    let began = Instant::now();
    let out = work();
    (began.elapsed(), out)
}

pub fn ratio(name: impl Into<String>, over: &Measured, under: &Measured) -> Measured {
    let (over, under) = match (over.least, under.least) {
        (Some(over), Some(under)) => (over, under),
        _ => (over.value, under.value),
    };
    Measured::once(name, Unit::Ratio, over / under.max(0.001))
}

#[cfg(test)]
#[path = "timed_test.rs"]
mod tests;
