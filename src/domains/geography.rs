//! Geography, a stub: the town's terrain, its state, structure, use and occupation.
//!
//! Expected to cover, place by place:
//! - elevation: height, slope, low ground;
//! - water: rivers, lakes, coast, wells;
//! - vegetation and soil: forest, grassland, fields, bare ground;
//! - buildings and other structures: homes, public buildings, roads and paths;
//! - use and occupation: what each piece of land is used for, and who holds or occupies it;
//! - position: where places are, the distances between them, latitude and altitude, and
//!   neighbouring communities.
//!
//! Borders: `weather` is what the sky does from day to day; `disasters` act on this ground;
//! `ecology` owns how stocks regrow and are used up; `buildings` and `housing` own when
//! structures are built, what they do and how they decay. Geography holds where they are.
//! Today terrain features sit in each city's `climate` entry and in the `ecology` settings;
//! this module should become their one source. `movement` would read its distances.
//!
//! Space (2026-12-29): one map of tiles, used at two levels of detail.
//! "Places" is level 2, in geography/level2.rs. Level 1 below has no positions.
//! - without it, as now: no positions.
//! - places: terrain, buildings and people have tiles; places have a capacity; distance
//!   takes part of the day; crowding and crossing routes mean competition or encounters.
//!   A fire spreads tile to tile in short steps within its day, so it is known which
//!   buildings and people it reaches.
//! - physical: bodies and things move tile by tile in steps of seconds, cannot overlap
//!   and can collide. For chosen events or days, not for decades.
//! Both use the same map and positions, so a building that burns is the same building.
//!
//! Level 1: forest cover, the wood standing against what a fully forested town would hold.
//! As the forest is cut, floods come more often (needs harm from disasters to matter beyond
//! the count). The size of the effect is a guess. Elevation, water, soil, buildings and
//! land use are not modelled yet.
//!
//! Writes the city values "forest_cover" and "flood_risk" (times the usual chance).
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - height, slope, soil and streams on the map;
//! - roads and paths that shorten walking;
//! - land use that changes: clearing, fields, regrowth.

pub mod level2;

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    forest_wood: f64,        // standing wood that counts as fully forested
    bare_flood_factor: f64,  // flood chance with no forest, as times the usual
}

/// The wood standing, as a share of what a fully forested town would hold.
fn cover_of(wood: f64, forest_wood: f64) -> f64 {
    (wood / forest_wood).clamp(0.0, 1.0)
}

/// Flood chance, as times the usual, with this much forest left.
fn flood_risk_of(cover: f64, bare_flood_factor: f64) -> f64 {
    1.0 + (bare_flood_factor - 1.0) * (1.0 - cover)
}

pub struct Geography {
    set: Settings,
    wood: Id,
    cover: Id,
    flood_risk: Id,
    now: f64,
}

impl Geography {
    pub fn new(set: Settings) -> Self {
        Geography { set, wood: 0, cover: 0, flood_risk: 0, now: 1.0 }
    }
}

impl Domain for Geography {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.forest_wood <= 0.0 || self.set.bare_flood_factor < 1.0 {
            return Err("geography: forest_wood is above 0, bare_flood_factor at least 1".into());
        }
        self.wood = world.id("wood")?;
        self.cover = world.writes("forest_cover");
        self.flood_risk = world.writes("flood_risk");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.now = cover_of(world.quantities[self.wood].stock, self.set.forest_wood);
        out.set_city(self.cover, self.now);
        out.set_city(self.flood_risk, flood_risk_of(self.now, self.set.bare_flood_factor));
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("forest_cover".into(), self.now));
    }
}
