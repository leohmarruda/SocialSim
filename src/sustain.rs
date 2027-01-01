//! The sustainability test of spec.md, applied to a results folder after the fact. A run
//! passes if all four hold:
//!
//! - people survive: never extinct, and the mean population over the last 10 years is at
//!   least 80% of the starting one;
//! - people renew themselves: births are at least 90% of deaths over the last 20 years;
//! - people eat: in every year at least 90% of the meals needed are eaten, and under 5% of
//!   person-days have less than half a meal;
//! - the food lasts: for every food stock that regrows (fish, wild food), in the last 20
//!   years it never falls to 30% of what the untouched lake or land holds, and is not
//!   falling: the mean of the last 10 years is at least 75% of the mean of the 10 before.
//!
//! A condition is sustainable if at least 90% of its runs pass. An extinct run is judged on
//! the years it had; it fails the first two in any case.
//!
//! The run must record yearly: population, births, deaths, food_eaten, meals_needed,
//! days_under_half and, for each such food stock, the stock left.

use crate::domains::ecology;
use crate::files::read_json;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;

const YEAR: u64 = 365;
const PEOPLE_KEPT: f64 = 0.8;
const BIRTHS_PER_DEATH: f64 = 0.9;
const EATEN_LEAST: f64 = 0.9;
const UNDER_HALF_MOST: f64 = 0.05;
const STOCK_LEAST: f64 = 0.3;
const NOT_FALLING: f64 = 0.75;
const RUNS_PASSING: f64 = 0.9;

pub const NAMES: [&str; 4] = ["survive", "renew", "eat", "resource"];

/// The yearly series of one run.
struct Series<'a> {
    day: &'a [u64],
    population: Vec<f64>,
    births: Vec<f64>,
    deaths: Vec<f64>,
    eaten: Vec<f64>,
    needed: Vec<f64>,
    under_half: Vec<f64>,
    /// Each food stock that regrows: its yearly figures and what it holds untouched.
    stocks: Vec<(Vec<f64>, f64)>,
}

#[derive(Serialize)]
struct Verdict {
    run_id: String,
    pass: bool,
    survive: bool,
    renew: bool,
    eat: bool,
    resource: bool,
}

/// The four conditions, in the order of NAMES.
fn judge(s: &Series, founders: f64, extinct: bool) -> [bool; 4] {
    let end = *s.day.last().unwrap_or(&0);
    // The records of the years after `from` years before the end, up to `to` years before it.
    let span = |x: &[f64], from: u64, to: u64| -> Vec<f64> {
        let (lo, hi) = (end.saturating_sub(from * YEAR), end.saturating_sub(to * YEAR));
        x.iter().zip(s.day).filter(|&(_, &d)| d > lo && d <= hi).map(|(&v, _)| v).collect()
    };
    let mean = |x: Vec<f64>| x.iter().sum::<f64>() / x.len().max(1) as f64;
    let survive = !extinct && mean(span(&s.population, 10, 0)) >= PEOPLE_KEPT * founders;
    let renew = !extinct && span(&s.births, 20, 0).iter().sum::<f64>() >= BIRTHS_PER_DEATH * span(&s.deaths, 20, 0).iter().sum::<f64>();
    // A year with nobody to feed has nothing to fall short of.
    let fed = s.eaten.iter().zip(&s.needed).all(|(&e, &n)| e >= EATEN_LEAST * n);
    let eat = fed && s.under_half.iter().all(|&h| h < UNDER_HALF_MOST);
    let resource = s.stocks.iter().all(|(stock, full)| {
        let before = span(stock, 20, 10);
        span(stock, 20, 0).iter().all(|&x| x > STOCK_LEAST * full)
            && (before.is_empty() || mean(span(stock, 10, 0)) >= NOT_FALLING * mean(before))
    });
    [survive, renew, eat, resource]
}

