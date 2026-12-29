mod domains;
mod engine;
mod experiment;
mod output;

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

    #[test]
    fn domain_order_does_not_change_results() {
        for file in ["experiments/fishery.json", "experiments/minimal-city.json", "experiments/fishing-rules.json", "experiments/fishing-rules-ecology2.json", "experiments/migration.json", "experiments/cheating-screen.json", "experiments/morals.json", "experiments/network.json"] {
            let (ex, city) = load(file).unwrap();
            for condition in ex.conditions() {
                let a = ex.run(&city, &condition, 7, false).unwrap();
                let b = ex.run(&city, &condition, 7, true).unwrap();
                assert_eq!((a.day, a.indicators), (b.day, b.indicators), "{file}");
            }
        }
    }
}
