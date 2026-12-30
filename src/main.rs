mod bench;
mod domains;
mod engine;
mod experiment;
mod files;
mod indicators;
mod output;
mod report;
mod runner;
mod sustain;
mod trace;
mod tree;

use experiment::{City, Experiment};
use files::read_json;
use std::path::Path;

fn load(path: &str) -> Result<(Experiment, City), String> {
    let ex: Experiment = read_json(Path::new(path))?;
    ex.check()?;
    let city = read_json(Path::new(&ex.base_city))?;
    ex.check_conditions(&city).map_err(|e| format!("{path}: {e}"))?;
    Ok((ex, city))
}

/// The argument after the command, or what is missing.
fn first<'a>(args: &'a [String], wanted: &str) -> Result<&'a str, String> {
    args.first().map(String::as_str).ok_or_else(|| format!("give {wanted}"))
}

/// "tree <run file>" prints that run's family tree.
fn print_tree(args: &[String]) -> Result<(), String> {
    tree::show(first(args, "a run file")?)
}

/// "report <results folder>" writes report.html again from results.json.
fn rebuild_report(args: &[String]) -> Result<(), String> {
    let page = report::rebuild(first(args, "a results folder")?)?;
    println!("written to {}", page.display());
    Ok(())
}

/// "bench <experiment file> [sizes]" times each module.
fn time_modules(args: &[String]) -> Result<(), String> {
    let (ex, city) = load(first(args, "an experiment file")?)?;
    let mut sizes = args[1..]
        .iter()
        .map(|size| size.parse::<usize>().ok().filter(|&k| k > 0).ok_or_else(|| format!("'{size}' is not a size")))
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = vec![1, 10];
    }
    bench::run(&ex, &city, &sizes)
}

/// "trace <run file> [from_year to_year] [ids]" reruns a run and writes a page to inspect it.
fn trace_run(args: &[String]) -> Result<(), String> {
    let run = first(args, "a run file")?;
    let number = |k: usize| args[k].parse::<f64>().map_err(|_| format!("'{}' is not a year", args[k]));
    let years = if args.len() > 2 { Some((number(1)?, number(2)?)) } else { None };
    let people = args.get(3).map_or(Ok(Vec::new()), |ids| ids.split(',').map(|i| i.parse::<usize>().map_err(|_| format!("'{i}' is not an id"))).collect())?;
    println!("written to {}", trace::write(run, years, &people)?.display());
    Ok(())
}

/// "judge <results folders>" applies the sustainability test.
fn judge(folders: &[String]) -> Result<(), String> {
    for folder in folders {
        println!("== {folder}\n{}", sustain::assess(folder)?);
    }
    Ok(())
}

/// "estimate <experiment files>" says roughly how long they will take.
fn estimate(paths: &[String]) -> Result<(), String> {
    let mut sum = 0.0;
    for path in paths {
        let (seconds, runs, sample) = load(path).and_then(|(ex, city)| runner::estimate(&ex, &city))?;
        println!("{path}: about {:.1} min ({runs} runs, {sample} sampled)", seconds / 60.0);
        sum += seconds;
    }
    println!("in all: about {:.1} min", sum / 60.0);
    Ok(())
}

/// Runs the named experiments, or the minimal city.
fn run_experiments(mut paths: Vec<String>) -> Result<(), String> {
    if paths.is_empty() {
        paths.push("experiments/minimal-city.json".into());
    }
    // Check every file before running any, so a mistake does not surface hours later.
    let loaded = paths.iter().map(|p| load(p)).collect::<Result<Vec<_>, _>>()?;
    for (path, (ex, city)) in paths.iter().zip(loaded) {
        println!("== {path}");
        let folder = output::execute(path, &ex, &city, "results")?;
        println!("written to {}", folder.display());
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let done = match args.first().map(String::as_str) {
        Some("tree") => print_tree(rest),
        Some("report") => rebuild_report(rest),
        Some("bench") => time_modules(rest),
        Some("trace") => trace_run(rest),
        Some("judge") => judge(rest),
        Some("estimate") => estimate(rest),
        _ => run_experiments(args),
    };
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests;
