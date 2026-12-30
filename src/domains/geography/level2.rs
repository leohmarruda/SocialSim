//! Geography, level 2: places. Houses and public buildings have tiles, the water lies on
//! one side of the village and the forest on the other, walking takes part of the working
//! day, neighbours run into each other, and fire spreads from tile to tile, so it is known
//! which buildings and residents it reaches. It also does what level 1 does (forest cover
//! and flood risk).
//!
//! The map is made from the settings: houses stand in rows between water (x = 0) and
//! forest, and a larger town stretches along the shore. A fire runs its course in short
//! steps within one day. Fires come from the weather (disasters) and from hearths.
//!
//! Not modelled yet: terrain height, roads, paths round obstacles, full places turning
//! people away, fire fighting, physical movement and collisions (the finer level in
//! spec.md). Positions are not written to the results. All figures are guesses.
//!
//! Writes "home_house", "travel_water" and "travel_wood" for each person, and the city
//! values "forest_cover", "flood_risk", "houses_burnt", "burnt_public" (1 granary,
//! 2 clinic, 4 hall, 8 school) and "fire_placed".
//!
//! Future ideas:
//! - full places that turn people away, and fire fighting;
//! - positions in the results and a map view;
//! - roads, neighbourhoods by wealth, and plots that are bought and sold.

use super::{cover_of, flood_risk_of};
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const HEARTH: u64 = 230;
const WHERE: u64 = 231;
const SPREAD: u64 = 232; // plus the direction, 0 to 7
const CAUGHT: u64 = 240;
const NEIGHBOUR: u64 = 241;
const PUBLIC: [&str; 4] = ["granary", "clinic", "hall", "school"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    tile_metres: f64,
    forest_at: i64,      // tiles from the water to the edge of the forest
    house_spacing: i64,  // tiles from one house to the next
    room: usize,         // residents a house takes before another is preferred
    walk_metres_per_hour: f64,
    work_hours: f64,
    forest_wood: f64,       // standing wood that counts as fully forested
    bare_flood_factor: f64, // flood chance with no forest, as times the usual
    hearth_fires_per_100_houses: f64, // a year
    spread: f64,            // chance a fire of full strength passes to a neighbouring tile
    fire_steps: u32,        // how long one fire can travel
    death_in_burning_house: f64,
    neighbour_meetings: f64, // chance a day of running into someone next door
}

#[derive(Clone, Copy)]
struct Building {
    tile: (i64, i64),
    public: Option<usize>, // which of PUBLIC, or a house
}

pub struct Level2 {
    set: Settings,
    buildings: BTreeMap<usize, Building>, // by a number that is never used twice
    next: usize,
    home: Vec<usize>, // building number, or 0
    ids: [Id; 7], // home, travel to water, travel to wood, cover, flood, houses burnt, public burnt
    placed: Id,
    houses: Id,
    public: [Id; 4],
    fire: Id,
    household: Id,
    wood: Id,
    pending: usize, // houses burnt yesterday that housing has not yet taken off
    cover: f64,
    burnt: [u32; 5], // houses, then the public buildings
    fires: u32,
    caught: u32,
    travel: f64,
    homes_used: usize,
}

impl Level2 {
    pub fn new(set: Settings) -> Self {
        Level2 { set, buildings: BTreeMap::new(), next: 1, home: Vec::new(), ids: [0; 7], placed: 0, houses: 0, public: [0; 4], fire: 0, household: 0, wood: 0, pending: 0, cover: 1.0, burnt: [0; 5], fires: 0, caught: 0, travel: 0.0, homes_used: 0 }
    }

    /// The next free plot, filling rows outward along the shore.
    fn plot(&self) -> (i64, i64) {
        let taken: BTreeSet<(i64, i64)> = self.buildings.values().map(|b| b.tile).collect();
        let s = self.set.house_spacing;
        let per_row = ((self.set.forest_at - 1) / s).max(1);
        (0..).map(|n: i64| (1 + (n % per_row) * s, (n / per_row) * s)).find(|t| !taken.contains(t)).expect("no end of plots")
    }

    fn build(&mut self, public: Option<usize>) {
        let tile = self.plot();
        self.buildings.insert(self.next, Building { tile, public });
        self.next += 1;
    }

