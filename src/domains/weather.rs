//! Weather, present in every city. Temperature, sunlight, humidity and wind, and the
//! kind of day, from latitude, altitude, vegetation and water. Hurricanes are part of the
//! weather; if their yearly chance here is below the experiment's cut-off, none happen.
//!
//! The sun's height and day length follow from latitude and date. The fall of 6.5 °C per
//! km of altitude is the standard atmosphere's. Every other number here is a rough
//! approximation and has not been checked against station records.
//!
//! Writes the city values "temperature" (°C), "sunlight_hours", "humidity" (0 to 1),
//! "wind" (m/s), "sky" (0 sunny, 1 cloudy, 2 rain, 3 storm), "heat_wave" and
//! "cold_snap" and "hurricane". Disasters read them for fire and flood; nothing else
//! reacts yet. Day 0 is 1 January.
//!
//! Level 0: the same mild, still day all year, whatever the land. It writes no "sky", so
//! disasters keep their usual chances. Every city has weather, so it cannot be left out.
//!
//! Future ideas:
//! - a climate that shifts over decades;
//! - weather that affects work, mood and illness.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

const WET: u64 = 20;
const KIND: u64 = 21;
const TEMPERATURE: u64 = 22;
const WIND: u64 = 23;
const HURRICANE: u64 = 24;

/// The land the city sits on. Part of the city file.
#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(deny_unknown_fields, default)]
pub struct Climate {
    pub latitude: f64,   // degrees, south negative
    pub altitude: f64,   // metres
    pub vegetation: f64, // share of the land covered, 0 to 1
    pub water: f64,      // share of the surroundings that is water, 0 to 1
    pub seismicity: f64, // 0 quiet to 1 very active
    pub low_ground: f64, // share of the city on land that can flood, 0 to 1
    pub coastal: bool,
}

impl Default for Climate {
    fn default() -> Self {
        Climate { latitude: 40.0, altitude: 200.0, vegetation: 0.5, water: 0.2, seismicity: 0.1, low_ground: 0.2, coastal: false }
    }
}

pub struct Weather {
    at: Climate,
    ids: [Id; 8],
    hurricanes_per_year: f64,
    hurricane_days: u64,
    noise: f64, // how far today is from the season's normal, carried over
    wet: bool,
    hot_days: u32,
    cold_days: u32,
    days: u64,
    sums: [f64; 4],  // temperature, sunlight, humidity, wind
    counts: [u64; 4], // rain, storm, heat wave, cold snap days
}

impl Weather {
    pub fn new(at: Climate, ignore_below: f64) -> Self {
        // Coasts between about 8 and 35 degrees; a rough guess.
        let lat = at.latitude.abs();
        let chance = if at.coastal && lat > 8.0 { 0.15 * (-((lat - 22.0) / 10.0).powi(2)).exp() } else { 0.0 };
        let hurricanes_per_year = if chance < ignore_below { 0.0 } else { chance };
        Weather { at, hurricanes_per_year, hurricane_days: 0, ids: [0; 8], noise: 0.0, wet: false, hot_days: 0, cold_days: 0, days: 0, sums: [0.0; 4], counts: [0; 4] }
    }
}

/// A draw from the standard normal distribution (Box-Muller).
fn normal(rng: &Rng, stream: u64, day: u32) -> f64 {
    let (a, b) = (rng.draw(stream, 0, day), rng.draw(stream, 1, day));
    (-2.0 * (1.0 - a).ln()).sqrt() * (TAU * b).cos()
}

impl Domain for Weather {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let names = ["temperature", "sunlight_hours", "humidity", "wind", "sky", "heat_wave", "cold_snap", "hurricane"];
        self.ids = names.map(|n| world.writes(n));
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let (c, day) = (self.at, world.day);
        let lat = c.latitude.to_radians();
        let year = (day % 365) as f64;
        // The sun: declination, then the length of the day.
        let declination = (-23.44f64).to_radians() * (TAU * (year + 10.0) / 365.0).cos();
        let half_day = (-lat.tan() * declination.tan()).clamp(-1.0, 1.0).acos();
        let daylight = 24.0 * half_day / (TAU / 2.0);

        // Temperature: colder towards the poles and uphill; water and plants soften the seasons.
        let annual = 27.0 - 40.0 * lat.sin().powi(2) - 6.5 * c.altitude / 1000.0;
        let swing = 22.0 * lat.sin().abs() * (1.0 - 0.5 * c.water) * (1.0 - 0.15 * c.vegetation);
        // Seasons lag the sun by about a month and are opposite south of the equator.
        let season = swing * (TAU * (year - 111.0) / 365.0).sin() * c.latitude.signum();
        let normal_today = annual + season;
        self.noise = 0.7 * self.noise + normal(rng, TEMPERATURE, day) * 2.5 * (1.0 - 0.4 * c.water);

