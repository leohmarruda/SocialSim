//! Many runs at once, one thread per core.

use crate::experiment::{City, Condition, Experiment, Run};
use std::sync::atomic::{AtomicU64, Ordering};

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
///     time = runs in all x mean time of a sampled run / cores
///
/// The sample is spread over the conditions and runs on all cores at once, so sharing the
/// machine is counted. Writing the files is not, and a machine busy with something else
/// gives a different figure.
pub fn estimate(ex: &Experiment, city: &City) -> Result<(f64, usize, usize), String> {
    let all = ex.conditions();
    let cores = cores();
    let total = all.len() * ex.replications as usize;
    let sample = (4 * cores).min(total);
    let seconds: Result<Vec<f64>, String> = on_every_core(sample as u64, |i| {
        // Golden-ratio steps, so that no variable is sampled at one value only.
        let c = ((i as f64 * 0.618_033_988_749_895).fract() * all.len() as f64) as usize;
        ex.run(city, &all[c], ex.seed + i % ex.replications, false).map(|r| r.seconds)
    })
    .into_iter()
    .collect();
    let seconds = seconds?;
    let mean = seconds.iter().sum::<f64>() / sample.max(1) as f64;
    Ok((total as f64 * mean / cores as f64, total, sample))
}
