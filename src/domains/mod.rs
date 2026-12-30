//! One file per domain: level 1, with level 0 inside it. A level 2 is in `<domain>/level2.rs`.
//! `shared` holds what several domains read in the same way. To add a domain, write the file
//! and name it in `build`.

mod anthropology;
mod assembly;
mod association;
mod courts;
mod government;
mod police;
mod real_estate;
mod external_neighborhood_and_world;
mod habits;
mod knowledge_and_skills;
mod technology;
mod beliefs;
mod burial;
mod geography;
mod history;
mod supernatural;
mod innovation;
mod movement;
mod memory;
mod health;
mod energy;
mod economy;
mod customs;
mod culture_and_arts;
mod buildings;
mod shared;
pub mod demography;
pub mod disasters;
pub mod ecology;
mod food;
mod household;
mod housing;
mod industry;
mod institutions;
mod interaction;
mod law;
mod migration;
mod motivation;
mod people;
mod personality;
pub mod politics;
mod relationships;
mod values;
pub mod vocabulary;
mod violence;
mod water;
pub mod weather;

pub use assembly::{assemble, DomainChoice};

use crate::engine::Domain;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Modules with nothing real behind them. An experiment must ask for them by name of the
/// flag "allow_fiction".
pub const FICTION: [&str; 1] = ["supernatural"];

/// How well a domain level is supported, from 0 to 4 (the scale is in spec.md). A result
/// is no better supported than the weakest domain that shaped it. Raise a grade only when
/// the work for it has been done.
pub fn evidence(name: &str, level: u8) -> u8 {
    match (name, level) {
        // Built on sources known from summaries only.
        ("values", 0 | 1) | ("food", _) | ("law", 2) => 1,
        _ => 0,
    }
}

