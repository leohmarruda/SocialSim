//! The experiment file, and one replication of it.

use crate::domains::{self, disasters::Disasters, politics::Politics, weather::{Climate, Weather}};
use crate::indicators::Town;
use crate::engine::{self, step, Quantity, Rng, Sex, Sharing, World};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Experiment {
    pub name: String,
    pub description: String,
    pub prompt: String, // recorded, never run
    pub base_city: String,
    pub domains: BTreeMap<String, DomainChoice>,
    /// Invented modules (the supernatural) are refused unless an experiment sets this.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    allow_fiction: bool,
    pub variables: Vec<Variable>,
    #[serde(default)]
    design: Design,
    pub time: Time,
    /// Disasters and hurricanes with a lower yearly chance than this do not happen.
    #[serde(default = "rare")]
    ignore_events_below: f64,
    pub indicators: Record,
    pub replications: u64,
    pub seed: u64,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct DomainChoice {
    level: u8,
    parameters: Value,
}

/// Which combinations of the variables are run.
#[derive(Deserialize, Serialize, Clone, Copy, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Design {
    /// Every combination.
    #[default]
    Grid,
    /// The file's own values, then each variable's values one at a time.
    OneAtATime,
}

fn rare() -> f64 {
    0.001
}

/// A parameter, written "domain.parameter" or "domain.group.parameter", and the values to try.
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Variable {
    path: String,
    values: Vec<Value>,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Time {
    years: u32,
    stop_when: Vec<Stop>,
}

#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Extinct,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Record {
    every_days: u32,
    record: Vec<String>,
}

