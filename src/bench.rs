//! "bench <experiment file> [sizes]": what each module costs. Runs one year of the
//! experiment's first condition on its town made several times as large (sizes 1 and 10
//! unless given), on one core. After each size it prints microseconds per person and day
//! for each module, so an interrupted run keeps what it measured. The growth column is how
//! cost per person grows from the size before: 0 means the module's cost is in proportion
//! to the population, 1 means it grows with its square.

use crate::experiment::{City, Experiment, Run};

pub fn run(ex: &Experiment, city: &City, sizes: &[usize]) -> Result<(), String> {
    let mut before: Option<Run> = None;
    for &k in sizes {
        println!("\nmeasuring town x{k} ...");
        let run = ex.measure(city, k)?;
        println!("town x{k}: {:.0} people on average, {:.1} s for one year", run.person_days as f64 / 365.0, run.seconds);
        println!("at that speed, one run of 50 years takes {:.2} hours", run.seconds * 50.0 / 3600.0);
        table(before.as_ref(), &run);
        before = Some(run);
    }
    Ok(())
}

fn table(before: Option<&Run>, now: &Run) {
    let per = |run: &Run, name: &str| {
        let spent = run.cost.iter().find(|c| c.0 == name).map_or(0.0, |c| c.1);
        spent * 1e6 / run.person_days.max(1) as f64
    };
    let mut names: Vec<&str> = now.cost.iter().map(|c| c.0.as_str()).collect();
    names.sort_by(|a, b| per(now, b).total_cmp(&per(now, a)));
    println!("{:<34}{:>16}{:>9}", "module", "us/person/day", "growth");
    for name in names {
        let growth = before.map_or("-".to_string(), |small| {
            let grown = now.person_days as f64 / small.person_days.max(1) as f64;
            format!("{:.2}", (per(now, name) / per(small, name).max(1e-9)).ln() / grown.ln())
        });
        println!("{name:<34}{:>16.3}{growth:>9}", per(now, name));
    }
}
