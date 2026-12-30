//! The experiment file and the city file, and the conditions an experiment asks for.

mod run;
mod scale;
pub use run::Run;

use crate::domains::{self, weather::Climate, DomainChoice};
use crate::engine::{Sex, Sharing};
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

fn pointer(path: &str) -> String {
    format!("/{}", path.replace('.', "/"))
}

/// One combination of variable values.
pub type Condition = BTreeMap<String, Value>;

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
}
