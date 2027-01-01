//! Tests of the model as a whole, run on the experiments in the repository.

use super::*;
use crate::experiment::Condition;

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

/// Every experiment gives the same results with its modules run in reverse. The first and
/// last condition, for three years: a module that depends on the order shows it early.
#[test]
fn domain_order_does_not_change_results() {
    for file in experiment_files() {
        let (ex, city) = load(&file).unwrap();
        let conditions = ex.conditions();
        let ends = [conditions[0].clone(), conditions[conditions.len() - 1].clone()];
        let mut short = serde_json::to_value(&ex).unwrap();
        short["time"]["years"] = 3.into();
        let short: Experiment = serde_json::from_value(short).unwrap();
        for condition in &ends {
            same_in_reverse(&short, &city, condition, &file);
        }
    }
}

/// The same for every condition at full length. It takes many minutes, so it runs only
/// when asked for: `cargo test --release in_full -- --ignored`.
#[test]
#[ignore]
fn domain_order_does_not_change_results_in_full() {
    for file in experiment_files().into_iter().filter(|f| !f.contains("night-") && !f.contains("scarcity")) {
        let (ex, city) = load(&file).unwrap();
        for condition in ex.conditions() {
            same_in_reverse(&ex, &city, &condition, &file);
        }
    }
}

fn same_in_reverse(ex: &Experiment, city: &City, condition: &Condition, file: &str) {
    let a = ex.run(city, condition, 7, false).unwrap();
    let b = ex.run(city, condition, 7, true).unwrap();
    assert_eq!((a.day, a.indicators), (b.day, b.indicators), "{file}");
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
    // Weather, disasters and politics have levels 0 and 1 only.
    assert!(broken(|v| v["domains"]["politics"] = serde_json::json!({"level": 2, "parameters": {}})).contains("no level 2"));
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

/// The band's water, spoilage, work by age, hunting and camps each change what happens.
#[test]
fn each_part_of_the_band_s_life_has_an_effect() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |change: fn(&mut serde_json::Value)| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 5.into();
        change(&mut changed["domains"]);
        let record = ["days_hungry", "gathered_per_day", "days_thirsty", "deaths_thirst", "population"];
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        record.map(|name| series[name].iter().sum::<f64>())
    };
    let [_, gathered, thirsty, _, _] = run(|_| {});
    // A source that fills with far too little: people go thirsty and die of it.
    let dry = run(|d| d["water"]["parameters"]["inflow"] = 5.into());
    assert!(dry[2] > thirsty && dry[3] > 0.0, "{dry:?}");
    // A source that never runs out leaves nobody thirsty.
    let ample = run(|d| d["water"]["parameters"] = serde_json::json!({}));
    assert_eq!((ample[2], ample[3]), (0.0, 0.0));
    // Without preserving, since a surplus is otherwise smoked or dried before it can rot.
    let fresh = run(|d| {
        d["food"]["parameters"].as_object_mut().unwrap().remove("preserve");
    });
    let rotting = run(|d| {
        d["food"]["parameters"].as_object_mut().unwrap().remove("preserve");
        d["food"]["parameters"]["spoils_per_day"] = 0.5.into();
    });
    assert!(rotting[0] > fresh[0], "{rotting:?} {fresh:?}");
    let all_grown = run(|d| {
        d["industry"]["parameters"].as_object_mut().unwrap().remove("by_age");
    });
    assert_ne!(all_grown[1], gathered);
    let no_hunting = run(|d| {
        d["industry"]["parameters"].as_object_mut().unwrap().remove("hunt");
    });
    assert_ne!(no_hunting[1], gathered);
    let staying = run(|d| {
        d["ecology"]["parameters"].as_object_mut().unwrap().remove("camps");
    });
    assert_ne!(staying[1], gathered);
    let for_wild_food_only = run(|d| d["ecology"]["parameters"]["camps"]["for_game"] = false.into());
    assert_ne!(for_wild_food_only[1], gathered);
}

