//! "bench <experiment file>": what each module costs. Runs one year of the experiment's
//! first condition on its town and on towns several times as large, on one core, and
//! prints microseconds per person and day for each module. The growth column is how cost
//! per person grows with town size: 0 means the module's cost is in proportion to the
//! population, 1 means it grows with its square.

use crate::experiment::{City, Experiment};

const SIZES: [usize; 2] = [1, 10];

pub fn run(ex: &Experiment, city: &City) -> Result<(), String> {
    let mut measured = Vec::new();
    for k in SIZES {
        let run = ex.measure(city, k)?;
        println!("town x{k}: {:.0} people on average, {:.1} s for one year", run.person_days as f64 / 365.0, run.seconds);
        measured.push(run);
    }
    let per = |m: usize, name: &str| {
        let run = &measured[m];
        let spent = run.cost.iter().find(|c| c.0 == name).map_or(0.0, |c| c.1);
        spent * 1e6 / run.person_days.max(1) as f64
    };
    let grown = measured[1].person_days as f64 / measured[0].person_days.max(1) as f64;
    let mut names: Vec<&str> = measured[1].cost.iter().map(|c| c.0.as_str()).collect();
    names.sort_by(|a, b| per(1, b).total_cmp(&per(1, a)));
    println!("\n{:<16}{:>14}{:>14}{:>9}", "module", "us, small", "us, large", "growth");
    for name in names {
        let (small, large) = (per(0, name), per(1, name));
        println!("{name:<16}{small:>14.3}{large:>14.3}{:>9.2}", (large / small.max(1e-9)).ln() / grown.ln());
    }
    Ok(())
}