/// The regrowing stocks that the city counts as food: the name of the series that records
/// each and what it holds when nothing is taken. A stock with no water or land to hold it
/// is left out.
fn food_stocks(city: &Value, ecology_choice: &Value) -> Vec<(String, f64)> {
    let level = ecology_choice["level"].as_u64();
    ecology::regrowing(level, &ecology_choice["parameters"])
        .into_iter()
        .filter(|(name, _, full)| city["quantities"][name.as_str()]["food"] == true && *full > 0.0)
        .map(|(_, series, full)| (series, full))
        .collect()
}

/// Marks every run of a results folder, writes "sustainability.json" there and gives a
/// table of the shares passing, one line a condition.
pub fn assess(folder: &str) -> Result<String, String> {
    let folder = Path::new(folder);
    let results: Value = read_json(&folder.join("results.json"))?;
    if results["complete"] != true {
        return Err("these results are not complete".into());
    }
    if results["experiment"]["indicators"]["every_days"] != YEAR {
        return Err("the test needs indicators recorded every 365 days".into());
    }
    let founders = results["city"]["people"].as_array().ok_or("no city in the results")?.len() as f64;
    let mut table = format!("{:<6} {:>5} {:>7} {:>6} {:>6} {:>8}  variables\n", "result", "pass", NAMES[0], NAMES[1], NAMES[2], NAMES[3]);
    let mut all = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(folder.join("runs")).map_err(|e| e.to_string())?.filter_map(|f| f.ok().map(|f| f.path())).collect();
    files.sort();
    for condition in results["conditions"].as_array().ok_or("no conditions")? {
        let id = condition["id"].as_str().ok_or("a condition has no id")?;
        let prefix = format!("{id}_r");
        let mut verdicts = Vec::new();
        for file in files.iter().filter(|f| f.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&prefix))) {
            let run: Value = read_json(file)?;
            let series = |name: &str| -> Result<Vec<f64>, String> {
                let values = run["indicators"][name].as_array().ok_or_else(|| format!("the runs do not record '{name}'"))?;
                Ok(values.iter().filter_map(Value::as_f64).collect())
            };
            let day: Vec<u64> = run["day"].as_array().ok_or("a run has no days")?.iter().filter_map(Value::as_u64).collect();
            let stocks = food_stocks(&results["city"], &run["parameters"]["ecology"]);
            if stocks.is_empty() {
                return Err("the test needs ecology level 1 or 2 with a food stock that regrows".into());
            }
            let stocks = stocks.into_iter().map(|(name, full)| Ok((series(&name)?, full))).collect::<Result<_, String>>()?;
            let s = Series { day: &day, population: series("population")?, births: series("births")?, deaths: series("deaths")?, eaten: series("food_eaten")?, needed: series("meals_needed")?, under_half: series("days_under_half")?, stocks };
            let [survive, renew, eat, resource] = judge(&s, founders, run["end"]["reason"] == "extinct");
            let run_id = run["run_id"].as_str().unwrap_or_default().to_string();
            verdicts.push(Verdict { run_id, pass: survive && renew && eat && resource, survive, renew, eat, resource });
        }
        if verdicts.is_empty() {
            return Err(format!("condition {id} has no run files"));
        }
        let share = |f: fn(&Verdict) -> bool| verdicts.iter().filter(|v| f(v)).count() as f64 / verdicts.len() as f64;
        let shares = [share(|v| v.pass), share(|v| v.survive), share(|v| v.renew), share(|v| v.eat), share(|v| v.resource)];
        let sustainable = shares[0] >= RUNS_PASSING;
        let variables: Vec<String> = condition["variables"].as_object().into_iter().flatten().map(|(k, v)| format!("{k}={v}")).collect();
        table += &format!(
            "{:<6} {:>4.0}% {:>6.0}% {:>5.0}% {:>5.0}% {:>7.0}%  {}\n",
            if sustainable { "PASS" } else { "fail" },
            100.0 * shares[0], 100.0 * shares[1], 100.0 * shares[2], 100.0 * shares[3], 100.0 * shares[4],
            variables.join(" ")
        );
        all.push(json!({"id": id, "variables": condition["variables"], "sustainable": sustainable, "share_passing": shares[0], "runs": verdicts}));
    }
    let out = folder.join("sustainability.json");
    let report = json!({"people_kept": PEOPLE_KEPT, "births_per_death": BIRTHS_PER_DEATH, "eaten_least": EATEN_LEAST, "under_half_most": UNDER_HALF_MOST, "stock_least": STOCK_LEAST, "not_falling": NOT_FALLING, "runs_passing": RUNS_PASSING, "conditions": all});
    std::fs::write(&out, report.to_string()).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_condition_of_the_test_can_fail_on_its_own() {
        let day: Vec<u64> = (1..=30).map(|y| y * YEAR).collect();
        let steady = || Series { day: &day, population: vec![100.0; 30], births: vec![2.0; 30], deaths: vec![2.0; 30], eaten: vec![95.0; 30], needed: vec![100.0; 30], under_half: vec![0.01; 30], stocks: vec![(vec![500.0; 30], 1000.0)] };
        let run = |s: Series, extinct: bool| judge(&s, 100.0, extinct);
        assert_eq!(run(steady(), false), [true; 4]);
        assert_eq!(run(steady(), true), [false, false, true, true]);
        assert_eq!(run(Series { population: vec![79.0; 30], ..steady() }, false), [false, true, true, true]);
        assert_eq!(run(Series { deaths: vec![3.0; 30], ..steady() }, false), [true, false, true, true]);
        // Either part of "people eat" fails it, in any one year.
        let mut short = steady();
        short.eaten[0] = 89.0;
        assert_eq!(run(short, false), [true, true, false, true]);
        let mut far_behind = steady();
        far_behind.under_half[0] = 0.06;
        assert_eq!(run(far_behind, false), [true, true, false, true]);
        assert_eq!(run(Series { stocks: vec![(vec![300.0; 30], 1000.0)], ..steady() }, false), [true, true, true, false]);
        let falling: Vec<f64> = (0..30).map(|y| if y < 20 { 900.0 } else { 600.0 }).collect();
        assert_eq!(run(Series { stocks: vec![(falling, 1000.0)], ..steady() }, false), [true, true, true, false]);
        // One stock holding does not make up for another that is gone.
        let two = vec![(vec![500.0; 30], 1000.0), (vec![10.0; 30], 1000.0)];
        assert_eq!(run(Series { stocks: two, ..steady() }, false), [true, true, true, false]);
    }

    #[test]
    fn every_regrowing_food_is_found_and_nothing_else() {
        let city = json!({"quantities": {"fish": {"food": true}, "wild_food": {"food": true}, "wood": {}}});
        let level2 = json!({"level": 2, "parameters": {"hectares": 10, "fish": {"per_hectare": 100}, "wild": {"quantity": "wild_food", "hectares": 5, "per_hectare": 6}}});
        assert_eq!(food_stocks(&city, &level2), [("fish_left".to_string(), 1000.0), ("wild_left".to_string(), 30.0)]);
        // Game counts too, and every camp's patch holds as much again.
        let city = json!({"quantities": {"fish": {"food": true}, "wild_food": {"food": true}, "game": {"food": true}}});
        let camps = json!({"level": 2, "parameters": {"hectares": 10, "fish": {"per_hectare": 100}, "camps": {"number": 4},
            "wild": {"quantity": "wild_food", "hectares": 5, "per_hectare": 6}, "game": {"quantity": "game", "hectares": 5, "per_hectare": 2}}});
        assert_eq!(food_stocks(&city, &camps), [("fish_left".to_string(), 1000.0), ("wild_left".to_string(), 120.0), ("game_left".to_string(), 40.0)]);
        let level1 = json!({"level": 1, "parameters": {"wild_food": {"capacity": 50}, "wood": {"capacity": 9}}});
        assert_eq!(food_stocks(&city, &level1), [("wild_food_left".to_string(), 50.0)]);
    }
}
