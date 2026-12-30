//! The domains of one town, made from an experiment's choices. Weather, disasters, politics,
//! water and burial of the dead are in every town, whether or not the experiment names them.

use super::burial::Burial;
use super::disasters::Disasters;
use super::politics::Politics;
use super::water::Water;
use super::weather::{Climate, Weather};
use super::{build, ecology};
use crate::engine::Domain;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// One domain's part of the experiment file.
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct DomainChoice {
    pub level: u8,
    pub parameters: Value,
}

/// Food that industry gathers must be grown by ecology, or it runs out and never returns.
fn gathered_food_grows(settings: &BTreeMap<String, DomainChoice>) -> Result<(), String> {
    for (from, verb) in [("/gather/food", "gathers"), ("/hunt/food", "hunts")] {
        let Some(food) = settings.get("industry").and_then(|c| c.parameters.pointer(from)).and_then(Value::as_str) else {
            continue;
        };
        if !settings.get("ecology").is_some_and(|c| ecology::grows(c.level, &c.parameters, food)) {
            return Err(format!("industry {verb} '{food}' but ecology does not grow it"));
        }
    }
    Ok(())
}

/// The domains and their names, in the order they run.
pub fn assemble(settings: &BTreeMap<String, DomainChoice>, climate: Climate, ignore_below: f64) -> Result<(Vec<Box<dyn Domain>>, Vec<String>), String> {
    let mut list: Vec<Box<dyn Domain>> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    let mut climate = serde_json::to_value(climate).map_err(|e| e.to_string())?;
    let mut harm = false;
    let mut response = 0.0;
    let mut politics = Value::Object(Default::default());
    gathered_food_grows(settings)?;
    let mut water = Value::Object(Default::default());
    let mut burial = Value::Object(Default::default());
    let mut simple: Vec<&str> = Vec::new(); // universal modules taken at level 0
    for (name, choice) in settings {
        let universal = ["weather", "disasters", "politics"].contains(&name.as_str());
        if ["water", "burial"].contains(&name.as_str()) && choice.level != 1 {
            return Err(format!("domain '{name}' has no level {}", choice.level));
        }
        if universal && choice.level > 1 {
            return Err(format!("domain '{name}' has no level {}", choice.level));
        }
        if universal && choice.level == 0 {
            list.push(build(name, 0, &choice.parameters)?);
            names.push(name);
            simple.push(name);
        } else if name == "disasters" {
            harm = choice.parameters["harm"].as_bool().ok_or("disasters needs \"harm\": true or false")?;
            response = choice.parameters["response_effect"].as_f64().unwrap_or(0.0);
        } else if name == "water" {
            water = choice.parameters.clone();
        } else if name == "burial" {
            burial = choice.parameters.clone();
        } else if name == "politics" {
            politics = choice.parameters.clone();
        } else if name == "weather" {
            // An experiment may change parts of the city's climate.
            for (key, value) in choice.parameters.as_object().ok_or("weather parameters must be an object")? {
                climate[key] = value.clone();
            }
        } else {
            list.push(build(name, choice.level, &choice.parameters)?);
            names.push(name);
        }
    }
    // Every city has weather, whether or not the experiment mentions it.
    let climate = serde_json::from_value(climate).map_err(|e| format!("weather: {e}"))?;
    if !simple.contains(&"weather") {
        list.push(Box::new(Weather::new(climate, ignore_below)));
        names.push("weather");
    }
    if !simple.contains(&"disasters") {
        list.push(Box::new(Disasters::new(climate, harm, response, ignore_below)));
        names.push("disasters");
    }
    if !simple.contains(&"politics") {
        let politics = serde_json::from_value(politics).map_err(|e| format!("politics: {e}"))?;
        list.push(Box::new(Politics::new(politics)));
        names.push("politics");
    }
    let water = serde_json::from_value(water).map_err(|e| format!("water: {e}"))?;
    list.push(Box::new(Water::new(water)));
    names.push("water");
    let burial = serde_json::from_value(burial).map_err(|e| format!("burial: {e}"))?;
    list.push(Box::new(Burial::new(burial)));
    names.push("burial");
    Ok((list, names.iter().map(|n| n.to_string()).collect()))
}