    /// Share of the working day spent walking there and back.
    fn walk(&self, tiles: i64) -> f64 {
        (2.0 * tiles as f64 * self.set.tile_metres / self.set.walk_metres_per_hour / self.set.work_hours).min(0.9)
    }

    /// The tiles one fire reaches from where it starts.
    fn reach(&self, from: (i64, i64), strength: f64, rng: &Rng, day: u32) -> BTreeSet<(i64, i64)> {
        let built: BTreeSet<(i64, i64)> = self.buildings.values().map(|b| b.tile).collect();
        let far = built.iter().map(|t| t.1).max().unwrap_or(0) + 3;
        let flammability = |t: (i64, i64)| {
            if t.0 <= 0 || t.1 < -3 || t.1 > far || t.0 > self.set.forest_at + 20 {
                0.0
            } else if built.contains(&t) {
                1.0
            } else if t.0 >= self.set.forest_at {
                self.cover
            } else {
                0.3 // gardens, sheds and grass
            }
        };
        let mut reached = BTreeSet::from([from]);
        let mut front = vec![from];
        for _ in 0..self.set.fire_steps {
            let mut new = Vec::new();
            for &(x, y) in &front {
                let around = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
                for (d, (dx, dy)) in around.iter().enumerate() {
                    let t = (x + dx, y + dy);
                    let key = ((x + 100_000) as usize) * 1_000_000 + (y + 100_000) as usize;
                    if !reached.contains(&t) && rng.draw(SPREAD + d as u64, key, day) < self.set.spread * strength * flammability(t) {
                        reached.insert(t);
                        new.push(t);
                    }
                }
            }
            if new.is_empty() {
                break;
            }
            front = new;
        }
        reached
    }
}

impl Domain for Level2 {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if s.tile_metres <= 0.0 || s.walk_metres_per_hour <= 0.0 || s.work_hours <= 0.0 || s.forest_wood <= 0.0 {
            return Err("geography: tile_metres, walking speed, work_hours and forest_wood are above 0".into());
        }
        if s.house_spacing < 1 || s.forest_at <= s.house_spacing || s.room == 0 || s.bare_flood_factor < 1.0 {
            return Err("geography: house_spacing and room at least 1, forest_at beyond the spacing, bare_flood_factor at least 1".into());
        }
        let names = ["home_house", "travel_water", "travel_wood", "forest_cover", "flood_risk", "houses_burnt", "burnt_public"];
        self.ids = names.map(|n| world.writes(n));
        self.placed = world.writes("fire_placed");
        self.houses = world.reads("houses");
        self.public = PUBLIC.map(|n| world.reads(n));
        self.fire = world.reads("fire");
        self.household = world.reads("household");
        self.wood = world.id("wood")?;
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        let [home, to_water, to_wood, cover, flood, burnt_houses, burnt_public] = self.ids;

        // Bring the map up to date with what was built or pulled down.
        let wanted = (world.city(self.houses).round() as usize).saturating_sub(std::mem::take(&mut self.pending));
        while self.buildings.values().filter(|b| b.public.is_none()).count() < wanted {
            self.build(None);
        }
        while self.buildings.values().filter(|b| b.public.is_none()).count() > wanted {
            let last = self.buildings.iter().rev().find(|b| b.1.public.is_none()).map(|b| *b.0).expect("a house");
            self.buildings.remove(&last);
        }
        for (k, id) in self.public.into_iter().enumerate() {
            let standing = self.buildings.iter().find(|b| b.1.public == Some(k)).map(|b| *b.0);
            match (world.city(id) > 0.0, standing) {
                (true, None) => self.build(Some(k)),
                (false, Some(n)) => {
                    self.buildings.remove(&n);
                }
                _ => {}
            }
        }

        // Everyone keeps their home; those without one join their household, or the
        // emptiest house.
        self.home.resize(world.people.len(), 0);
        let mut residents: BTreeMap<usize, usize> = self.buildings.iter().filter(|b| b.1.public.is_none()).map(|b| (*b.0, 0)).collect();
        let mut kin: BTreeMap<u64, usize> = BTreeMap::new(); // household to house
        for i in world.living() {
            if let Some(n) = residents.get_mut(&self.home[i]) {
                *n += 1;
                let h = world.of(self.household, i) as u64;
                if h > 0 {
                    kin.entry(h).or_insert(self.home[i]);
                }
            } else {
                self.home[i] = 0;
            }
        }
        for i in world.living() {
            if self.home[i] != 0 {
                continue;
            }
            let h = world.of(self.household, i) as u64;
            let house = kin.get(&h).copied().or_else(|| residents.iter().filter(|r| *r.1 < self.set.room).min_by_key(|r| *r.1).map(|r| *r.0));
            if let Some(house) = house {
                self.home[i] = house;
                *residents.get_mut(&house).expect("a house") += 1;
                if h > 0 {
                    kin.entry(h).or_insert(house);
                }
            }
        }