/// The starting population and territory.
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct City {
    people: Vec<Founder>,
    quantities: BTreeMap<String, Start>,
    #[serde(default)]
    values: BTreeMap<String, f64>, // starting city values, such as the number of houses
    #[serde(default)]
    climate: Climate, // the land, from which every city gets its weather
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
struct Founder {
    sex: Sex,
    age: f64,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
struct Start {
    initial: f64,
    sharing: Sharing,
    #[serde(default)]
    food: bool, // people can eat it
}

/// Food that industry gathers must be grown by ecology, or it runs out and never returns.
fn gathered_food_grows(settings: &BTreeMap<String, DomainChoice>) -> Result<(), String> {
    let Some(food) = settings.get("industry").and_then(|c| c.parameters.pointer("/gather/food")).and_then(Value::as_str) else {
        return Ok(());
    };
    let grown = settings.get("ecology").is_some_and(|c| match c.level {
        0 => c.parameters["per_day"].get(food).is_some(),
        1 => c.parameters.get(food).is_some(),
        _ => c.parameters.pointer("/wild/quantity").and_then(Value::as_str) == Some(food),
    });
    if grown { Ok(()) } else { Err(format!("industry gathers '{food}' but ecology does not grow it")) }
}

fn pointer(path: &str) -> String {
    format!("/{}", path.replace('.', "/"))
}

/// One combination of variable values.
pub type Condition = BTreeMap<String, Value>;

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
    pub fn check(&self) -> Result<(), String> {
        if self.name.is_empty() || !self.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err("'name' may only hold letters, digits, '-' and '_'".into());
        }
        if self.replications == 0 || self.indicators.every_days == 0 {
            return Err("'replications' and 'every_days' must be at least 1".into());
        }
        for v in &self.variables {
            let known = v.path.split_once('.').is_some_and(|(d, p)| {
                self.domains.get(d).is_some_and(|c| c.parameters.pointer(&pointer(p)).is_some())
            });
            if !known || v.values.is_empty() {
                return Err(format!("variable '{}' needs values and must name a listed parameter", v.path));
            }
        }
        Ok(())
    }

    /// The evidence grade of each domain the experiment names; weather, disasters and
    /// politics, which every city has, are grade 0.
    pub fn evidence(&self) -> BTreeMap<String, u8> {
        let mut all: BTreeMap<String, u8> = ["weather", "disasters", "politics"].map(|n| (n.to_string(), 0)).into();
        all.extend(self.domains.iter().map(|(n, c)| (n.clone(), domains::evidence(n, c.level))));
        all
    }

    pub fn every_days(&self) -> u32 {
        self.indicators.every_days
    }

    pub fn last_day(&self) -> u32 {
        365 * self.time.years
    }

    pub fn conditions(&self) -> Vec<Condition> {
        if self.design == Design::OneAtATime {
            return self.screening();
        }
        self.variables.iter().fold(vec![Condition::new()], |so_far, v| {
            so_far
                .iter()
                .flat_map(|c| {
                    v.values.iter().map(|value| {
                        let mut c = c.clone();
                        c.insert(v.path.clone(), value.clone());
                        c
                    })
                })
                .collect()
        })
    }

    fn screening(&self) -> Vec<Condition> {
        let base: Condition = self
            .variables
            .iter()
            .map(|v| {
                let (d, p) = v.path.split_once('.').expect("checked");
                let value = self.domains[d].parameters.pointer(&pointer(p)).expect("checked");
                (v.path.clone(), value.clone())
            })
            .collect();
        let mut all = vec![base.clone()];
        for v in &self.variables {
            for value in v.values.iter().filter(|&x| *x != base[&v.path]) {
                let mut c = base.clone();
                c.insert(v.path.clone(), value.clone());
                all.push(c);
            }
        }
        all
    }

    /// The domain settings with the condition's values put in.
    pub fn settings(&self, condition: &Condition) -> BTreeMap<String, DomainChoice> {
        let mut domains = self.domains.clone();
        for (path, value) in condition {
            let (d, p) = path.split_once('.').expect("checked");
            let parameters = &mut domains.get_mut(d).expect("checked").parameters;
            *parameters.pointer_mut(&pointer(p)).expect("checked") = value.clone();
        }
        domains
    }

    /// One year of the first condition, on a town `k` times the size with as much more
    /// of everything, for timing.
    pub fn measure(&self, city: &City, k: usize) -> Result<Run, String> {
        let mut city = city.clone();
        city.people = city.people.iter().cloned().cycle().take(city.people.len() * k).collect();
        city.quantities.values_mut().for_each(|q| q.initial *= k as f64);
        city.values.iter_mut().filter(|v| v.0 == "houses").for_each(|v| *v.1 *= k as f64);
        let mut ex = self.clone();
        ex.time.years = 1;
        for land in ["/hectares", "/wild/hectares"] {
            if let Some(x) = ex.domains.get_mut("ecology").and_then(|c| c.parameters.pointer_mut(land)) {
                *x = (x.as_f64().unwrap_or(0.0) * k as f64).into();
            }
        }
        // Limits on the whole town's catch grow with it.
        for (domain, name) in [("industry", "daily_quota"), ("politics", "start_quota")] {
            if let Some(limit) = ex.domains.get_mut(domain).and_then(|c| c.parameters.get_mut(name)) {
                if let Some(x) = limit.as_f64() {
                    *limit = (x * k as f64).into();
                }
            }
        }
        let mut condition = self.conditions().swap_remove(0);
        condition.remove("ecology.hectares");
        ex.run(&city, &condition, ex.seed, false)
    }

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
    #[allow(clippy::type_complexity)]
    fn assemble(&self, city: &City, condition: &Condition, reverse: bool) -> Result<(World, Vec<Box<dyn engine::Domain>>, Vec<String>), String> {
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
        engine::settle_start(&mut world, start);

        let mut list: Vec<Box<dyn engine::Domain>> = Vec::new();
        let mut names: Vec<&str> = Vec::new();
        let mut climate = serde_json::to_value(city.climate).map_err(|e| e.to_string())?;
        let mut harm = false;
        let mut response = 0.0;
        let mut politics = Value::Object(Default::default());
        let settings = self.settings(condition);
        gathered_food_grows(&settings)?;
        let mut simple: Vec<&str> = Vec::new(); // universal modules taken at level 0
        for (name, choice) in &settings {
            if choice.level == 0 && ["weather", "disasters", "politics"].contains(&name.as_str()) {
                list.push(domains::build(name, 0, &choice.parameters)?);
                names.push(name);
                simple.push(name);
            } else if name == "disasters" {
                harm = choice.parameters["harm"].as_bool().ok_or("disasters needs \"harm\": true or false")?;
                response = choice.parameters["response_effect"].as_f64().unwrap_or(0.0);
            } else if name == "politics" {
                politics = choice.parameters.clone();
            } else if name == "weather" {
                // An experiment may change parts of the city's climate.
                for (key, value) in choice.parameters.as_object().ok_or("weather parameters must be an object")? {
                    climate[key] = value.clone();
                }
            } else {
                list.push(domains::build(name, choice.level, &choice.parameters)?);
                names.push(name);
            }
        }
        // Every city has weather, whether or not the experiment mentions it.
        let climate = serde_json::from_value(climate).map_err(|e| format!("weather: {e}"))?;
        if !simple.contains(&"weather") {
            list.push(Box::new(Weather::new(climate, self.ignore_events_below)));
            names.push("weather");
        }
        if !simple.contains(&"disasters") {
            list.push(Box::new(Disasters::new(climate, harm, response, self.ignore_events_below)));
            names.push("disasters");
        }
        if !simple.contains(&"politics") {
            let politics = serde_json::from_value(politics).map_err(|e| format!("politics: {e}"))?;
            list.push(Box::new(Politics::new(politics)));
            names.push("politics");
        }
        if reverse {
            list.reverse();
            names.reverse();
        }
        for (d, name) in list.iter_mut().zip(&names) {
            world.declare_for(name);
            d.init(&mut world)?;
        }
        world.check()?;
        let names = names.iter().map(|n| n.to_string()).collect();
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
