//! Reruns one saved run with recording on and writes a page to inspect it: each day of a
//! chosen span, and each person in it. The page is a single file that needs no server.
//!
//! A run is repeatable, so nothing detailed is stored until asked for. Recording only reads
//! the world, and the rerun is checked against the saved indicators, so a page is never
//! made of a run that differs from the one asked about.

use crate::experiment::{City, Condition, Experiment};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const PAGE: &str = include_str!("inspector.html");
const YEAR: u32 = 365;
/// Ties and bonds change slowly and are many, so they are kept once a week.
const LINKS_EVERY: u32 = 7;

fn read(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether two sets of figures agree, allowing for the last digit lost in writing them.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(f64::NAN), y.as_f64().unwrap_or(f64::NAN));
            (x - y).abs() <= 1e-9 * x.abs().max(y.abs())
        }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

/// Years count from the start; without them the last year of the run is recorded. `people`
/// limits the record to those ids.
pub fn write(run_file: &str, years: Option<(f64, f64)>, people: &[usize]) -> Result<PathBuf, String> {
    let run_file = std::fs::canonicalize(run_file).map_err(|e| format!("{run_file}: {e}"))?;
    let saved = read(&run_file)?;
    let folder = run_file.parent().and_then(Path::parent).ok_or("a run file sits in the 'runs' folder of a results folder")?;
    let results = read(&folder.join("results.json"))?;
    let ex: Experiment = serde_json::from_value(results["experiment"].clone()).map_err(|e| format!("experiment: {e}"))?;
    let city: City = serde_json::from_value(results["city"].clone()).map_err(|e| format!("city: {e}"))?;
    let condition: Condition = serde_json::from_value(saved["variables"].clone()).map_err(|e| format!("variables: {e}"))?;
    let seed = saved["seed"].as_u64().ok_or("the run has no seed")?;
    let last = saved["end"]["day"].as_u64().ok_or("the run has no end")? as u32;

    let (from, to) = match years {
        Some((a, b)) => ((a.max(0.0) * YEAR as f64) as u32, (b.max(0.0) * YEAR as f64) as u32),
        None => (last.saturating_sub(YEAR), last),
    };
    let to = to.min(last);
    if from >= to {
        return Err(format!("nothing to record: the run ends in year {:.1}", last as f64 / YEAR as f64));
    }

    let mut days = Vec::new();
    let run = ex.run_watched(&city, &condition, seed, false, &mut |world| {
        // The world has moved on to the next day; this is what happened on the one before.
        let day = world.day - 1;
        if day >= from && day < to {
            days.push(world.snapshot(people, (day - from) % LINKS_EVERY == 0));
        }
    })?;
    let now = serde_json::to_value(&run.indicators).map_err(|e| e.to_string())?;
    if !same(&now, &saved["indicators"]) {
        return Err("the rerun differs from the saved run: build the code the results were made with".into());
    }

    let data = json!({
        "experiment": ex.name, "run_id": saved["run_id"], "seed": seed, "variables": condition,
        "end": run.end, "from": from, "people": run.people, "days": days,
    });
    // Nothing in the data may end the script element early.
    let text = data.to_string().replace('<', "\\u003c");
    let name = format!("trace_{}_days{from}-{to}.html", saved["run_id"].as_str().unwrap_or("run"));
    let path = folder.join(name);
    std::fs::write(&path, PAGE.replacen("/*DATA*/", &text, 1)).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}