/// A walk to the food costs only where the emptied ground makes it longer than the walk
/// already in the yields.
#[test]
fn walking_farther_than_the_source_costs_food() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |hectares: f64, walk: bool| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 5.into();
        let ecology = &mut changed["domains"]["ecology"]["parameters"];
        // The same food on whatever land.
        for (land, per_hectare) in [("wild", 6.0), ("game", 2.0)] {
            ecology[land]["hectares"] = hectares.into();
            ecology[land]["per_hectare"] = (per_hectare * 250.0 / hectares).into();
        }
        if walk {
            ecology["walk"] = serde_json::json!({"speed_km_h": 4.5, "day_hours": 6.5, "source_round_trip_km": 10});
        }
        let record = ["gathered_per_day", "days_hungry"];
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        record.map(|name| series[name].iter().sum::<f64>())
    };
    // On 2.5 km2 a camp no walk comes near 10 km.
    assert_eq!(run(250.0, true), run(250.0, false));
    assert!(run(90_000.0, true)[0] < run(90_000.0, false)[0]);
}

/// Bodies take in spare food, and a woman whose reserves are low does not conceive.
#[test]
fn low_reserves_stop_births() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |extra: Option<f64>| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 10.into();
        let mut record = vec!["births", "food_eaten"];
        if let Some(extra) = extra {
            changed["domains"]["food"]["parameters"]["reserves"] = serde_json::json!({"days": 30, "extra_per_day": extra});
            changed["domains"]["demography"]["parameters"]["conceive_reserve"] = 0.9.into();
            record.push("reserve");
        }
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        let total = |name: &str| series.get(name).map_or(0.0, |x| x.iter().sum::<f64>());
        (total("births"), total("reserve") / 10.0)
    };
    let (births_without, _) = run(None);
    // Reserves that are never refilled run down, and births stop.
    let (births_never, empty) = run(Some(0.0));
    let (_, refilled) = run(Some(0.3));
    assert!(births_never < births_without, "{births_never} {births_without}");
    assert!(empty < refilled && refilled <= 1.0, "{empty} {refilled}");
}

/// Every town buries and mourns its dead; where that takes work, less else gets done.
#[test]
fn the_dead_are_buried_and_mourned() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |burial: serde_json::Value| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 5.into();
        changed["domains"]["burial"]["parameters"] = burial;
        let record = ["burials", "deaths", "unburied", "mourning_share", "gathered_per_day", "deaths_unburied"];
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        record.map(|name| series[name].iter().sum::<f64>())
    };
    let [burials, deaths, waiting, mourning, gathered, _] = run(serde_json::json!({}));
    // Only those who died on the last day can still be waiting.
    assert!(burials > 0.0 && deaths - burials <= 2.0 && waiting == 0.0, "{burials} of {deaths}, {waiting} waiting");
    assert!(mourning > 0.0);
    let grieving = run(serde_json::json!({"work_lost": 1.0, "mourning_days": 200}));
    assert!(grieving[4] < gathered, "{grieving:?} {gathered}");
    // Graves that take for ever: the bodies pile up and make people ill.
    let neglected = run(serde_json::json!({"dig_days": 1e9}));
    assert!(neglected[0] == 0.0 && neglected[2] > 0.0 && neglected[5] > 0.0, "{neglected:?}");
}

/// With founder families the band starts with couples, children of living parents, siblings
/// and cousins, and nobody who died before the run is counted as a death in it.
#[test]
fn founders_can_start_as_families() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let mut short = serde_json::to_value(&ex).unwrap();
    short["time"]["years"] = 1.into();
    let record = ["burials", "deaths"];
    short["indicators"]["record"] = serde_json::json!(record);
    let short: Experiment = serde_json::from_value(short).unwrap();
    let run = short.run(&city, &short.conditions()[0].clone(), 1, false).unwrap();
    let people = &run.people;
    let founders: Vec<_> = people.iter().take(30).collect();
    assert!(founders.iter().all(|p| p.parents.is_some() && !p.ancestor));
    let living_parents = founders.iter().filter(|p| p.parents.is_some_and(|(m, _)| !people[m].ancestor)).count();
    let pairs = |test: &dyn Fn((usize, usize), (usize, usize)) -> bool| {
        founders.iter().flat_map(|a| founders.iter().map(move |b| (a, b))).filter(|(a, b)| a.id < b.id && test(a.parents.unwrap(), b.parents.unwrap())).count()
    };
    let grand = |(m, f): (usize, usize)| [people[m].parents, people[f].parents].into_iter().flatten().collect::<Vec<_>>();
    let siblings = pairs(&|a, b| a == b);
    let cousins = pairs(&|a, b| a != b && grand(a).iter().any(|g| grand(b).contains(g)));
    assert!(living_parents >= 8 && siblings >= 8 && cousins >= 8, "{living_parents} {siblings} {cousins}");
    let total = |name: &str| run.indicators[name].iter().sum::<f64>();
    assert!(total("burials") <= total("deaths"));
}

