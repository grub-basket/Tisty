use std::path::PathBuf;
use std::process::ExitCode;

use tisty_gauge::budget::{self, Budgets};
use tisty_gauge::run::{self, Asked};
use tisty_gauge::sow::{Sowing, sow};
use tisty_gauge::timed::Measured;

struct Args(Vec<String>);

impl Args {
    fn has(&self, flag: &str) -> bool {
        self.0.iter().any(|one| one == flag)
    }

    fn value(&self, flag: &str) -> Option<String> {
        self.0
            .iter()
            .position(|one| one == flag)
            .and_then(|at| self.0.get(at + 1))
            .cloned()
    }

    fn number(&self, flag: &str, or: usize) -> usize {
        self.value(flag)
            .and_then(|one| one.parse().ok())
            .unwrap_or(or)
    }

    fn asked(&self) -> Asked {
        Asked {
            rounds: self.number("--rounds", 15),
            sync: !self.has("--no-sync"),
            small: self.number("--small", 100),
            large: self.number("--large", 1_000),
            attachments: self.has("--with-attachments"),
        }
    }
}

const USE: &str = "tisty-gauge run [--rounds N] [--no-sync] [--budgets FILE] [--runner NAME] [--json FILE] [--summary FILE] [--measure]
tisty-gauge profile --data DIR --config DIR [--rounds N] [--no-sync] [--with-attachments] [--json FILE]
tisty-gauge sow --into DIR [--open N]
tisty-gauge photo --into FILE [--open N]";

fn main() -> ExitCode {
    let args = Args(std::env::args().skip(1).collect());
    let done = match args.0.first().map(String::as_str) {
        Some("run") => measured(&args),
        Some("profile") => profiled(&args),
        Some("sow") => sown(&args),
        Some("photo") => photographed(&args),
        _ => Err(USE.to_string()),
    };
    match done {
        Ok(code) => code,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn written(args: &Args, measured: &[Measured]) -> Result<(), String> {
    if let Some(at) = args.value("--json") {
        let json = serde_json::to_string_pretty(measured).map_err(|e| e.to_string())?;
        std::fs::write(at, json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn printed(measured: &[Measured]) {
    for one in measured {
        let p95 = one.p95.map_or(String::new(), |p| format!("  p95 {p:.2}"));
        println!("{:<72} {:>12.2} {:?}{p95}", one.name, one.value, one.unit);
    }
}

fn measured(args: &Args) -> Result<ExitCode, String> {
    let measured = run::synthetic(args.asked()).map_err(|e| e.to_string())?;
    written(args, &measured)?;
    let runner = args
        .value("--runner")
        .or_else(|| std::env::var("ImageOS").ok())
        .unwrap_or_else(|| std::env::consts::OS.to_string());
    let Some(file) = args.value("--budgets") else {
        printed(&measured);
        return Ok(ExitCode::SUCCESS);
    };
    let budgets: Budgets =
        serde_json::from_str(&std::fs::read_to_string(&file).map_err(|e| e.to_string())?)
            .map_err(|e| format!("{file}: {e}"))?;
    let weighed = budgets.weigh(&measured, &runner);
    let summary = budget::summary(&weighed, &runner);
    println!("{summary}");
    if let Some(at) = args.value("--summary") {
        let mut was = std::fs::read_to_string(&at).unwrap_or_default();
        was.push_str(&summary);
        std::fs::write(&at, was).map_err(|e| e.to_string())?;
    }
    let base =
        serde_json::to_string_pretty(&budgets.base_for(&measured)).map_err(|e| e.to_string())?;
    println!("the times for runners.{runner} in {file}, measured here:\n{base}");
    let failed = budget::failed(&weighed.lines);
    if failed.is_empty() || args.has("--measure") {
        return Ok(ExitCode::SUCCESS);
    }
    for one in failed {
        eprintln!(
            "over budget: {} ({:?} against a limit of {:?})",
            one.name, one.value, one.limit
        );
    }
    Ok(ExitCode::FAILURE)
}

fn profiled(args: &Args) -> Result<ExitCode, String> {
    let data = PathBuf::from(args.value("--data").ok_or(USE)?);
    let config = PathBuf::from(args.value("--config").ok_or(USE)?);
    let measured = run::profile(&data, &config, args.asked())?;
    written(args, &measured)?;
    printed(&measured);
    Ok(ExitCode::SUCCESS)
}

fn sown(args: &Args) -> Result<ExitCode, String> {
    let into = PathBuf::from(args.value("--into").ok_or(USE)?);
    let open = args.number("--open", 1_000);
    let made = sow(&into, &Sowing::of(open), jiff::ZonedDateTime::now().date())
        .map_err(|e| e.to_string())?;
    println!(
        "sowed {} open tasks ({} by an agent) under {}",
        made.person_open.len() + made.agent_open.len(),
        made.agent_open.len(),
        into.display()
    );
    Ok(ExitCode::SUCCESS)
}

fn photographed(args: &Args) -> Result<ExitCode, String> {
    let into = PathBuf::from(args.value("--into").ok_or(USE)?);
    let room = tempfile::tempdir().map_err(|e| e.to_string())?;
    let made = sow(
        room.path(),
        &Sowing::of(args.number("--open", 1_000)),
        jiff::ZonedDateTime::now().date(),
    )
    .map_err(|e| e.to_string())?;
    let mut desk = tisty_gauge::commands::ledger(&made.paths).map_err(|e| e.to_string())?;
    let photo =
        tisty_gauge::commands::photographed(&mut desk, made.today).map_err(|e| e.to_string())?;
    std::fs::write(&into, photo.json).map_err(|e| e.to_string())?;
    println!(
        "a snapshot of {} tasks, {} bytes, in {}",
        photo.tasks,
        photo.bytes,
        into.display()
    );
    Ok(ExitCode::SUCCESS)
}
