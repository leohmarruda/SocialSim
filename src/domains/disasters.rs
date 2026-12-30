//! Disasters, present in every city: fire, flood, earthquake, tornado and tsunami.
//! Hurricanes belong to weather. How often each happens follows from the land; fire and
//! flood also follow the day's weather.
//!
//! Events happen and are counted everywhere. They do harm (deaths, lost houses, burnt
//! wood) only when an experiment sets "harm". Events whose yearly chance in this city is
//! below the experiment's cut-off never happen, so that very rare events do not add
//! noise between runs.
//!
//! With "response_effect", those who answer for the town (police officers from
//! institutions, office holders from politics) cut deaths and lost houses. One responder
//! for every twenty people gives the full effect; a clinic cuts deaths further.
//!
//! Every chance and strength here is a rough guess, not taken from hazard data.
//! Writes the city values "fire", "flood", "earthquake", "tornado", "tsunami" (severity
//! today, 0 is none) and, with harm, "house_damage" (share of houses lost today).
//!
//! Future ideas:
//! - multi-year droughts and failed seasons;
//! - preparation: stores, firebreaks, raised floors;
//! - aid and rebuilding after a great event.

use crate::domains::weather::Climate;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};

const HAPPENS: u64 = 30; // one stream per kind, 30 to 34
const SEVERITY: u64 = 35; // 35 to 39
const DEATHS: u64 = 40; // 40 to 44

const NAMES: [&str; 5] = ["fire", "flood", "earthquake", "tornado", "tsunami"];
/// At full severity: share of houses lost, and chance that each person dies.
const HOUSES_LOST: [f64; 5] = [0.3, 0.25, 0.6, 0.4, 0.8];
const DIE: [f64; 5] = [0.02, 0.02, 0.08, 0.04, 0.2];
const COUNTED: [&str; 5] = ["fires", "floods", "earthquakes", "tornadoes", "tsunamis"];

pub struct Disasters {
    at: Climate,
    harm: bool,
    yearly: [f64; 5], // chance per year, zero if below the cut-off
    ids: [Id; 5],
    damage: Id,
    sky: Id,
    temperature: Id,
    wind: Id,
    wood: Option<Id>,
    count: [u32; 5],
    deaths: u32,
    response_effect: f64,
    officers: Id,
    office: Id,
    clinic: Id,
    flood_risk: Id, // set by geography
    placed: Id,     // set where geography places fires itself
    responders: usize,
}

/// The chance of each kind in a year, from the land alone.
fn yearly_chances(c: Climate) -> [f64; 5] {
    let lat = c.latitude.abs();
    let dry = 0.3 + 0.7 * (-((lat - 25.0) / 20.0).powi(2)).exp();
    let water = 0.2 + c.water;
    [
        0.08 * c.vegetation * dry,
        0.2 * c.low_ground * water,
        0.05 * c.seismicity * c.seismicity,
        0.002 * (-((lat - 37.0) / 10.0).powi(2)).exp(),
        if c.coastal { 0.01 * c.seismicity } else { 0.0 },
    ]
}

impl Disasters {
    pub fn new(at: Climate, harm: bool, response_effect: f64, ignore_below: f64) -> Self {
        let yearly = yearly_chances(at).map(|p| if p < ignore_below { 0.0 } else { p });
        Disasters { at, harm, yearly, ids: [0; 5], damage: 0, sky: 0, temperature: 0, wind: 0, wood: None, count: [0; 5], deaths: 0, response_effect, officers: 0, office: 0, clinic: 0, flood_risk: 0, placed: 0, responders: 0 }
    }
}

