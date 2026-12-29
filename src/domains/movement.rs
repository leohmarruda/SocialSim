//! Movement, level 1: where each person spends the day, and whom they run into there.
//! Those who brought in food were at the water, those who brought wood in the woods, and
//! children from 5 to 15 at school if there is one. The sick stay home.
//!
//! Writes "place" for each person (1 home, 2 water, 3 woods, 4 school).
//!
//! Not modelled yet: distances, streets, vehicles, traffic, swimming, travel between
//! towns, transport systems, workplaces other than these.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const RUN_INTO: u64 = 140;
const WHO: u64 = 141;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    encounter_chance: f64, // daily, of running into someone at the same place
    goes_well: f64,
}

pub struct Movement {
    set: Settings,
    place: Id,
    sick: Id,
    school: Id,
    wood: Option<Id>,
    days: [u64; 4],
}

impl Movement {
    pub fn new(set: Settings) -> Self {
        Movement { set, place: 0, sick: 0, school: 0, wood: None, days: [0; 4] }
    }
}

impl Domain for Movement {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.place = world.writes("place");
        self.sick = world.reads("sick");
        self.school = world.reads("school");
        self.wood = world.id("wood").ok();
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let mut at: [Vec<usize>; 4] = Default::default();
        for i in world.living() {
            let place = if world.of(self.sick, i) > 0.0 {
                0
            } else if world.food_received(i) > 0.0 && world.age(i) >= 16.0 {
                1
            } else if self.wood.is_some_and(|w| world.quantities[w].received[i] > 0.0) {
                2
            } else if world.city(self.school) > 0.0 && (5.0..16.0).contains(&world.age(i)) {
                3
            } else {
                0
            };
            at[place].push(i);
            self.days[place] += 1;
            out.set_person(self.place, i, (place + 1) as f64);
        }
        // Away from home people run into one another.
        for there in at.iter().skip(1).filter(|p| p.len() > 1) {
            for (n, &a) in there.iter().enumerate() {
                if rng.draw(RUN_INTO, a, world.day) < self.set.encounter_chance {
                    let mut k = (rng.draw(WHO, a, world.day) * (there.len() - 1) as f64) as usize;
                    if k >= n {
                        k += 1;
                    }
                    out.meet(a, there[k], rng.draw(RUN_INTO + 1000, a, world.day) < self.set.goes_well);
                }
            }
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        let all = self.days.iter().sum::<u64>().max(1) as f64;
        for (name, n) in ["at_home", "at_water", "at_woods", "at_school"].iter().zip(self.days) {
            out.push((name.to_string(), n as f64 / all));
        }
        self.days = [0; 4];
    }
}

/// Level 0: each person's daily chance of running into someone.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};
    const RUN_INTO: u64 = 187;
    const WHO: u64 = 188;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        encounter_chance: f64,
    }

    pub struct Level0 {
        set: Settings,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {

            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let around: Vec<usize> = world.living().filter(|&i| world.age(i) >= 5.0).collect();
            for (n, &a) in around.iter().enumerate() {
                if around.len() < 2 || rng.draw(RUN_INTO, a, world.day) >= self.set.encounter_chance {
                    continue;
                }
                let mut k = (rng.draw(WHO, a, world.day) * (around.len() - 1) as f64) as usize;
                if k >= n {
                    k += 1;
                }
                out.meet(a, around[k], true);
            }
        }
    }
}
