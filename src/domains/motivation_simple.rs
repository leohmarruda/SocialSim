//! Motivation and emotions, level 1: whom each person likes or dislikes, and a mood
//! from 0 to 100. Nothing else. Strengths are guesses.
//!
//! Writes "mood" and "satisfaction" (mood over 100) for each person, and each person's
//! regard for others: above 0 is liking, below 0 is disliking.
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - liking that depends on what the other did, not only on meeting;
//! - a mood that affects work and rule keeping.

use crate::domains::vocabulary::REGARD;
use crate::engine::{Link, Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

/// Where mood rests when nothing happens.
const USUAL: f64 = 60.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    intensity: f64, // scales how strongly anything is felt; 1 is as written
}

pub struct SimpleMotivation {
    set: Settings,
    mood: Id,
    satisfaction: Id,
    hunger: Id,
    alive: Vec<bool>,
    mood_sum: f64,
    low: u64,
    person_days: u64,
}

impl SimpleMotivation {
    pub fn new(set: Settings) -> Self {
        SimpleMotivation { set, mood: 0, satisfaction: 0, hunger: 0, alive: Vec::new(), mood_sum: 0.0, low: 0, person_days: 0 }
    }
}

impl Domain for SimpleMotivation {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.writes_relation(REGARD);
        self.mood = world.writes("mood");
        self.satisfaction = world.writes("satisfaction");
        self.hunger = world.reads("hunger");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let n = world.people.len();
        let strength = self.set.intensity;
        // Liking fades to half in six months without meetings.
        let fade = 0.5f64.powf(1.0 / 180.0);
        let mut regard: Vec<Vec<(usize, f64)>> = (0..n)
            .map(|i| world.links(REGARD, i).iter().filter(|r| world.people[r.other].alive).map(|r| (r.other, r.values[0] * fade)).collect())
            .collect();
        let mut lift = vec![0.0; n];
        for c in &world.contacts {
            for (me, other) in [(c.a, c.b), (c.b, c.a)] {
                if !world.people[me].alive || !world.people[other].alive {
                    continue;
                }
                let at = match regard[me].iter().position(|r| r.0 == other) {
                    Some(at) => at,
                    None => {
                        regard[me].push((other, 0.0));
                        regard[me].len() - 1
                    }
                };
                let feeling = &mut regard[me][at].1;
                *feeling += strength * if c.good { 0.1 * (1.0 - *feeling) } else { -0.15 * (1.0 + *feeling) };
                *feeling = feeling.clamp(-1.0, 1.0);
                lift[me] += if c.good { 1.0 } else { -3.0 };
            }
        }
        // Losing someone liked.
        for dead in (0..self.alive.len()).filter(|&i| self.alive[i] && !world.people[i].alive) {
            for i in world.living() {
                lift[i] -= 40.0 * world.link_to(REGARD, i, dead).max(0.0);
            }
        }
        for (i, list) in regard.into_iter().enumerate().filter(|(i, _)| world.people[*i].alive) {
            let was = Some(world.of(self.mood, i)).filter(|&m| m > 0.0).unwrap_or(USUAL);
            let hungry = if world.of(self.hunger, i) > 0.0 { 3.0 } else { 0.0 };
            let mood = (was + 0.05 * (USUAL - was) + strength * (lift[i] - hungry)).clamp(1.0, 100.0);
            out.set_person(self.mood, i, mood);
            out.set_person(self.satisfaction, i, mood / 100.0);
            out.set_links(REGARD, i, list.into_iter().filter(|r| r.1.abs() > 0.02).map(|(other, r)| Link { other, values: [r, 0.0] }).collect());
            self.mood_sum += mood;
            self.low += (mood < 30.0) as u64;
            self.person_days += 1;
        }
        self.alive = world.people.iter().map(|p| p.alive).collect();
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let n = world.living().count().max(1) as f64;
        let count = |test: fn(f64) -> bool| world.living().flat_map(|i| world.links(REGARD, i)).filter(|r| test(r.values[0])).count() as f64 / n;
        let days = self.person_days.max(1) as f64;
        out.push(("mood".into(), self.mood_sum / days));
        out.push(("low_mood_share".into(), self.low as f64 / days));
        out.push(("likes".into(), count(|r| r > 0.3)));
        out.push(("dislikes".into(), count(|r| r < -0.3)));
        (self.mood_sum, self.low, self.person_days) = (0.0, 0, 0);
    }
}