/// Miscarriage, death in childbirth and the age gap between couples each do what they say.
#[test]
fn pregnancy_and_pairing_follow_their_settings() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |setting: &str, to: f64| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 5.into();
        // Strangers, so that every couple forms under these settings.
        changed["domains"]["demography"]["parameters"]["founder_families"] = false.into();
        changed["domains"]["demography"]["parameters"][setting] = to.into();
        let record = ["births", "miscarriages", "deaths_childbirth", "deaths"];
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        record.map(|name| series[name].iter().sum::<f64>())
    };
    let [births, lost, _, _] = run("miscarriage_share", 0.0);
    assert!(births > 0.0 && lost == 0.0);
    let [births, lost, _, _] = run("miscarriage_share", 1.0);
    assert!(births == 0.0 && lost > 0.0, "{births} {lost}");
    let [births, _, mothers, deaths] = run("maternal_death_per_birth", 1.0);
    assert!(births > 0.0 && mothers == births && deaths >= mothers, "{births} {mothers} {deaths}");
    // Hardly anyone is the same age to within a day, so hardly any couple can form.
    assert!(run("max_age_gap", 0.001)[0] < run("max_age_gap", 0.0)[0]);
}

/// A hungry town mends its houses only if some are set to it; debris bars new houses until
/// cleared; households share, and steal when short; teenagers date and stay together.
#[test]
fn shelter_debris_sharing_and_theft_work() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |domain: &str, setting: &str, to: f64| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 8.into();
        changed["domains"][domain]["parameters"][setting] = to.into();
        let record = ["houses", "rubble", "food_shared", "thefts", "dating_share"];
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        record.map(|name| series[name].iter().sum::<f64>())
    };
    assert!(run("industry", "mend_share", 0.3)[0] > run("industry", "mend_share", 0.0)[0]);
    // Debris that takes for ever to clear piles up and holds back building.
    let (quick, slow) = (run("housing", "clear_days", 0.0), run("housing", "clear_days", 1e9));
    assert!(quick[1] == 0.0 && slow[1] > 0.0 && slow[0] < quick[0], "{quick:?} {slow:?}");
    let alone = run("food", "shared_share", 0.0);
    assert!(alone[2] == 0.0 && run("food", "shared_share", 0.5)[2] > 0.0);
    assert_eq!(run("food", "steal_chance", 0.0)[3], 0.0);
    assert!(run("food", "steal_chance", 1.0)[3] > 0.0);
    // Dating is on from 14 without being asked for, and 0 turns it off.
    assert_eq!(run("demography", "dating_from_age", 0.0)[4], 0.0);
    assert!(run("demography", "dating_from_age", 14.0)[4] > 0.0);
}

/// Demography level 1 keeps to couples of two; several partners come with level 2.
#[test]
fn several_partners_need_demography_level_2() {
    let (ex, city) = load("experiments/whole.json").unwrap();
    let run = |level: u8, share: Option<f64>| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 3.into();
        changed["variables"] = serde_json::json!([]);
        changed["indicators"]["record"] = serde_json::json!(["several_partners_share"]);
        changed["domains"]["demography"]["level"] = level.into();
        let parameters = changed["domains"]["demography"]["parameters"].as_object_mut().unwrap();
        parameters.remove("non_monogamous_share");
        parameters.remove("conceive_per_act");
        if let Some(x) = share {
            parameters.insert("non_monogamous_share".into(), x.into());
        }
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        changed.run(&city, &condition, 1, false).map(|r| r.indicators["several_partners_share"].iter().sum::<f64>())
    };
    assert_eq!(run(1, None).unwrap(), 0.0);
    assert!(run(2, Some(0.8)).unwrap() > 0.0);
    assert!(run(1, Some(0.8)).err().unwrap().contains("level 2"));
}

