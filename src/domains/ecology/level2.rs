//! Ecology, level 2. Fish are born, take time to mature and die; breeding follows the
//! seasons, good and bad years differ, and scarce fish are harder to catch.
//! Wood still regrows as at level 1.
//!
//! Optionally ("wild") the land also carries wild food, one mixed stock measured in meals.
//! It grows with the land's size and the season, more slowly when picked low, and never
//! stops growing altogether, since roots and seeds stay behind.
//!
//! Production depends on the water: its size, and whether it is a lake or a river. A river
//! loses some young downstream and receives some adults from upstream. The starting number
//! of fish follows from the size, replacing the city's figure.
//!
//! Also optionally ("game"), animals to hunt, grown in the same way as wild food. And with
//! "camps" the town has that many patches of land, each with its own wild food and game:
//! when the food around it runs low it moves to the richest other patch, which takes a day
//! in which nobody works.
//!
//! With "walk" gathering and hunting ground empties from the camp outward: the less of a
//! patch's stock is left, the farther its edge is, and a walk longer than the one already in
//! the yields comes out of the day on food. Each patch is a circle of its own size, with the
//! camp in the middle. Fishing is not affected.
//!
//! The shared quantity "fish" is the adults, which can be caught. The young are private.
//!
//! Not modelled yet (stubs): soil and its fertility; kinds of plants and trees, seeds and
//! weeds; crops and farming; farm animals and pets; kinds of game; pollution,
//! drinking water; how weather affects growth.
//!
//! Future ideas:
//! - fish of different ages and sizes, so that what is caught matters;
//! - a second species as predator or prey;
//! - pollution from the town.

use crate::domains::ecology::Growth;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::collections::VecDeque;
use std::f64::consts::TAU;

