//! The experiment file, and one replication of it.

use crate::domains::{self, disasters::Disasters, politics::Politics, weather::{Climate, Weather}};
use crate::engine::{self, step, Indicators, Quantity, Rng, Sex, Sharing, World};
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
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct City {
    people: Vec<Founder>,
    quantities: BTreeMap<String, Start>,
    #[serde(default)]
    values: BTreeMap<String, f64>, // starting city values, such as the number of houses
    #[serde(default)]
    climate: Climate, // the land, from which every city gets its weather
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Founder {
    sex: Sex,
    age: f64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Start {
    initial: f64,
    sharing: Sharing,
    #[serde(default)]
    food: bool, // people can eat it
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

    pub fn run(&self, city: &City, condition: &Condition, seed: u64, reverse: bool) -> Result<Run, String> {
        let quantities = city
            .quantities
            .iter()
            .map(|(name, q)| Quantity { name: name.clone(), stock: q.initial, sharing: q.sharing, edible: q.food, received: Vec::new() })
            .collect();
        let mut world = World::new(quantities);
        for p in &city.people {
            world.add_person(p.sex, p.age, None);
        }
        let mut start = engine::Intents::default();
        for (name, &to) in &city.values {
            let id = world.city_value(name);
            start.set_city(id, to);
        }
        engine::settle_start(&mut world, start);

        let mut list: Vec<Box<dyn engine::Domain>> = Vec::new();
        let mut climate = serde_json::to_value(city.climate).map_err(|e| e.to_string())?;
        let mut harm = false;
        let mut response = 0.0;
        let mut politics = Value::Object(Default::default());
        for (name, choice) in &self.settings(condition) {
            if name == "disasters" {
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
            }
        }
        // Every city has weather, whether or not the experiment mentions it.
        let climate = serde_json::from_value(climate).map_err(|e| format!("weather: {e}"))?;
        list.push(Box::new(Weather::new(climate, self.ignore_events_below)));
        list.push(Box::new(Disasters::new(climate, harm, response, self.ignore_events_below)));
        let politics = serde_json::from_value(politics).map_err(|e| format!("politics: {e}"))?;
        list.push(Box::new(Politics::new(politics)));
        if reverse {
            list.reverse();
        }
        for d in &mut list {
            d.init(&mut world)?;
        }

        let rng = Rng(seed);
        let last = self.last_day();
        let mut run = Run { end: End { day: last, reason: "time", notes: Vec::new() }, day: Vec::new(), indicators: BTreeMap::new(), people: Vec::new() };
        while world.day < last {
            step(&mut world, &mut list, &rng);
            let extinct = self.time.stop_when.iter().any(|s| matches!(s, Stop::Extinct))
                && world.living().next().is_none();
            if extinct {
                run.end = End { day: world.day, reason: "extinct", notes: Vec::new() };
            }
            if extinct || world.day == last || world.day % self.indicators.every_days == 0 {
                let mut now = Indicators::new();
                for d in &mut list {
                    d.report(&world, &mut now);
                }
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
        Ok(run)
    }
}