impl Domain for Disasters {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.ids = NAMES.map(|n| world.writes(n));
        self.damage = world.writes("house_damage");
        self.sky = world.reads("sky");
        self.temperature = world.reads("temperature");
        self.wind = world.reads("wind");
        self.wood = world.id("wood").ok();
        self.officers = world.reads("police_officers");
        self.office = world.reads("office");
        self.clinic = world.reads("clinic");
        self.flood_risk = world.reads("flood_risk");
        self.placed = world.reads("fire_placed");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        let (sky, temperature, wind) = (world.city(self.sky), world.city(self.temperature), world.city(self.wind));
        // How much today's weather raises or lowers the usual chance.
        let fire_weather = if sky >= 2.0 { 0.2 } else { 1.0 + ((temperature - 20.0) / 15.0).max(0.0) + (wind / 10.0) };
        // With weather at level 0 there is no sky, and floods keep the land's usual chance.
        let no_sky = day > 0 && world.known(self.sky, 0).is_none();
        let flood_weather = if no_sky { 1.0 } else if sky >= 3.0 { 6.0 } else if sky >= 2.0 { 1.8 } else { 0.1 };
        let ground = world.known(self.flood_risk, 0).unwrap_or(1.0);
        let today = [fire_weather, flood_weather * ground, 1.0, 1.0, 1.0];

        let mut damage = 0.0f64;
        let office = world.living().filter(|&i| world.of(self.office, i) > 0.0).count();
        self.responders = office + world.city(self.officers) as usize;
        let ready = (self.responders as f64 / (0.05 * world.living().count().max(1) as f64)).min(1.0);
        let spared = 1.0 - self.response_effect * ready;
        let treated = if world.city(self.clinic) > 0.0 && self.response_effect > 0.0 { 0.8 } else { 1.0 };
        for k in 0..NAMES.len() {
            let happens = rng.draw(HAPPENS + k as u64, 0, day) < self.yearly[k] / 365.0 * today[k];
            // Small events are far more common than great ones.
            let severity = if happens { rng.draw(SEVERITY + k as u64, 0, day).powi(2).max(0.05) } else { 0.0 };
            out.set_city(self.ids[k], severity);
            if !happens {
                continue;
            }
            self.count[k] += 1;
            if !self.harm {
                continue;
            }
            // Where buildings have places, geography decides which ones a fire reaches.
            if k == 0 && world.city(self.placed) > 0.0 {
                if let Some(wood) = self.wood {
                    out.add(wood, -severity * self.at.vegetation * world.quantities[wood].stock);
                }
                continue;
            }
            damage = 1.0 - (1.0 - damage) * (1.0 - severity * HOUSES_LOST[k] * spared);
            for i in world.living() {
                if rng.draw(DEATHS + k as u64, i, day) < severity * DIE[k] * spared * treated {
                    out.die(i, "disaster");
                    self.deaths += 1;
                }
            }
            if let (Some(wood), true) = (self.wood, k == 0 || k == 3) {
                out.add(wood, -severity * self.at.vegetation * world.quantities[wood].stock);
            }
        }
        if self.harm {
            out.set_city(self.damage, damage);
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        for (name, n) in COUNTED.iter().zip(self.count) {
            out.push((name.to_string(), n as f64));
        }
        out.push(("disaster_deaths".into(), self.deaths as f64));
        out.push(("disaster_responders".into(), self.responders as f64));
        out.push(("disaster_kinds_possible".into(), self.yearly.iter().filter(|&&p| p > 0.0).count() as f64));
        (self.count, self.deaths) = ([0; 5], 0);
    }
}

/// Level 0: a disaster strikes with some chance a year, and each person may die in it.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};
    const STRIKES: u64 = 185;
    const KILLS: u64 = 186;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        events_per_year: f64,
        death_per_person_event: f64,
    }

    pub struct Level0 {
        set: Settings,
        events: u32,
        deaths: u32,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, events: 0, deaths: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {

            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            if rng.draw(STRIKES, 0, world.day) >= self.set.events_per_year / 365.0 {
                return;
            }
            self.events += 1;
            for i in world.living() {
                if rng.draw(KILLS, i, world.day) < self.set.death_per_person_event {
                    out.die(i, "disaster");
                    self.deaths += 1;
                }
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            out.push(("disasters".into(), self.events as f64));
            out.push(("disaster_deaths".into(), self.deaths as f64));
            (self.events, self.deaths) = (0, 0);
        }
    }
}
