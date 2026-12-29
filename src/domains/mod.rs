//! One file per domain. To add one, write the file and name it in `build`.

mod demography;
mod ecology;
mod food;
mod housing;
mod industry;
mod people;

use crate::engine::Domain;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Makes a domain from its name and its part of the experiment file.
pub fn build(name: &str, settings: &Value) -> Result<Box<dyn Domain>, String> {
    fn read<T: DeserializeOwned>(name: &str, v: &Value) -> Result<T, String> {
        serde_json::from_value(v.clone()).map_err(|e| format!("domain '{name}': {e}"))
    }
    Ok(match name {
        "demography" => Box::new(demography::Demography::new(read(name, settings)?)),
        "ecology" => Box::new(ecology::Ecology::new(read(name, settings)?)),
        "food" => Box::new(food::Food::new(read(name, settings)?)),
        "housing" => Box::new(housing::Housing::new(read(name, settings)?)),
        "industry" => Box::new(industry::Industry::new(read(name, settings)?)),
        "people" => Box::new(people::People::new(read(name, settings)?)),
        _ => return Err(format!("there is no domain '{name}'")),
    })
}
