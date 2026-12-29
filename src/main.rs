mod bench;
mod domains;
mod engine;
mod experiment;
mod output;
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
    // "bench <experiment file>" times each module.
    if paths.first().is_some_and(|p| p == "bench") {
        let timed = paths.get(1).ok_or_else(|| "give an experiment file".to_string()).and_then(|p| load(p)).and_then(|(ex, city)| bench::run(&ex, &city));
        if let Err(e) = timed {
            eprintln!("{e}");
            std::process::exit(1);
        }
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
        for file in ["experiments/fishery.json", "experiments/minimal-city.json", "experiments/fishing-rules.json", "experiments/fishing-rules-ecology2.json", "experiments/migration.json", "experiments/cheating-screen.json", "experiments/values.json", "experiments/network.json", "experiments/households.json", "experiments/weather.json", "experiments/disasters.json", "experiments/politics.json", "experiments/institutions.json", "experiments/beliefs.json", "experiments/minds.json", "experiments/moods.json", "experiments/bonds.json", "experiments/violence.json", "experiments/whole.json", "experiments/level0.json"] {
            let (ex, city) = load(file).unwrap();
            for condition in ex.conditions() {
                let a = ex.run(&city, &condition, 7, false).unwrap();
                let b = ex.run(&city, &condition, 7, true).unwrap();
                assert_eq!((a.day, a.indicators), (b.day, b.indicators), "{file}");
            }
        }
    }

    /// Prints one line per experiment condition that changes if any result changes.
    /// Run with: cargo test --release fingerprint -- --ignored --nocapture
    #[test]
    #[ignore]
    fn fingerprint() {
        use std::hash::{Hash, Hasher};
        let mut files: Vec<_> = std::fs::read_dir("experiments").unwrap().map(|f| f.unwrap().path()).collect();
        files.sort();
        for file in files {
            let file = file.to_str().unwrap().replace('\\', "/");
            if file.contains("night-") {
                continue;
            }
            let (ex, city) = load(&file).unwrap();
            for (n, condition) in ex.conditions().into_iter().enumerate() {
                let run = ex.run(&city, &condition, 7, false).unwrap();
                let mut hash = std::collections::hash_map::DefaultHasher::new();
                serde_json::to_string(&run).unwrap().hash(&mut hash);
                println!("PRINT {file} {n} {:016x}", hash.finish());
            }
        }
    }
}
