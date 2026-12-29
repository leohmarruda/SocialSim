//! Couples, pregnancy, birth, ageing, death and newcomers. Close kin do not pair.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, Sex, World};
use serde::Deserialize;

const DEATH: u64 = 2;
const CONCEIVE: u64 = 3;
const CHILD_SEX: u64 = 4;
const ARRIVAL: u64 = 5;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    adult_age: f64,
    last_fertile_age: f64,
    conceive_per_day: f64,
    pregnancy_days: u32,
    newcomers_per_year: f64,
}

#[derive(Clone, Copy, Default)]
struct Life {
    partner: Option<usize>,
    due: Option<(u32, usize)>, // day of birth, father
    last_birth: Option<u32>,
}

pub struct Demography {
    set: Settings,
    hunger: Id,
    sheltered: Id,
    life: Vec<Life>,
    births: u32,
    deaths: u32,
}

impl Demography {
    pub fn new(set: Settings) -> Self {
        Demography { set, hunger: 0, sheltered: 0, life: Vec::new(), births: 0, deaths: 0 }
    }
}

fn kin(world: &World, a: usize, b: usize) -> bool {
    let (pa, pb) = (world.people[a].parents, world.people[b].parents);
    let child_of = |p: Option<(usize, usize)>, x: usize| p.is_some_and(|(m, f)| m == x || f == x);
    let siblings = matches!((pa, pb), (Some(x), Some(y)) if x.0 == y.0 || x.1 == y.1);
    child_of(pa, b) || child_of(pb, a) || siblings
}

impl Domain for Demography {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.hunger = world.person_value("hunger");
        self.sheltered = world.person_value("sheltered");
        self.life = vec![Life::default(); world.people.len()];
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        let adult = |i: usize| world.age(i) >= self.set.adult_age;
        // New couples.
        let women: Vec<usize> =
            world.living().filter(|&i| world.people[i].sex == Sex::Female && adult(i)).collect();
        for &w in &women {
            if self.life[w].partner.is_some() {
                continue;
            }
            let found = world.living().find(|&m| {
                world.people[m].sex == Sex::Male && adult(m) && self.life[m].partner.is_none() && !kin(world, w, m)
            });
            if let Some(m) = found {
                self.life[w].partner = Some(m);
                self.life[m].partner = Some(w);
            }
        }
        // Pregnancy and birth.
        for &w in &women {
            let life = self.life[w];
            if let Some((due, father)) = life.due {
                if day >= due {
                    let sex = if rng.draw(CHILD_SEX, w, day) < 0.5 { Sex::Female } else { Sex::Male };
                    out.join(sex, 0.0, Some((w, father)));
                    self.births += 1;
                    self.life[w].due = None;
                    self.life[w].last_birth = Some(day);
                }
                continue;
            }
            let rested = life.last_birth.is_none_or(|d| day - d >= 365);
            if let Some(m) = life.partner {
                if rested
                    && world.age(w) <= self.set.last_fertile_age
                    && world.of(self.hunger, w) == 0.0
                    && world.of(self.sheltered, w) > 0.0
                    && rng.draw(CONCEIVE, w, day) < self.set.conceive_per_day
                {
                    self.life[w].due = Some((day + self.set.pregnancy_days, m));
                }
            }
        }
        // Death: rises with age, and with hunger and no shelter.
        for i in world.living() {
            let mut yearly = 0.003 + 0.00005 * (0.09 * world.age(i)).exp();
            if world.of(self.sheltered, i) == 0.0 {
                yearly *= 3.0;
            }
            let mut daily = yearly / 365.0;
            if world.of(self.hunger, i) > 20.0 {
                daily += 0.05;
            }
            if rng.draw(DEATH, i, day) < daily {
                out.die(i);
                self.deaths += 1;
            }
        }
        // Young adults arriving from outside.
        if rng.draw(ARRIVAL, 0, day) < self.set.newcomers_per_year / 365.0 {
            let roll = rng.draw(ARRIVAL, 1, day);
            let sex = if roll < 0.5 { Sex::Female } else { Sex::Male };
            out.join(sex, 18.0 + 12.0 * rng.draw(ARRIVAL, 2, day), None);
        }
    }

    fn apply(&mut self, world: &World) {
        self.life.resize(world.people.len(), Life::default());
        for i in 0..self.life.len() {
            if !world.people[i].alive {
                if let Some(p) = self.life[i].partner.take() {
                    self.life[p].partner = None;
                }
                self.life[i].due = None;
            }
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let alive = world.living().count();
        out.push(("population".into(), alive as f64));
        out.push(("extinct".into(), (alive == 0) as u8 as f64));
        out.push(("births".into(), self.births as f64));
        out.push(("deaths".into(), self.deaths as f64));
        (self.births, self.deaths) = (0, 0);
    }
}