        // Fire: from the weather yesterday, or from a hearth today.
        let houses: Vec<usize> = residents.keys().copied().collect();
        let mut strength = world.city(self.fire);
        let hearths = self.set.hearth_fires_per_100_houses * houses.len() as f64 / 100.0 / 365.0;
        if rng.draw(HEARTH, 0, day) < hearths {
            strength = strength.max(0.5);
        }
        let (mut lost, mut public_lost) = (0usize, 0u32);
        if strength > 0.0 && !houses.is_empty() {
            self.fires += 1;
            let at = houses[(rng.draw(WHERE, 0, day) * houses.len() as f64) as usize];
            let reached = self.reach(self.buildings[&at].tile, strength, rng, day);
            let hit: Vec<(usize, Option<usize>)> = self.buildings.iter().filter(|b| reached.contains(&b.1.tile)).map(|b| (*b.0, b.1.public)).collect();
            for (n, public) in hit {
                match public {
                    Some(k) => {
                        public_lost |= 1 << k;
                        self.burnt[k + 1] += 1;
                    }
                    None => {
                        lost += 1;
                        self.burnt[0] += 1;
                        for i in world.living().filter(|&i| self.home[i] == n) {
                            self.caught += 1;
                            if rng.draw(CAUGHT, i, day) < self.set.death_in_burning_house * strength {
                                out.die(i, "house fire");
                            }
                        }
                    }
                }
                self.buildings.remove(&n);
            }
        }
        self.pending = lost;

        // Walking, and running into the neighbours.
        let centre = self.set.forest_at / 2;
        let mut at_home: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in world.living() {
            at_home.entry(self.home[i]).or_default().push(i);
        }
        let numbers: Vec<usize> = at_home.keys().copied().filter(|&n| self.buildings.contains_key(&n)).collect();
        let (mut walked, mut people) = (0.0, 0usize);
        for i in world.living() {
            let x = self.buildings.get(&self.home[i]).map_or(centre, |b| b.tile.0);
            let (water, wood) = (self.walk(x), self.walk((self.set.forest_at - x).max(0)));
            out.set_person(to_water, i, water);
            out.set_person(to_wood, i, wood);
            out.set_person(home, i, self.home[i] as f64);
            walked += water;
            people += 1;
            if world.age(i) >= 5.0 && rng.draw(NEIGHBOUR, i, day) < self.set.neighbour_meetings {
                if let Ok(k) = numbers.binary_search(&self.home[i]) {
                    let next = &at_home[&numbers[(k + 1) % numbers.len()]];
                    let other = next[(rng.draw(NEIGHBOUR + 1, i, day) * next.len() as f64) as usize];
                    if other != i {
                        out.meet(i, other, true);
                    }
                }
            }
        }
        self.travel = walked / people.max(1) as f64;
        self.homes_used = numbers.len();

        self.cover = cover_of(world.quantities[self.wood].stock, self.set.forest_wood);
        out.set_city(cover, self.cover);
        out.set_city(flood, flood_risk_of(self.cover, self.set.bare_flood_factor));
        out.set_city(burnt_houses, lost as f64);
        out.set_city(burnt_public, public_lost as f64);
        out.set_city(self.placed, 1.0);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("forest_cover".into(), self.cover));
        out.push(("house_fires".into(), self.fires as f64));
        for (name, n) in ["houses_burnt", "granary_burnt", "clinic_burnt", "hall_burnt", "school_burnt"].iter().zip(self.burnt) {
            out.push((name.to_string(), n as f64));
        }
        out.push(("caught_in_fire".into(), self.caught as f64));
        out.push(("walking_share".into(), self.travel));
        out.push(("homes_used".into(), self.homes_used as f64));
        (self.burnt, self.fires, self.caught) = ([0; 5], 0, 0);
    }
}
