//! Who meets whom outside the home, at one shared meeting place, and how it goes.
//! People mostly see those they already have ties with, and sometimes someone new.
//! Meetings go better between similar people and where there is trust.
//!
//! With "sex_per_week" above 0, adult couples also have sex, and demography then needs
//! it for a pregnancy. A stronger sex drive (from personality) makes it more frequent.
//! Writes the city value "sex_modelled".

use crate::domains::common::drawn_to;
use crate::engine::{Bond, Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

/// Each person's lasting temperament, from 0 to 1.
pub const TEMPERAMENT: u64 = 14;
const NEW_OR_KNOWN: u64 = 15;
const WHOM: u64 = 16;
const OUTCOME: u64 = 17;
const SEX: u64 = 99;
/// Room in the stream numbers for several meetings a day.
const PER_MEETING: u64 = 10;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    meetings_per_day: u64, // meetings each person seeks
    from_age: f64,
    meet_new: f64,       // chance that a meeting is with anyone, not someone known
    good_base: f64,      // chance a meeting goes well between average strangers
    similarity_effect: f64,
    trust_effect: f64,
    /// Added for how much the first thinks of the second. Needs motivation.
    #[serde(default)]
    feeling_effect: f64,
    /// Added for two agreeable people, taken for sadistic ones. Needs personality.
    #[serde(default)]
    agreeableness_effect: f64,
    /// How often an average couple has sex. 0 leaves it out.
    #[serde(default)]
    sex_per_week: f64,
}

pub struct Interaction {
    set: Settings,
    age_value: Id,
    agreeableness: Id,
    sadism: Id,
    drive: Id,
    pull: Id,
    gender: Id,
    modelled: Id,
    acts: u32,
}

impl Interaction {
    pub fn new(set: Settings) -> Self {
        Interaction { set, age_value: 0, agreeableness: 0, sadism: 0, drive: 0, pull: 0, gender: 0, modelled: 0, acts: 0 }
    }
}

impl Domain for Interaction {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.age_value = world.city_value("meeting_from_age");
        self.agreeableness = world.person_value("agreeableness");
        self.sadism = world.person_value("sadism");
        self.drive = world.person_value("sex_drive");
        self.pull = world.person_value("attraction_sexual");
        self.gender = world.person_value("gender");
        self.modelled = world.city_value("sex_modelled");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        out.set_city(self.age_value, self.set.from_age);
        if self.set.sex_per_week > 0.0 {
            out.set_city(self.modelled, 1.0);
            // A drive never set counts as average.
            let drive = |i: usize| Some(world.of(self.drive, i)).filter(|&d| d > 0.0).unwrap_or(0.5);
            for a in world.living() {
                for &(b, bond) in world.lovers(a) {
                    let wanted = drawn_to(world, self.pull, self.gender, a, b) && drawn_to(world, self.pull, self.gender, b, a);
                    if bond == Bond::Dating || !wanted || b < a || !world.people[b].alive || world.age(a) < 18.0 || world.age(b) < 18.0 {
                        continue;
                    }
                    // Someone with several lovers divides their time.
                    let several = world.lovers(a).len().max(world.lovers(b).len()) as f64;
                    let chance = self.set.sex_per_week / 7.0 * (drive(a) + drive(b)) / several;
                    if rng.draw(SEX + 1000 * b as u64, a, world.day) < chance {
                        out.sex(a, b);
                        self.acts += 1;
                    }
                }
            }
        }
        let around: Vec<usize> = world.living().filter(|&i| world.age(i) >= self.set.from_age).collect();
        if around.len() < 2 {
            return;
        }
        for (position, &a) in around.iter().enumerate() {
            for m in 0..self.set.meetings_per_day.min(PER_MEETING) {
                let stream = |s: u64| s + 100 * m;
                let ties = &world.ties[a];
                let total: f64 = ties.iter().map(|t| t.strength).sum();
                let b = if total <= 0.0 || rng.draw(stream(NEW_OR_KNOWN), a, world.day) < self.set.meet_new {
                    // Anyone else.
                    let mut k = (rng.draw(stream(WHOM), a, world.day) * (around.len() - 1) as f64) as usize;
                    if k >= position {
                        k += 1;
                    }
                    around[k]
                } else {
                    // Someone known, in proportion to the strength of the tie.
                    let mut left = rng.draw(stream(WHOM), a, world.day) * total;
                    let mut chosen = ties[ties.len() - 1].other;
                    for t in ties {
                        left -= t.strength;
                        if left <= 0.0 {
                            chosen = t.other;
                            break;
                        }
                    }
                    chosen
                };
                if !world.people[b].alive {
                    continue;
                }
                let trust = ties.iter().find(|t| t.other == b).map_or(0.5, |t| t.trust);
                let apart = (rng.draw(TEMPERAMENT, a, 0) - rng.draw(TEMPERAMENT, b, 0)).abs();
                // Two random temperaments are a third apart on average.
                let pair = |id: Id| (world.of(id, a) + world.of(id, b)) / 2.0;
                let kindly = pair(self.agreeableness);
                let manner = if kindly > 0.0 { kindly - 0.5 - 0.5 * (pair(self.sadism) - 1.0 / 3.0) } else { 0.0 };
                let good = self.set.good_base
                    + self.set.feeling_effect * world.regard_for(a, b)
                    + self.set.agreeableness_effect * manner
                    + self.set.similarity_effect * (1.0 / 3.0 - apart)
                    + self.set.trust_effect * (trust - 0.5);
                out.meet(a, b, rng.draw(stream(OUTCOME), a, world.day) < good);
            }
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("sex_acts".into(), self.acts as f64));
        self.acts = 0;
    }
}
