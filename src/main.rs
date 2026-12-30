mod bench;
mod domains;
mod engine;
mod experiment;
mod indicators;
mod output;
mod report;
mod sustain;
mod trace;
mod tree;

use experiment::{City, Experiment};
use serde::de::DeserializeOwned;

fn read<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))
}

fn load(path: &str) -> Result<(Experiment, City), String> {
    let ex: Experiment = read(path)?;
    ex.check()?;
    let city = read(&ex.base_city)?;
    ex.check_conditions(&city).map_err(|e| format!("{path}: {e}"))?;
    Ok((ex, city))
}

fn main() {
    let mut paths: Vec<String> = std::env::args().skip(1).collect();
    // "tree <run file>" prints that run's family tree.
    if paths.first().is_some_and(|p| p == "tree") {
        let shown = paths.get(1).ok_or_else(|| "give a run file".to_string()).and_then(|p| tree::show(p));
        if let Err(e) = shown {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    // "report <results folder>" writes report.html again from results.json.
    if paths.first().is_some_and(|p| p == "report") {
        let folder = paths.get(1).ok_or_else(|| "give a results folder".to_string());
        match folder.and_then(|p| report::rebuild(p)) {
            Ok(page) => println!("written to {}", page.display()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    // "bench <experiment file> [sizes]" times each module.
    if paths.first().is_some_and(|p| p == "bench") {
        let timed = paths.get(1).ok_or_else(|| "give an experiment file".to_string()).and_then(|p| load(p)).and_then(|(ex, city)| {
            let mut sizes = Vec::new();
            for size in &paths[2..] {
                sizes.push(size.parse::<usize>().ok().filter(|&k| k > 0).ok_or_else(|| format!("'{size}' is not a size"))?);
            }
            if sizes.is_empty() {
                sizes = vec![1, 10];
            }
            bench::run(&ex, &city, &sizes)
        });
        if let Err(e) = timed {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    // "trace <run file> [from_year to_year] [ids]" reruns a run and writes a page to inspect it.
    if paths.first().is_some_and(|p| p == "trace") {
        let done = paths.get(1).ok_or_else(|| "give a run file".to_string()).and_then(|run| {
            let number = |k: usize| paths[k].parse::<f64>().map_err(|_| format!("'{}' is not a year", paths[k]));
            let years = if paths.len() > 3 { Some((number(2)?, number(3)?)) } else { None };
            let people = paths.get(4).map_or(Ok(Vec::new()), |ids| ids.split(',').map(|i| i.parse::<usize>().map_err(|_| format!("'{i}' is not an id"))).collect())?;
            trace::write(run, years, &people)
        });
        match done {
            Ok(page) => println!("written to {}", page.display()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    // "judge <results folders>" applies the sustainability test.
    if paths.first().is_some_and(|p| p == "judge") {
        for folder in &paths[1..] {
            match sustain::assess(folder) {
                Ok(table) => println!("== {folder}\n{table}"),
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        return;
    }
    // "estimate <experiment files>" says roughly how long they will take.
    if paths.first().is_some_and(|p| p == "estimate") {
        let mut sum = 0.0;
        for path in &paths[1..] {
            match load(path).and_then(|(ex, city)| output::estimate(&ex, &city)) {
                Ok((seconds, runs, sample)) => {
                    println!("{path}: about {:.1} min ({runs} runs, {sample} sampled)", seconds / 60.0);
                    sum += seconds;
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        println!("in all: about {:.1} min", sum / 60.0);
        return;
    }
    if paths.is_empty() {
        paths.push("experiments/minimal-city.json".into());
    }
    // Check every file before running any, so a mistake does not surface hours later.
    let loaded: Result<Vec<_>, _> = paths.iter().map(|p| load(p)).collect();
    let done = loaded.and_then(|all| {
        for (path, (ex, city)) in paths.iter().zip(all) {
            println!("== {path}");
            let folder = output::execute(path, &ex, &city, "results")?;
            println!("written to {}", folder.display());
        }
        Ok::<(), String>(())
    });
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fish is only one food: the same town living on another behaves the same.
    #[test]
    fn a_town_can_live_on_another_food() {
        let (ex, _) = load("experiments/minimal-city.json").unwrap();
        let text = std::fs::read_to_string("cities/minimal.json").unwrap();
        let fish: City = serde_json::from_str(&text).unwrap();
        let grain: City = serde_json::from_str(&text.replace("\"fish\": {", "\"grain\": {")).unwrap();
        let mut other = serde_json::to_value(&ex).unwrap();
        other["domains"]["industry"]["parameters"]["food_source"] = "grain".into();
        for name in other["indicators"]["record"].as_array_mut().unwrap() {
            if name == "fish_left" {
                *name = "grain_left".into();
            }
        }
        let growth = other["domains"]["ecology"]["parameters"]["fish"].take();
        let ecology = other["domains"]["ecology"]["parameters"].as_object_mut().unwrap();
        ecology.remove("fish");
        ecology.insert("grain".into(), growth);
        let other: Experiment = serde_json::from_value(other).unwrap();
        let condition = ex.conditions()[0].clone();
        let a = ex.run(&fish, &condition, 3, false).unwrap();
        let b = other.run(&grain, &condition, 3, false).unwrap();
        assert_eq!(a.indicators["population"], b.indicators["population"]);
        assert_eq!(a.indicators["days_hungry"], b.indicators["days_hungry"]);
    }

    #[test]
    fn domain_order_does_not_change_results() {
        const IN_FULL: &[&str] = &["experiments/fishery.json", "experiments/minimal-city.json", "experiments/fishing-rules.json", "experiments/fishing-rules-ecology2.json", "experiments/migration.json", "experiments/cheating-screen.json", "experiments/values.json", "experiments/network.json", "experiments/households.json", "experiments/weather.json", "experiments/disasters.json", "experiments/politics.json", "experiments/institutions.json", "experiments/beliefs.json", "experiments/minds.json", "experiments/moods.json", "experiments/bonds.json", "experiments/violence.json", "experiments/whole.json", "experiments/level0.json", "experiments/extended.json", "experiments/places.json", "experiments/level2.json"];
        for file in experiment_files() {
            let (ex, city) = load(&file).unwrap();
            // The rest are large: their first and last condition, for a few years.
            let (ex, conditions) = if IN_FULL.contains(&file.as_str()) {
                let conditions = ex.conditions();
                (ex, conditions)
            } else {
                let conditions = ex.conditions();
                let ends = vec![conditions[0].clone(), conditions[conditions.len() - 1].clone()];
                let mut short = serde_json::to_value(&ex).unwrap();
                short["time"]["years"] = 3.into();
                (serde_json::from_value::<Experiment>(short).unwrap(), ends)
            };
            for condition in conditions {
                let a = ex.run(&city, &condition, 7, false).unwrap();
                let b = ex.run(&city, &condition, 7, true).unwrap();
                assert_eq!((a.day, a.indicators), (b.day, b.indicators), "{file}");
            }
        }
    }

    fn experiment_files() -> Vec<String> {
        let mut files: Vec<String> = std::fs::read_dir("experiments").unwrap().map(|f| f.unwrap().path().to_str().unwrap().replace('\\', "/")).collect();
        files.sort();
        files
    }

    #[test]
    fn mistakes_show_before_anything_runs() {
        let (ex, city) = load("experiments/scarcity-gathering.json").unwrap();
        let broken = |change: fn(&mut serde_json::Value)| {
            let mut value = serde_json::to_value(&ex).unwrap();
            change(&mut value);
            serde_json::from_value::<Experiment>(value).unwrap().check_conditions(&city).unwrap_err()
        };
        // Only the last condition is wrong.
        assert!(broken(|v| v["variables"][0]["values"][2] = "nobody_first".into()).contains("food"));
        assert!(broken(|v| v["indicators"]["record"][0] = "happiness".into()).contains("happiness"));
        assert!(broken(|v| {
            v["domains"]["ecology"]["parameters"].as_object_mut().unwrap().remove("wild");
        })
        .contains("does not grow it"));
    }

    /// Each of these modules, set strongly, moves what another module does.
    #[test]
    fn newest_modules_have_an_effect() {
        let (ex, city) = load("experiments/extended.json").unwrap();
        let run = |name: &str, parameters: Option<serde_json::Value>, watched: &str| {
            let mut changed = serde_json::to_value(&ex).unwrap();
            let domains = changed["domains"].as_object_mut().unwrap();
            for other in ["history", "geography", "anthropology", "supernatural", "innovation"] {
                domains.remove(other);
            }
            if let Some(p) = parameters {
                domains.insert(name.into(), serde_json::json!({"level": 1, "parameters": p}));
            }
            changed["allow_fiction"] = (name == "supernatural").into();
            // A limit tight enough that people are tempted to break it, and that binds.
            changed["domains"]["politics"]["parameters"]["govern"] = false.into();
            changed["domains"]["industry"]["parameters"]["daily_quota"] = 40.into();
            changed["variables"] = serde_json::json!([]);
            changed["time"]["years"] = 3.into();
            changed["indicators"]["record"] = serde_json::json!([watched]);
            let changed: Experiment = serde_json::from_value(changed).unwrap();
            let condition = changed.conditions()[0].clone();
            changed.run(&city, &condition, 5, false).unwrap().indicators[watched].iter().sum::<f64>()
        };
        for (name, parameters, watched, more) in [
            ("history", serde_json::json!({"hard_share": 0.0, "remember_from": 0, "effect": 1}), "rule_breaking", false),
            ("anthropology", serde_json::json!({"known_limit": 1, "effect": 3}), "rule_breaking", true),
            ("geography", serde_json::json!({"forest_wood": 1e9, "bare_flood_factor": 50}), "floods", true),
            ("supernatural", serde_json::json!({"lost_catch": 1, "days_to_turn": 1}), "fish_caught_per_day", false),
            ("innovation", serde_json::json!({"ideas_per_adult_year": 50, "hunger_push": 0, "step": 0.5, "most_gain": 3}), "fish_caught_per_day", false),
        ] {
            let (without, with) = (run(name, None, watched), run(name, Some(parameters), watched));
            println!("{name}: {watched} {without:.3} -> {with:.3}");
            if name == "innovation" {
                assert!(with != without, "{name}: {watched} stayed at {without}");
            } else {
                assert!(if more { with > without } else { with < without }, "{name}: {watched} {without} -> {with}");
            }
        }
    }

    #[test]
    fn gathering_feeds_a_town_that_fishing_cannot() {
        let (ex, _) = load("experiments/scarcity.json").unwrap();
        let (_, city) = load("experiments/scarcity-gathering.json").unwrap();
        let run = |hectares: f64| {
            let mut changed = serde_json::to_value(&ex).unwrap();
            // Too small a quota for the village, so there is food to be found elsewhere.
            changed["domains"]["industry"]["parameters"]["daily_quota"] = 40.0.into();
            changed["domains"]["industry"]["parameters"]["gather"] = serde_json::json!({ "food": "wild_food", "per_day": 1.5 });
            changed["domains"]["ecology"]["parameters"]["wild"] = serde_json::json!({
                "quantity": "wild_food", "hectares": hectares, "per_hectare": 6, "rate": 0.02,
                "season_strength": 0.8, "seed_share": 0.05, "full_below": 0.5
            });
            changed["variables"] = serde_json::json!([]);
            changed["time"]["years"] = 2.into();
            changed["indicators"]["record"] = serde_json::json!(["days_hungry", "gathered_per_day", "wild_left"]);
            let changed: Experiment = serde_json::from_value(changed).unwrap();
            let condition = changed.conditions()[0].clone();
            changed.run(&city, &condition, 0, false).unwrap().indicators
        };
        let (none, land) = (run(0.0), run(1000.0));
        let total = |of: &std::collections::BTreeMap<String, Vec<f64>>, name: &str| of[name].iter().sum::<f64>();
        println!("hungry {:.3} -> {:.3}", total(&none, "days_hungry"), total(&land, "days_hungry"));
        assert_eq!(total(&none, "gathered_per_day"), 0.0);
        assert!(total(&land, "gathered_per_day") > 0.0);
        assert!(total(&land, "days_hungry") < total(&none, "days_hungry"));
    }

    #[test]
    fn invented_modules_are_refused_unless_asked_for() {
        let (ex, city) = load("experiments/extended.json").unwrap();
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["domains"]["supernatural"] = serde_json::json!({"level": 1, "parameters": {"lost_catch": 0.5, "days_to_turn": 90}});
        changed["variables"] = serde_json::json!([]);
        changed["time"]["years"] = 1.into();
        let refused: Experiment = serde_json::from_value(changed.clone()).unwrap();
        let condition = refused.conditions()[0].clone();
        assert!(refused.run(&city, &condition, 1, false).is_err_and(|e| e.contains("allow_fiction")));
        changed["allow_fiction"] = true.into();
        let allowed: Experiment = serde_json::from_value(changed).unwrap();
        assert!(allowed.run(&city, &condition, 1, false).is_ok());
    }

    #[test]
    fn weather_at_level_0_is_the_same_mild_day() {
        let (ex, city) = load("experiments/whole.json").unwrap();
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["domains"]["weather"] = serde_json::json!({"level": 0, "parameters": {}});
        changed["variables"] = serde_json::json!([]);
        changed["time"]["years"] = 2.into();
        changed["indicators"]["record"] = serde_json::json!(["temperature", "wind"]);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let run = changed.run(&city, &changed.conditions()[0], 5, false).unwrap();
        assert_eq!(run.indicators["temperature"], vec![20.0, 20.0]);
        assert_eq!(run.indicators["wind"], vec![0.0, 0.0]);
    }

    #[test]
    fn young_children_die_more_often_with_the_early_life_risk() {
        let (ex, city) = load("experiments/minimal-city.json").unwrap();
        let mortality = |rate: f64| {
            let mut changed = serde_json::to_value(&ex).unwrap();
            changed["domains"]["demography"]["parameters"]["infant_death_rate"] = rate.into();
            changed["variables"] = serde_json::json!([]);
            changed["time"]["years"] = 30.into();
            changed["indicators"]["record"] = serde_json::json!(["under5_mortality"]);
            let changed: Experiment = serde_json::from_value(changed).unwrap();
            let condition = changed.conditions()[0].clone();
            (1..=5).map(|seed| *changed.run(&city, &condition, seed, false).unwrap().indicators["under5_mortality"].last().unwrap()).sum::<f64>() / 5.0
        };
        let (without, with) = (mortality(0.0), mortality(0.422));
        println!("under-5 mortality {without:.3} -> {with:.3}");
        assert!(with > without + 0.1, "{without} -> {with}");
    }

    #[test]
    fn recording_does_not_change_a_run_and_every_death_has_a_cause() {
        let (ex, city) = load("experiments/whole.json").unwrap();
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 2.into();
        let ex: Experiment = serde_json::from_value(changed).unwrap();
        let condition = ex.conditions()[0].clone();
        let plain = ex.run(&city, &condition, 3, false).unwrap();
        let mut days = 0;
        let watched = ex.run_watched(&city, &condition, 3, false, &mut |world| {
            assert!(!world.snapshot(&[], true).people.is_empty());
            days += 1;
        });
        let watched = watched.unwrap();
        assert_eq!(serde_json::to_string(&plain).unwrap(), serde_json::to_string(&watched).unwrap());
        assert_eq!(days, 730);
        assert!(plain.people.iter().all(|p| p.died.is_some() == p.cause.is_some()));
        assert!(plain.people.iter().any(|p| p.died.is_some()), "nobody died, so nothing was checked");
    }

    /// Places and each institution, against the same town without that one change.
    #[test]
    fn places_and_institutions_have_an_effect() {
        let (ex, city) = load("experiments/places.json").unwrap();
        let run = |changes: &[(&str, &str, f64)], without: &str, watched: &str| {
            let mut changed = serde_json::to_value(&ex).unwrap();
            for &(domain, name, value) in changes {
                changed["domains"][domain]["parameters"][name] = value.into();
            }
            if !without.is_empty() {
                changed["domains"].as_object_mut().unwrap().remove(without);
            }
            changed["variables"] = serde_json::json!([]);
            changed["time"]["years"] = 3.into();
            changed["indicators"]["record"] = serde_json::json!([watched]);
            let changed: Experiment = serde_json::from_value(changed).unwrap();
            let condition = changed.conditions()[0].clone();
            changed.run(&city, &condition, 5, false).unwrap().indicators[watched].iter().sum::<f64>()
        };
        let check = |name: &str, before: f64, after: f64, more: bool| {
            println!("{name}: {before:.3} -> {after:.3}");
            assert!(if more { after > before } else { after < before }, "{name}: {before} -> {after}");
        };
        let burn = [("geography", "hearth_fires_per_100_houses", 100.0), ("geography", "spread", 0.6)];
        check("fire reaches houses", run(&[("geography", "spread", 0.0), ("geography", "hearth_fires_per_100_houses", 0.0)], "", "houses_burnt"), run(&burn, "", "houses_burnt"), true);
        let far = [("geography", "walk_metres_per_hour", 30.0)];
        check("long walks leave people hungrier", run(&[], "", "days_hungry"), run(&far, "", "days_hungry"), true);
        check("police deter", run(&[("police", "best_coverage", 0.0)], "", "rule_breaking"), run(&[("police", "best_coverage", 1.0), ("police", "officers_per_100", 50.0)], "", "rule_breaking"), false);
        check("courts", run(&[], "courts", "assaults"), run(&[("courts", "cases_per_day_per_1000", 1000.0), ("courts", "conviction", 1.0), ("courts", "reported_without_police", 1.0), ("courts", "confinement_days", 5000.0), ("police", "best_coverage", 1.0), ("police", "officers_per_100", 50.0)], "", "assaults"), false);
        check("government tax", run(&[], "government", "taxes"), run(&[("government", "tax_per_year", 1.0), ("government", "tax_free", 0.0)], "", "taxes"), true);
        check("association", run(&[], "association", "fish_caught_per_day"), run(&[("association", "members_when_calm", 1.0), ("association", "share_of_stock_per_day", 0.0001)], "", "fish_caught_per_day"), false);
        check("real estate", run(&[], "real_estate", "rents"), run(&[("real_estate", "rent_per_day", 1.0)], "", "rents"), true);
    }

    /// Each level 2 module moves what it is meant to.
    #[test]
    fn level_2_modules_have_an_effect() {
        let (ex, city) = load("experiments/level2.json").unwrap();
        let run = |domain: &str, name: &str, value: f64, watched: &str| {
            let mut changed = serde_json::to_value(&ex).unwrap();
            changed["domains"][domain]["parameters"][name] = if value.fract() == 0.0 { (value as u64).into() } else { value.into() };
            // Present bias only matters to people who see the lake running down.
            if name == "present_bias" {
                changed["domains"]["ecology"]["parameters"]["hectares"] = 100.into();
            }
            changed["variables"] = serde_json::json!([]);
            changed["time"]["years"] = 4.into();
            changed["indicators"]["record"] = serde_json::json!([watched]);
            let changed: Experiment = serde_json::from_value(changed).unwrap();
            let condition = changed.conditions()[0].clone();
            changed.run(&city, &condition, 5, false).unwrap().indicators[watched].iter().sum::<f64>()
        };
        for (what, domain, name, low, high, watched, more) in [
            ("talk spreads what people see", "values", "talk", 0.0, 1.0, "belief_error", false),
            ("present bias", "values", "present_bias", 0.0, 1.0, "rule_breaking", true),
            ("outside buyers", "economy", "fish_to_sell_per_day", 0.0, 5.0, "fish_sold", true),
            ("members vote", "association", "join_per_year", 0.0, 50.0, "association_votes", true),
            ("police funding", "government", "funding_use", 0.0, 3.0, "police_coverage", true),
        ] {
            let (before, after) = (run(domain, name, low, watched), run(domain, name, high, watched));
            println!("{what}: {watched} {before:.3} -> {after:.3}");
            assert!(if more { after > before } else { after < before }, "{what}: {before} -> {after}");
        }
    }

    #[test]
    fn the_council_cuts_a_depleted_lake_and_not_a_plentiful_one() {
        let (ex, city) = load("experiments/whole.json").unwrap();
        let quota = |hectares: u64| {
            let mut changed = serde_json::to_value(&ex).unwrap();
            changed["domains"]["ecology"]["parameters"]["hectares"] = hectares.into();
            changed["variables"] = serde_json::json!([]);
            changed["time"]["years"] = 4.into();
            changed["indicators"]["record"] = serde_json::json!(["quota_now"]);
            let changed: Experiment = serde_json::from_value(changed).unwrap();
            let run = changed.run(&city, &changed.conditions()[0], 5, false).unwrap();
            run.indicators["quota_now"].clone()
        };
        let (plenty, scarce) = (quota(2000), quota(100));
        println!("plentiful {plenty:?}, scarce {scarce:?}");
        assert!(plenty.iter().all(|&q| q >= 119.9), "cut a plentiful lake: {plenty:?}");
        assert!(scarce.iter().any(|&q| q < 100.0), "never cut a depleted lake: {scarce:?}");
    }

    /// Compares a hash of every condition's run with the stored one, to show that a change
    /// meant to leave results alone did so. Run with
    /// `cargo test --release fingerprint -- --ignored`, and after an intended change with
    /// UPDATE_FINGERPRINT=1 set to store the new hashes.
    #[test]
    #[ignore]
    fn fingerprint() {
        use std::hash::{Hash, Hasher};
        const STORED: &str = "fingerprint.txt";
        let mut now = String::new();
        for file in experiment_files().into_iter().filter(|f| !f.contains("night-")) {
            let (ex, city) = load(&file).unwrap();
            for (n, condition) in ex.conditions().into_iter().enumerate() {
                let run = ex.run(&city, &condition, 7, false).unwrap();
                let mut hash = std::collections::hash_map::DefaultHasher::new();
                serde_json::to_string(&run).unwrap().hash(&mut hash);
                now += &format!("{file} {n} {:016x}\n", hash.finish());
            }
        }
        if std::env::var_os("UPDATE_FINGERPRINT").is_some() {
            std::fs::write(STORED, now).unwrap();
            return;
        }
        let stored = std::fs::read_to_string(STORED).unwrap().replace('\r', "");
        let differ: Vec<&str> = now.lines().filter(|l| !stored.lines().any(|s| s == *l)).collect();
        assert!(differ.is_empty() && now.lines().count() == stored.lines().count(), "{} results differ, first: {:?}", differ.len(), differ.first());
    }
}
