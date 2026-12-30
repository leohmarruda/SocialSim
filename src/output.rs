//! Runs a whole experiment and writes its folder: results.json and one file per run.
//! results.json and report.html are rewritten after every condition, with "complete" false
//! until the end.

use crate::experiment::{City, Condition, Experiment, Run};
use crate::report;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Across the runs still going on each recorded day.
#[derive(Serialize, Default)]
struct Summary {
    mean: Vec<f64>,
    sd: Vec<f64>,
    min: Vec<f64>,
    max: Vec<f64>,
}

fn summarise(runs: &[Run], every: u32, last: u32) -> (Vec<u32>, Vec<usize>, BTreeMap<String, Summary>) {
    // Days on the common grid; the odd day on which one run stopped early is left out.
    let longest = runs.iter().max_by_key(|r| r.end.day).expect("at least one run");
    let day: Vec<u32> = longest.day.iter().copied().filter(|&d| d % every == 0 || d == last).collect();
    let mut n = Vec::new();
    let mut out: BTreeMap<String, Summary> = BTreeMap::new();
    for (t, &d) in day.iter().enumerate() {
        let going: Vec<&Run> = runs.iter().filter(|r| r.day.get(t) == Some(&d)).collect();
        n.push(going.len());
        for name in longest.indicators.keys() {
            let x: Vec<f64> = going.iter().map(|r| r.indicators[name][t]).collect();
            let mean = x.iter().sum::<f64>() / x.len() as f64;
            let s = out.entry(name.clone()).or_default();
            s.mean.push(mean);
            s.sd.push((x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / x.len() as f64).sqrt());
            s.min.push(x.iter().copied().fold(f64::INFINITY, f64::min));
            s.max.push(x.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        }
    }
    (day, n, out)
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Seconds since 1970 as 2026-12-29T020000Z.
fn stamp(secs: u64) -> String {
    let (days, rest) = ((secs / 86400) as i64, secs % 86400);
    // Civil date from a day count (Howard Hinnant's algorithm).
    let z = days + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02}T{:02}{:02}{:02}Z", rest / 3600, rest / 60 % 60, rest % 60)
}

/// A folder no earlier execution has used.
fn new_folder(parent: &Path, name: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(parent)?;
    for n in 1.. {
        let path = parent.join(if n == 1 { name.to_string() } else { format!("{name}-{n}") });
        match std::fs::create_dir(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            done => return done.map(|_| path),
        }
    }
    unreachable!()
}

fn write(path: &Path, value: &Value) -> Result<(), String> {
    std::fs::write(path, value.to_string()).map_err(|e| format!("{}: {e}", path.display()))
}

/// All replications of one condition, in seed order, one thread per core.
fn replicate(ex: &Experiment, city: &City, condition: &Condition) -> Result<Vec<Run>, String> {
    let next = AtomicU64::new(0);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut done: Vec<(u64, Result<Run, String>)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..cores)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let r = next.fetch_add(1, Ordering::Relaxed);
                        if r >= ex.replications {
                            return mine;
                        }
                        mine.push((r, ex.run(city, condition, ex.seed + r, false)));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().expect("a run panicked")).collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// A rough figure for how long an experiment will take, in seconds, from a small sample:
///
///     time = runs in all x mean time of a sampled run / cores
///
/// The sample is spread over the conditions and runs on all cores at once, so sharing the
/// machine is counted. Writing the files is not, and a machine busy with something else
/// gives a different figure.
pub fn estimate(ex: &Experiment, city: &City) -> Result<(f64, usize, usize), String> {
    let all = ex.conditions();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let total = all.len() * ex.replications as usize;
    let sample = (4 * cores).min(total);
    let next = AtomicU64::new(0);
    let seconds: Result<Vec<f64>, String> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..cores)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i as usize >= sample {
                            return mine;
                        }
                        // Golden-ratio steps, so that no variable is sampled at one value only.
                        let c = ((i as f64 * 0.618_033_988_749_895).fract() * all.len() as f64) as usize;
                        mine.push(ex.run(city, &all[c], ex.seed + i % ex.replications, false).map(|r| r.seconds));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().expect("a run panicked")).collect()
    });
    let seconds = seconds?;
    let mean = seconds.iter().sum::<f64>() / sample.max(1) as f64;
    Ok((total as f64 * mean / cores as f64, total, sample))
}

pub fn execute(file: &str, ex: &Experiment, city: &City, out: &str) -> Result<PathBuf, String> {
    let io = |e: std::io::Error| e.to_string();
    let now = stamp(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs());
    let code = json!({
        "commit": git(&["rev-parse", "HEAD"]),
        "uncommitted_changes": git(&["status", "--porcelain"]).map(|s| !s.is_empty()),
    });
    let folder = new_folder(&Path::new(out).join(&ex.name), &now).map_err(io)?;
    std::fs::create_dir(folder.join("runs")).map_err(io)?;

    let mut conditions = Vec::new();
    let all = ex.conditions();
    for (c, condition) in all.iter().enumerate() {
        let settings = ex.settings(condition);
        let done = replicate(ex, city, condition)?;
        let mut runs = Vec::new();
        let mut ended: BTreeMap<&str, u64> = BTreeMap::new();
        let mut why: BTreeMap<String, u64> = BTreeMap::new(); // extinct runs, by the domains' notes
        for (r, run) in done.into_iter().enumerate() {
            // The same seeds in every condition.
            let seed = ex.seed + r as u64;
            *ended.entry(run.end.reason).or_default() += 1;
            if run.end.reason == "extinct" {
                *why.entry(run.end.notes.join(" + ")).or_default() += 1;
            }
            let run_id = format!("c{:02}_r{:03}", c + 1, r + 1);
            write(
                &folder.join("runs").join(format!("{run_id}.json")),
                &json!({
                    "run_id": run_id, "experiment": ex.name, "variables": condition, "seed": seed,
                    "parameters": settings, "end": run.end, "day": run.day, "indicators": run.indicators, "people": run.people,
                }),
            )?;
            runs.push(run);
        }
        let (day, n, indicators) = summarise(&runs, ex.every_days(), ex.last_day());
        print!("[{}/{}] ", c + 1, all.len());
        print_condition(condition, &ended, &why, &n, &indicators);
        conditions.push(json!({
            "id": format!("c{:02}", c + 1), "variables": condition, "ended": ended, "why_extinct": why,
            "wiring": runs.first().map(|r| &r.wiring), "day": day, "runs_going": n, "indicators": indicators,
        }));
        let results = json!({
            "experiment_file": file, "created": now, "code": code, "complete": c + 1 == all.len(),
            "experiment": ex, "city": city, "evidence": ex.evidence(), "conditions": conditions,
        });
        write(&folder.join("results.json"), &results)?;
        report::write(&folder, &results)?;
    }
    Ok(folder)
}

fn print_condition(
    c: &Condition,
    ended: &BTreeMap<&str, u64>,
    why: &BTreeMap<String, u64>,
    n: &[usize],
    x: &BTreeMap<String, Summary>,
) {
    let vars: Vec<String> = c.iter().map(|(k, v)| format!("{k}={v}")).collect();
    println!("{}  ended: {ended:?}", vars.join(" "));
    println!("  why extinct: {why:?}");
    print!("  last recorded day, {} runs:", n.last().unwrap_or(&0));
    for (name, s) in x {
        print!("  {name}={:.3}", s.mean.last().unwrap_or(&0.0));
    }
    println!();
}