const YEAR_STREAM: u64 = 6;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fish {
    birth_rate: f64,       // young per adult per day, when adults are few
    death_rate: f64,       // share of adults dying each day
    per_hectare: f64,      // adults an unfished lake holds per hectare in an average year
    maturation_days: u32,  // time from birth to being catchable
    season_strength: f64,  // 0 breeds evenly; 1 stops breeding in the low season
    year_noise: f64,       // how much good and bad years differ
    mate_limit: f64,       // below about this many adults per hectare, breeding fails
    full_catch_above: f64, // with fewer adults per hectare than this, catches shrink in proportion
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Water {
    Lake,
    River,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct River {
    young_lost: f64,          // share of young carried away
    arrivals_per_hectare: f64, // adults a day from upstream into an empty stretch
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wild {
    quantity: String,    // the city's quantity that holds it
    hectares: f64,       // land the town gathers on
    per_hectare: f64,    // meals an unpicked hectare holds in an average season
    rate: f64,           // regrowth per day, when little is missing
    season_strength: f64, // 0 grows evenly; 1 stops growing in the low season
    seed_share: f64,     // growth never falls below that of this share of a full stock
    full_below: f64,     // under this share of a full stock, a day's gathering brings less
}

impl Wild {
    fn full(&self) -> f64 {
        self.per_hectare * self.hectares
    }

    fn grown(&self, stock: f64, day: u32) -> f64 {
        let full = self.full();
        if full <= 0.0 {
            return 0.0;
        }
        let season = 1.0 + self.season_strength * (TAU * (day % 365) as f64 / 365.0).sin();
        self.rate * season.max(0.0) * stock.max(self.seed_share * full) * (1.0 - stock / full).max(0.0)
    }

    /// The share of a full day's takings that this stock allows.
    fn available(&self, stock: f64) -> f64 {
        if self.full() > 0.0 { (stock / (self.full_below * self.full())).min(1.0) } else { 0.0 }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Walk {
    speed_km_h: f64,
    day_hours: f64, // hours a day spent getting food, walking included
    /// The round trip of the people whose food brought in the yields come from. Walking up
    /// to this far is therefore already counted.
    source_round_trip_km: f64,
}

impl Walk {
    /// The share of the source's takings left after walking to the food, and the round trip.
    fn to(&self, land: &Wild, stock: f64) -> (f64, f64) {
        let radius = (land.hectares / 100.0 / std::f64::consts::PI).sqrt(); // km
        let emptied = (1.0 - stock / land.full()).clamp(0.0, 1.0);
        let round_trip = 2.0 * radius * emptied.sqrt();
        let hours = |km: f64| self.day_hours - km / self.speed_km_h;
        let share = hours(round_trip.max(self.source_round_trip_km)) / hours(self.source_round_trip_km);
        (share.max(0.0), round_trip)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Camps {
    number: usize,
    move_below: f64, // move when the wild food here is under this share of a full patch
    /// Also move when only the game here is under that share, but then only to a camp
    /// where neither is, so that the band does not wander between poor camps.
    #[serde(default)]
    for_game: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default)]
    wild: Option<Wild>,
    #[serde(default)]
    game: Option<Wild>,
    #[serde(default)]
    camps: Option<Camps>,
    #[serde(default)]
    walk: Option<Walk>,
    water: Water,
    hectares: f64,
    start_share: f64, // fish at the start, as a share of what the water holds
    river: River,     // used only when the water is a river
    fish: Fish,
    wood: Growth,
}

pub struct Level2 {
    set: Settings,
    fish: Id,
    wood: Id,
    availability: Id,
    wild: Id,
    wild_availability: Id,
    game: Id,
    game_availability: Id,
    moving: Id,
    elsewhere: Vec<[f64; 2]>, // wild food and game at the other camps
    leaving: bool,            // the move happens today
    moves: u32,
    young: VecDeque<f64>, // one entry per day of birth, oldest first
    ran_out: bool,        // the fish fell below 1% of capacity at some point
    walked: f64,          // km of round trip to wild food, summed over the days since the last record
    walk_days: u32,
}

impl Level2 {
    pub fn new(set: Settings) -> Self {
        Level2 { set, fish: 0, wood: 0, availability: 0, wild: 0, wild_availability: 0, game: 0, game_availability: 0, moving: 0, elsewhere: Vec::new(), leaving: false, moves: 0, young: VecDeque::new(), ran_out: false, walked: 0.0, walk_days: 0 }
    }
}

impl Domain for Level2 {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.wood = world.id("wood")?;
        self.availability = world.writes("fish_availability");
        if let Some(w) = &self.set.wild {
            self.wild = world.id(&w.quantity)?;
            self.wild_availability = world.writes("wild_availability");
            world.quantities[self.wild].stock = w.full();
        }
        if let Some(g) = &self.set.game {
            self.game = world.id(&g.quantity)?;
            self.game_availability = world.writes("game_availability");
            world.quantities[self.game].stock = g.full();
        }
        if let Some(c) = &self.set.camps {
            let Some(w) = &self.set.wild else { return Err("camps need wild food to move for".into()) };
            self.moving = world.writes("moving_camp");
            let full = [w.full(), self.set.game.as_ref().map_or(0.0, Wild::full)];
            self.elsewhere = vec![full; c.number.saturating_sub(1)];
        }
        if let Some(w) = &self.set.walk {
            let counted = w.speed_km_h > 0.0 && w.source_round_trip_km >= 0.0 && w.source_round_trip_km < w.speed_km_h * w.day_hours;
            if !counted || self.set.wild.as_ref().is_none_or(|l| l.full() <= 0.0) {
                return Err("walk needs wild food land, and a source round trip shorter than the day allows".into());
            }
        }
        let f = &self.set.fish;
        world.quantities[self.fish].stock = self.set.start_share * f.per_hectare * self.set.hectares;
        // Start with a pipeline of young that replaces the adults who die.
        let daily = world.quantities[self.fish].stock * f.death_rate;
        self.young = std::iter::repeat_n(daily, f.maturation_days as usize).collect();
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let f = &self.set.fish;
        let adults = world.quantities[self.fish].stock;

        let season = 1.0 + f.season_strength * (TAU * (world.day % 365) as f64 / 365.0).sin();
        // One draw per year, the same all year (Box-Muller).
        let year = world.day / 365;
        let (a, b) = (rng.draw(YEAR_STREAM, 0, year), rng.draw(YEAR_STREAM, 1, year));
        let normal = (-2.0 * (1.0 - a).ln()).sqrt() * (TAU * b).cos();
        let luck = (f.year_noise * normal - f.year_noise * f.year_noise / 2.0).exp();
        // Crowding lowers births (Beverton-Holt); very few adults rarely meet (Allee effect).
        let (ha, river) = (self.set.hectares, self.set.water == Water::River);
        let capacity = f.per_hectare * ha;
        let crowding = (f.birth_rate / f.death_rate - 1.0) / capacity;
        let meeting = if adults > 0.0 { adults / (adults + f.mate_limit * ha) } else { 0.0 };
        let born = f.birth_rate * adults / (1.0 + crowding * adults) * season.max(0.0) * luck * meeting;

        let kept = if river { 1.0 - self.set.river.young_lost } else { 1.0 };
        self.ran_out |= adults < 0.01 * capacity;
        self.young.push_back(born * kept);
        let matured = self.young.pop_front().unwrap_or(0.0);
        let upstream = if river { self.set.river.arrivals_per_hectare * ha * (1.0 - adults / capacity).max(0.0) } else { 0.0 };
        out.add(self.fish, matured + upstream - f.death_rate * adults);
        out.set_city(self.availability, (adults / (f.full_catch_above * ha)).min(1.0));

        let wood = world.quantities[self.wood].stock;
        out.add(self.wood, self.set.wood.grown(wood));

        let day = world.day;
        let lands = [(&self.set.wild, self.wild, self.wild_availability), (&self.set.game, self.game, self.game_availability)];
        for (k, (land, id, availability)) in lands.into_iter().enumerate() {
            let Some(l) = land else { continue };
            let stock = world.quantities[id].stock;
            out.add(id, l.grown(stock, day));
            let mut share = l.available(stock);
            if let Some(w) = self.set.walk.as_ref().filter(|_| l.full() > 0.0) {
                let (left, round_trip) = w.to(l, stock);
                share *= left;
                if k == 0 {
                    self.walked += round_trip;
                    self.walk_days += 1;
                }
            }
            out.set_city(availability, share);
            for patch in &mut self.elsewhere {
                patch[k] += l.grown(patch[k], day);
            }
        }
        if let (Some(c), Some(w)) = (&self.set.camps, &self.set.wild) {
            let here = world.quantities[self.wild].stock;
            let best = (0..self.elsewhere.len()).max_by(|&a, &b| self.elsewhere[a][0].total_cmp(&self.elsewhere[b][0]));
            let mut better = best.filter(|&b| self.elsewhere[b][0] > here);
            let low = here < c.move_below * w.full();
            if let Some(g) = self.set.game.as_ref().filter(|g| c.for_game && !low && world.quantities[self.game].stock < c.move_below * g.full()) {
                let enough = |p: &[f64; 2]| p[0] >= c.move_below * w.full() && p[1] >= c.move_below * g.full();
                better = (0..self.elsewhere.len()).filter(|&p| enough(&self.elsewhere[p])).max_by(|&a, &b| self.elsewhere[a][1].total_cmp(&self.elsewhere[b][1]));
            } else if !low && !self.leaving {
                better = None;
            }
            let leaving = !self.leaving && better.is_some();
            // Decided a day ahead, so that nothing is being gathered when the camp moves.
            if let (true, Some(b)) = (self.leaving, better) {
                let stocks = [here, self.set.game.as_ref().map_or(0.0, |_| world.quantities[self.game].stock)];
                out.add(self.wild, self.elsewhere[b][0] - stocks[0]);
                if self.set.game.is_some() {
                    out.add(self.game, self.elsewhere[b][1] - stocks[1]);
                }
                self.elsewhere[b] = stocks;
                self.moves += 1;
            }
            self.leaving = leaving;
            out.set_city(self.moving, leaving as u8 as f64);
        }
    }

    fn explain(&self, _: &World) -> Option<&'static str> {
        self.ran_out.then_some("fish_ran_out")
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let fish = world.quantities[self.fish].stock;
        let wood = world.quantities[self.wood].stock;
        out.push(("fish_left".into(), fish));
        out.push(("fish_young".into(), self.young.iter().sum()));
        out.push(("wood_left".into(), wood));
        let elsewhere = |k: usize| self.elsewhere.iter().map(|p| p[k]).sum::<f64>();
        if self.set.wild.is_some() {
            out.push(("wild_left".into(), world.quantities[self.wild].stock + elsewhere(0)));
        }
        if self.set.game.is_some() {
            out.push(("game_left".into(), world.quantities[self.game].stock + elsewhere(1)));
        }
        if self.set.camps.is_some() {
            out.push(("camp_moves".into(), self.moves as f64));
            self.moves = 0;
        }
        if self.set.walk.is_some() {
            out.push(("walk_km".into(), self.walked / self.walk_days.max(1) as f64));
            (self.walked, self.walk_days) = (0.0, 0);
        }
        let collapsed = fish < 0.01 * self.set.fish.per_hectare * self.set.hectares || self.set.wood.depleted(wood);
        out.push(("collapsed".into(), collapsed as u8 as f64));
    }
}
