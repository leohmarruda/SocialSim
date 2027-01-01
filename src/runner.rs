//! Many runs at once, one thread per core.

use crate::experiment::{City, Condition, Experiment, Run};
use crate::output::write_run;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// `job` for every number below `count`, the results in that order.
fn on_every_core<T: Send>(count: u64, job: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let next = AtomicU64::new(0);
    let mut done: Vec<(u64, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..cores())
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            return mine;
                        }
                        mine.push((i, job(i)));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().expect("a run panicked")).collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// All replications of one condition, in seed order.
pub fn replicate(ex: &Experiment, city: &City, condition: &Condition) -> Result<Vec<Run>, String> {
    on_every_core(ex.replications, |r| ex.run(city, condition, ex.seed + r, false)).into_iter().collect()
}

/// A rough figure for how long an experiment will take, in seconds, from a small sample:
///
///     time = sum over conditions of (rounds x mean time of a sampled run of that condition)
///            + runs in all x mean time to write a run's file
///     rounds = replications / cores, rounded up
///
/// Rounds, because conditions run one after another and each waits for its last run, so
/// cores left over in the last round stand idle. The files are written one at a time; the
/// sampled runs are written to a folder that is removed afterwards. The sample is spread
/// over the conditions and runs on all cores at once, so sharing the machine is counted.
/// The summaries and the report are not counted, and a machine busy with something else
/// gives a different figure.
pub fn estimate(ex: &Experiment, city: &City) -> Result<(f64, usize, usize), String> {
    let all = ex.conditions();
    let cores = cores();
    let total = all.len() * ex.replications as usize;
    let sample = (4 * cores).min(total);
    // Golden-ratio steps, so that no variable is sampled at one value only.
    let condition_of = |i: u64| ((i as f64 * 0.618_033_988_749_895).fract() * all.len() as f64) as usize;
    let runs: Vec<Run> = on_every_core(sample as u64, |i| {
        ex.run(city, &all[condition_of(i)], ex.seed + i % ex.replications, false)
    })
    .into_iter()
    .collect::<Result<_, _>>()?;

    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len().max(1) as f64;
    let overall = mean(&runs.iter().map(|r| r.seconds).collect::<Vec<_>>());
    let rounds = (ex.replications as usize).div_ceil(cores) as f64;
    let running: f64 = (0..all.len())
        .map(|c| {
            let of_c: Vec<f64> =
                runs.iter().enumerate().filter(|(i, _)| condition_of(*i as u64) == c).map(|(_, r)| r.seconds).collect();
            // A condition the sample missed is taken to be like the others.
            rounds * if of_c.is_empty() { overall } else { mean(&of_c) }
        })
        .sum();

    let folder = std::env::temp_dir().join(format!("socialsim-estimate-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let start = Instant::now();
    let written = runs.iter().enumerate().try_for_each(|(i, run)| {
        let condition = &all[condition_of(i as u64)];
        let seed = ex.seed + i as u64 % ex.replications;
        write_run(&folder, &format!("r{i}"), ex, condition, seed, &ex.settings(condition), run)
    });
    let writing = start.elapsed().as_secs_f64() / sample.max(1) as f64;
    std::fs::remove_dir_all(&folder).map_err(|e| e.to_string())?;
    written?;

    Ok((running + total as f64 * writing, total, sample))
}