/// What nobody needs today is smoked or dried, keeps longer and is eaten later.
#[test]
fn surplus_food_is_smoked_and_dried() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |spoils: f64| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 5.into();
        // Plenty to gather, so that there is something over.
        changed["domains"]["industry"]["parameters"]["gather"]["per_day"] = 3.0.into();
        changed["domains"]["food"]["parameters"]["preserve"]["spoils_per_day"] = spoils.into();
        let record = ["food_smoked", "food_dried", "preserved_left"];
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        record.map(|name| series[name].iter().sum::<f64>())
    };
    let [smoked, dried, kept] = run(0.005);
    assert!(smoked > 0.0 && dried > 0.0 && kept > 0.0, "{smoked} {dried} {kept}");
    assert!(run(1.0)[2] < kept);
}

/// No food appears or vanishes: what comes in is eaten, spoils or is still there.
#[test]
fn the_band_s_food_adds_up() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let mut changed = serde_json::to_value(&ex).unwrap();
    changed["time"]["years"] = 5.into();
    let record = ["food_in", "food_eaten", "food_spoiled", "food_in_store", "meals_needed"];
    changed["indicators"]["record"] = serde_json::json!(record);
    let changed: Experiment = serde_json::from_value(changed).unwrap();
    let series = changed.run(&city, &changed.conditions()[0].clone(), 1, false).unwrap().indicators;
    let mut before = 0.0;
    for k in 0..series["food_in"].len() {
        let [came, eaten, spoiled, held, needed] = record.map(|name| series[name][k]);
        assert!((before + came - eaten - spoiled - held).abs() < 1e-6, "year {k}: {before} + {came} != {eaten} + {spoiled} + {held}");
        assert!(came > 0.0 && eaten <= needed + 1e-6, "year {k}");
        before = held;
    }
}

/// Long hunger is recorded: a band with nothing to gather goes past the starving line.
#[test]
fn unbroken_hunger_is_recorded() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let mut changed = serde_json::to_value(&ex).unwrap();
    changed["time"]["years"] = 1.into();
    changed["domains"]["industry"]["parameters"]["gather"]["per_day"] = 0.0.into();
    changed["domains"]["industry"]["parameters"]["fish_per_day"] = 0.0.into();
    changed["domains"]["industry"]["parameters"].as_object_mut().unwrap().remove("hunt");
    let record = ["hungry_stretch", "longest_stretch", "starving_q1", "starving_q2", "starving_q3", "starving_q4"];
    changed["indicators"]["record"] = serde_json::json!(record);
    let changed: Experiment = serde_json::from_value(changed).unwrap();
    let series = changed.run(&city, &changed.conditions()[0].clone(), 1, false).unwrap().indicators;
    let [mean, longest, q1, q2, q3, q4] = record.map(|name| series[name][0]);
    let starving = q1 + q2 + q3 + q4;
    assert!(starving > 0.0 && mean >= 1.0 && longest >= mean && longest <= 365.0, "{starving} {mean} {longest}");
}

/// Hunger makes illness deadlier where that is set, and kills directly only past its line;
/// smaller meals for the young leave less hunger.
#[test]
fn hunger_raises_illness_and_meals_grow_with_age() {
    let (ex, city) = load("experiments/foraging-band.json").unwrap();
    let run = |domain: &str, setting: &str, to: serde_json::Value| {
        let mut changed = serde_json::to_value(&ex).unwrap();
        changed["time"]["years"] = 8.into();
        changed["domains"][domain]["parameters"][setting] = to;
        let record = ["deaths_age", "deaths_hunger", "meals_needed"];
        changed["indicators"]["record"] = serde_json::json!(record);
        let changed: Experiment = serde_json::from_value(changed).unwrap();
        let condition = changed.conditions()[0].clone();
        let series = changed.run(&city, &condition, 1, false).unwrap().indicators;
        record.map(|name| series[name].iter().sum::<f64>())
    };
    let none = run("demography", "hunger_illness", 0.0.into());
    let much = run("demography", "hunger_illness", 20.0.into());
    assert!(much[0] > none[0], "{much:?} {none:?}");
    assert_eq!(run("demography", "starve_after", 1e9.into())[1], 0.0);
    let small = run("food", "meal_by_age", serde_json::json!([[0, 0.3], [18, 0.3]]));
    let big = run("food", "meal_by_age", serde_json::json!([[0, 1.0], [18, 1.0]]));
    assert!(small[2] < big[2], "{small:?} {big:?}");
}
