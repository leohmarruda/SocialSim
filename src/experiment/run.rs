//! One replication of an experiment: the town is set up and run day by day.

use super::{City, Condition, Experiment, Stop};
use crate::domains;
use crate::engine::{self, step, Domain, Quantity, Rng, World};
use crate::indicators::Town;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub struct End {
    pub day: u32,
    pub reason: &'static str, // "time" or a stop condition
    pub notes: Vec<&'static str>, // what the domains saw, such as "starved"
}

#[derive(Serialize)]
pub struct Run {
    pub end: End,
    /// The day of each entry in the series.
    pub day: Vec<u32>,
    pub indicators: BTreeMap<String, Vec<f64>>,
    /// Which domain writes and reads each shared value.
    #[serde(skip)]
    pub wiring: BTreeMap<String, (Option<String>, Vec<String>)>,
    /// Seconds taken by each domain, and by the engine; never written to results.
    #[serde(skip)]
    pub cost: Vec<(String, f64)>,
    #[serde(skip)]
    pub person_days: u64,
    #[serde(skip)]
    pub seconds: f64,
    /// The family tree.
    pub people: Vec<engine::Member>,
}

impl Experiment {
    /// Builds every condition without running it, so that a mistake in any of them shows
    /// now and not hours into the experiment.
    pub fn check_conditions(&self, city: &City) -> Result<(), String> {
        for condition in self.conditions() {
            let fail = |e: String| format!("condition {condition:?}: {e}");
            let (world, mut domains, _) = self.assemble(city, &condition, false).map_err(fail)?;
            let now = Town::default().collect(&world, &mut domains);
            if let Some(wanted) = self.indicators.record.iter().find(|w| !now.iter().any(|i| i.0 == **w)) {
                return Err(fail(format!("no domain reports the indicator '{wanted}'")));
            }
        }
        Ok(())
    }

    pub fn run(&self, city: &City, condition: &Condition, seed: u64, reverse: bool) -> Result<Run, String> {
        self.run_watched(city, condition, seed, reverse, &mut |_| {})
    }

    /// The town and its domains, set up and ready for the first day.
    fn assemble(&self, city: &City, condition: &Condition, reverse: bool) -> Result<(World, Vec<Box<dyn Domain>>, Vec<String>), String> {
        if let Some(name) = self.domains.keys().find(|n| domains::FICTION.contains(&n.as_str())) {
            if !self.allow_fiction {
                return Err(format!("domain '{name}' is invented: set \"allow_fiction\": true to use it in a special experiment"));
            }
        }
        let quantities = city
            .quantities
            .iter()
            .map(|(name, q)| Quantity { name: name.clone(), stock: q.initial, sharing: q.sharing, edible: q.food, received: Vec::new() })
            .collect();
        let mut world = World::new(quantities, domains::vocabulary::VALUES, &domains::vocabulary::RELATIONS);
        for p in &city.people {
            world.add_person(p.sex, p.age, None);
        }
        let mut start = engine::Intents::default();
        for (name, &to) in &city.values {
            let id = world.value_named(name)?;
            start.set_city(id, to);
        }
        let families = self.settings(condition).get("demography").is_some_and(|c| c.parameters["founder_families"] == true);
        if families {
            domains::demography::found_families(&mut world, &mut start);
        }
        engine::settle_start(&mut world, start);

        let (mut list, mut names) = domains::assemble(&self.settings(condition), city.climate, self.ignore_events_below)?;
        if reverse {
            list.reverse();
            names.reverse();
        }
        for (d, name) in list.iter_mut().zip(&names) {
            world.declare_for(name);
            d.init(&mut world)?;
        }
        world.check()?;
        Ok((world, list, names))
    }

    /// The same run, showing the world to `watch` after each day. It can only look.
    pub fn run_watched(&self, city: &City, condition: &Condition, seed: u64, reverse: bool, watch: &mut dyn FnMut(&World)) -> Result<Run, String> {
        let (mut world, mut list, names) = self.assemble(city, condition, reverse)?;
        let rng = Rng(seed);
        let last = self.last_day();
        let mut run = Run { end: End { day: last, reason: "time", notes: Vec::new() }, day: Vec::new(), indicators: BTreeMap::new(), people: Vec::new(), wiring: world.wiring(), cost: Vec::new(), person_days: 0, seconds: 0.0 };
        let began = std::time::Instant::now();
        let mut town = Town::default();
        while world.day < last {
            step(&mut world, &mut list, &rng);
            watch(&world);
            let extinct = self.time.stop_when.iter().any(|s| matches!(s, Stop::Extinct))
                && world.living().next().is_none();
            if extinct {
                run.end = End { day: world.day, reason: "extinct", notes: Vec::new() };
            }
            if extinct || world.day == last || world.day % self.indicators.every_days == 0 {
                let now = town.collect(&world, &mut list);
                run.day.push(world.day);
                for wanted in &self.indicators.record {
                    let Some((_, value)) = now.iter().find(|i| i.0 == *wanted) else {
                        return Err(format!("no domain reports the indicator '{wanted}'"));
                    };
                    run.indicators.entry(wanted.clone()).or_default().push(*value);
                }
            }
            if extinct {
                break;
            }
        }
        run.end.notes = list.iter().filter_map(|d| d.explain(&world)).collect();
        run.end.notes.sort();
        run.people = world.register();
        run.seconds = began.elapsed().as_secs_f64();
        run.person_days = world.person_days;
        run.cost = names.iter().zip(&world.spent).map(|(n, d)| (n.to_string(), d.as_secs_f64())).collect();
        let inside: f64 = run.cost.iter().map(|c| c.1).sum();
        run.cost.push(("(engine)".into(), run.seconds - inside));
        Ok(run)
    }
}
