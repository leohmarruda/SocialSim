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
    deaths: [u32; 3], // by age or illness, lack of shelter, hunger
    // For explaining an extinction.
    ever_born: bool,
    peak: usize,
    since_peak: [u32; 3],
    couples: usize, // couples in which the woman can still have a child
}

impl Demography {
    pub fn new(set: Settings) -> Self {
        Demography { set, hunger: 0, sheltered: 0, life: Vec::new(), births: 0, deaths: [0; 3], ever_born: false, peak: 0, since_peak: [0; 3], couples: 0 }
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
                    self.ever_born = true;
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
        self.couples = women
            .iter()
            .filter(|&&w| self.life[w].partner.is_some() && world.age(w) <= self.set.last_fertile_age)
            .count();
        let alive = world.living().count();
        if alive >= self.peak {
            (self.peak, self.since_peak) = (alive, [0; 3]);
        }
        // Death: rises with age, and with hunger and no shelter.
        for i in world.living() {
            let natural = (0.003 + 0.00005 * (0.09 * world.age(i)).exp()) / 365.0;
            let housed = if world.of(self.sheltered, i) == 0.0 { 3.0 * natural } else { natural };
            let hunger = if world.of(self.hunger, i) > 20.0 { 0.05 } else { 0.0 };
            let roll = rng.draw(DEATH, i, day);
            if roll < housed + hunger {
                let cause = if roll < natural { 0 } else if roll < housed { 1 } else { 2 };
                out.die(i);
                self.deaths[cause] += 1;
                self.since_peak[cause] += 1;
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
        out.push(("deaths".into(), self.deaths.iter().sum::<u32>() as f64));
        for (name, n) in ["deaths_age", "deaths_exposure", "deaths_hunger"].iter().zip(self.deaths) {
            out.push((name.to_string(), n as f64));
        }
        out.push(("fertile_couples".into(), self.couples as f64));
        (self.births, self.deaths) = (0, [0; 3]);
    }

    fn explain(&self, world: &World) -> Option<&'static str> {
        if world.living().next().is_some() {
            return None;
        }
        let [age, exposure, hunger] = self.since_peak;
        Some(if hunger > age + exposure {
            "starved"
        } else if !self.ever_born {
            "founders_had_no_children"
        } else {
            "not_replaced"
        })
    }
}