        // Rain: frequent near the equator and in the mid-latitudes, rare near 25 degrees.
        let band = (0.45 * (-(c.latitude / 12.0).powi(2)).exp())
            + 0.30 * (-((c.latitude.abs() - 50.0) / 18.0).powi(2)).exp()
            + 0.08;
        let rain = (band + 0.15 * c.water + 0.10 * c.vegetation).clamp(0.02, 0.85);
        // Wet and dry spells persist; on average the share of wet days stays `rain`.
        let chance = 0.5 * rain + 0.5 * self.wet as u8 as f64;
        self.wet = rng.draw(WET, 0, day) < chance;
        let roll = rng.draw(KIND, 0, day);
        let warm = (normal_today / 30.0).clamp(0.0, 1.0);
        let sky: u8 = if self.wet {
            if roll < 0.05 + 0.25 * warm { 3 } else { 2 }
        } else if roll < 0.15 + 0.5 * rain {
            1
        } else {
            0
        };
        let cloud = [0.1, 0.6, 0.85, 0.95][sky as usize];

        let temperature = normal_today + self.noise - 2.0 * (cloud - 0.4);
        let sunlight = daylight * (1.0 - cloud);
        let humidity = (0.35 + 0.3 * c.water + 0.15 * c.vegetation + 0.5 * (rain - 0.3) + 0.2 * (sky >= 2) as u8 as f64
            - 0.05 * c.altitude / 1000.0)
            .clamp(0.05, 1.0);
        let storm = if sky == 3 { 2.2 } else { 1.0 };
        // In late summer and autumn only, so three times the yearly chance in that third.
        let late = ((if c.latitude >= 0.0 { year } else { (year + 182.0) % 365.0 }) - 212.0).abs() < 61.0;
        let hurricane = late && rng.draw(HURRICANE, 0, day) < 3.0 * self.hurricanes_per_year / 365.0;
        let sky: u8 = if hurricane { 3 } else { sky };
        let wind = (2.5 + 2.0 * lat.sin().abs() + 1.0 * c.water - 1.5 * c.vegetation + 0.5 * c.altitude / 1000.0)
            .max(0.5)
            * storm
            * (0.3 * normal(rng, WIND, day)).exp()
            + if hurricane { 30.0 } else { 0.0 };

        // Three days or more far from normal.
        let gap = temperature - normal_today;
        self.hot_days = if gap > 4.0 { self.hot_days + 1 } else { 0 };
        self.cold_days = if gap < -4.0 { self.cold_days + 1 } else { 0 };
        let (heat, cold) = (self.hot_days >= 3, self.cold_days >= 3);

        let values = [temperature, sunlight, humidity, wind, sky as f64, heat as u8 as f64, cold as u8 as f64, hurricane as u8 as f64];
        for (&id, value) in self.ids.iter().zip(values) {
            out.set_city(id, value);
        }
        for (sum, value) in self.sums.iter_mut().zip([temperature, sunlight, humidity, wind]) {
            *sum += value;
        }
        for (count, happened) in self.counts.iter_mut().zip([sky >= 2, sky == 3, heat, cold]) {
            *count += happened as u64;
        }
        self.days += 1;
        self.hurricane_days += hurricane as u64;
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        let n = self.days.max(1) as f64;
        for (name, sum) in ["temperature", "sunlight_hours", "humidity", "wind"].iter().zip(self.sums) {
            out.push((name.to_string(), sum / n));
        }
        for (name, count) in ["rain_days", "storm_days", "heat_wave_days", "cold_snap_days"].iter().zip(self.counts) {
            out.push((name.to_string(), count as f64 / n));
        }
        out.push(("hurricanes".into(), self.hurricane_days as f64));
        (self.days, self.sums, self.counts, self.hurricane_days) = (0, [0.0; 4], [0; 4], 0);
    }
}

/// Level 0: every day is mild and still.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    const DAY: [(&str, f64); 7] = [
        ("temperature", 20.0),
        ("sunlight_hours", 12.0),
        ("humidity", 0.5),
        ("wind", 0.0),
        ("heat_wave", 0.0),
        ("cold_snap", 0.0),
        ("hurricane", 0.0),
    ];

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {}

    pub struct Level0 {
        ids: [usize; 7],
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { ids: [0; 7] }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.ids = DAY.map(|(name, _)| world.writes(name));
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            for (&id, (_, value)) in self.ids.iter().zip(DAY) {
                out.set_city(id, value);
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            for (name, value) in &DAY[..4] {
                out.push((name.to_string(), *value));
            }
        }
    }
}