/// Makes a domain from its name and its part of the experiment file.
pub fn build(name: &str, level: u8, settings: &Value) -> Result<Box<dyn Domain>, String> {
    fn read<T: DeserializeOwned>(name: &str, v: &Value) -> Result<T, String> {
        serde_json::from_value(v.clone()).map_err(|e| format!("domain '{name}': {e}"))
    }
    if level == 0 {
        return Ok(match name {
            "demography" => Box::new(demography::level0::Level0::new(read(name, settings)?)),
            "disasters" => Box::new(disasters::level0::Level0::new(read(name, settings)?)),
            "ecology" => Box::new(ecology::level0::Level0::new(read(name, settings)?)),
            "external_neighborhood_and_world" => Box::new(external_neighborhood_and_world::level0::Level0::new(read(name, settings)?)),
            "habits" => Box::new(habits::level0::Level0::new(read(name, settings)?)),
            "knowledge_and_skills" => Box::new(knowledge_and_skills::level0::Level0::new(read(name, settings)?)),
            "technology" => Box::new(technology::level0::Level0::new(read(name, settings)?)),
            "energy" => Box::new(energy::level0::Level0::new(read(name, settings)?)),
            "food" => Box::new(food::level0::Level0::new(read(name, settings)?)),
            "health" => Box::new(health::level0::Level0::new(read(name, settings)?)),
            "housing" => Box::new(housing::level0::Level0::new(read(name, settings)?)),
            "industry" => Box::new(industry::level0::Level0::new(read(name, settings)?)),
            "innovation" => Box::new(innovation::level0::Level0::new(read(name, settings)?)),
            "interaction" => Box::new(interaction::level0::Level0::new(read(name, settings)?)),
            "law" => Box::new(law::level0::Level0::new(read(name, settings)?)),
            "migration" => Box::new(migration::level0::Level0::new(read(name, settings)?)),
            "politics" => Box::new(politics::level0::Level0::new(read(name, settings)?)),
            "relationships" => Box::new(relationships::level0::Level0::new(read(name, settings)?)),
            "values" => Box::new(values::level0::Level0::new(read(name, settings)?)),
            "weather" => Box::new(weather::level0::Level0::new(read(name, settings)?)),
            _ => return Err(format!("domain '{name}' has no level 0: leave it out")),
        });
    }
    if level != 1 {
        return match (name, level) {
            ("demography", 2) => Ok(Box::new(demography::Demography::level2(read(name, settings)?))),
            ("geography", 2) => Ok(Box::new(geography::level2::Level2::new(read(name, settings)?))),
            ("values", 2) => Ok(Box::new(values::level2::Level2::new(read(name, settings)?))),
            ("economy", 2) => Ok(Box::new(economy::Economy::market(read(name, settings)?))),
            ("association", 2) => Ok(Box::new(association::level2::Level2::new(read(name, settings)?))),
            ("government", 2) => Ok(Box::new(government::level2::Level2::new(read(name, settings)?))),
            ("motivation", 2) => Ok(Box::new(motivation::level2::Level2::new(read(name, settings)?))),
            ("food", 2) => Ok(Box::new(food::level2::Level2::new(read(name, settings)?))),
            ("law", 2) => Ok(Box::new(law::Law::enforcement(read(name, settings)?))),
            ("ecology", 2) => Ok(Box::new(ecology::level2::Level2::new(read(name, settings)?))),
            _ => Err(format!("domain '{name}' has no level {level}")),
        };
    }
    Ok(match name {
        "demography" => Box::new(demography::Demography::new(read(name, settings)?)?),
        "ecology" => Box::new(ecology::Ecology::new(read(name, settings)?)),
        "food" => Box::new(food::Food::new(read(name, settings)?)),
        "housing" => Box::new(housing::Housing::new(read(name, settings)?)),
        "household" => Box::new(household::Household::new(read(name, settings)?)),
        "institutions" => Box::new(institutions::Institutions::new(read(name, settings)?)),
        "industry" => Box::new(industry::Industry::new(read(name, settings)?)),
        "law" => Box::new(law::Law::new(read(name, settings)?)),
        "values" => Box::new(values::Values::new(read(name, settings)?)),
        "violence" => Box::new(violence::Violence::new(read(name, settings)?)),
        "personality" => Box::new(personality::Personality::new(read(name, settings)?)),
        "motivation" => Box::new(motivation::Motivation::new(read(name, settings)?)),
        "migration" => Box::new(migration::Migration::new(read(name, settings)?)),
        "buildings" => Box::new(buildings::Buildings::new(read(name, settings)?)),
        "culture_and_arts" => Box::new(culture_and_arts::CultureAndArts::new(read(name, settings)?)),
        "customs" => Box::new(customs::Customs::new(read(name, settings)?)),
        "external_neighborhood_and_world" => Box::new(external_neighborhood_and_world::Outside::new(read(name, settings)?)),
        "habits" => Box::new(habits::Habits::new(read(name, settings)?)),
        "knowledge_and_skills" => Box::new(knowledge_and_skills::Knowledge::new(read(name, settings)?)),
        "technology" => Box::new(technology::Technology::new(read(name, settings)?)),
        "economy" => Box::new(economy::Economy::new(read(name, settings)?)),
        "energy" => Box::new(energy::Energy::new(read(name, settings)?)),
        "health" => Box::new(health::Health::new(read(name, settings)?)),
        "memory" => Box::new(memory::Memory::new(read(name, settings)?)),
        "movement" => Box::new(movement::Movement::new(read(name, settings)?)),
        "beliefs" => Box::new(beliefs::Beliefs::new(read(name, settings)?)),
        "interaction" => Box::new(interaction::Interaction::new(read(name, settings)?)),
        "relationships" => Box::new(relationships::Relationships::new(read(name, settings)?)),
        "anthropology" => Box::new(anthropology::Anthropology::new(read(name, settings)?)),
        "geography" => Box::new(geography::Geography::new(read(name, settings)?)),
        "history" => Box::new(history::History::new(read(name, settings)?)),
        "supernatural" => Box::new(supernatural::Supernatural::new(read(name, settings)?)),
        "innovation" => Box::new(innovation::Innovation::new(read(name, settings)?)),
        "police" => Box::new(police::Police::new(read(name, settings)?)),
        "courts" => Box::new(courts::Courts::new(read(name, settings)?)),
        "government" => Box::new(government::Government::new(read(name, settings)?)),
        "association" => Box::new(association::Association::new(read(name, settings)?)),
        "real_estate" => Box::new(real_estate::RealEstate::new(read(name, settings)?)),
        "people" => Box::new(people::People::new(read(name, settings)?)),
        _ => return Err(format!("there is no domain '{name}'")),
    })
}
