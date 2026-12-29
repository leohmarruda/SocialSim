//! Thoughts and memory, level 1: each person keeps a few things that happened to them,
//! which fade. What weighs on them adds to stress, and the strongest is what they think
//! about.
//!
//! Writes, for each person, "burden" (weight of the bad memories), "gladness" (of the
//! good ones) and "thought" (1 loss, 2 violence, 3 disaster, 4 hunger, 5 a birth, 0 none).
//!
//! Not modelled yet: what others remember of the same event, false or changing memories,
//! ideas and reflections, learning from the past in choices.

use crate::domains::common::closeness;
use crate::engine::{Act, Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const KEPT: usize = 8;
/// Days for a memory to halve: loss, violence, disaster, hunger, a birth.
const HALF_LIFE: [f64; 5] = [365.0, 365.0, 180.0, 60.0, 365.0];
const BIRTH: usize = 4;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {}

pub struct Memory {
    burden: Id,
    gladness: Id,
    thought: Id,
    hunger: Id,
    damage: Id,
    held: Vec<Vec<(usize, f64)>>,
    alive: Vec<bool>,
    hungry: Vec<bool>,
}

impl Memory {
    pub fn new(_: Settings) -> Self {
        Memory { burden: 0, gladness: 0, thought: 0, hunger: 0, damage: 0, held: Vec::new(), alive: Vec::new(), hungry: Vec::new() }
    }
}

impl Domain for Memory {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.reads_relation(crate::domains::vocabulary::BONDS);
        world.reads_relation(crate::domains::vocabulary::TIES);
        self.burden = world.writes("burden");
        self.gladness = world.writes("gladness");
        self.thought = world.writes("thought");
        self.hunger = world.reads("hunger");
        self.damage = world.reads("house_damage");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let n = world.people.len();
        let first_new = self.held.len();
        self.held.resize(n, Vec::new());
        self.hungry.resize(n, false);
        let keep = |held: &mut Vec<(usize, f64)>, kind: usize, weight: f64| {
            held.push((kind, weight));
            if held.len() > KEPT {
                let faintest = (0..held.len()).min_by(|&a, &b| held[a].1.total_cmp(&held[b].1)).expect("not empty");
                held.remove(faintest);
            }
        };
        for i in (first_new..n).filter(|&i| world.people[i].alive) {
            for p in world.people[i].parents.into_iter().flat_map(|(m, f)| [m, f]) {
                keep(&mut self.held[p], BIRTH, 0.8);
            }
        }
        let dead: Vec<usize> = (0..self.alive.len()).filter(|&i| self.alive[i] && !world.people[i].alive).collect();
        for c in world.contacts.iter().filter(|c| matches!(c.act, Act::Assault | Act::SexualViolence)) {
            keep(&mut self.held[c.b], 1, if c.act == Act::SexualViolence { 1.0 } else { 0.6 });
        }
        let damage = world.city(self.damage);
        for i in world.living() {
            for &d in &dead {
                let near = closeness(world, i, d);
                if near > 0.0 {
                    keep(&mut self.held[i], 0, near);
                }
            }
            if damage > 0.0 {
                keep(&mut self.held[i], 2, (damage * 3.0).min(1.0));
            }
            let hungry = world.of(self.hunger, i) > 5.0;
            if hungry && !self.hungry[i] {
                keep(&mut self.held[i], 3, 0.5);
            }
            self.hungry[i] = hungry;

            let held = &mut self.held[i];
            let sum = |good: bool| held.iter().filter(|m| (m.0 == BIRTH) == good).map(|m| m.1).sum::<f64>();
            out.set_person(self.burden, i, sum(false));
            out.set_person(self.gladness, i, sum(true));
            let strongest = held.iter().max_by(|a, b| a.1.total_cmp(&b.1));
            out.set_person(self.thought, i, strongest.map_or(0.0, |m| (m.0 + 1) as f64));
            for m in held.iter_mut() {
                m.1 *= 0.5f64.powf(1.0 / HALF_LIFE[m.0]);
            }
            held.retain(|m| m.1 > 0.05);
        }
        self.alive = world.people.iter().map(|p| p.alive).collect();
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let n = world.living().count().max(1) as f64;
        for (name, id) in [("burden", self.burden), ("gladness", self.gladness)] {
            out.push((name.to_string(), world.living().map(|i| world.of(id, i)).sum::<f64>() / n));
        }
    }
}

/// Level 0: losing someone or being attacked weighs on a person, and fades.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};
    use crate::domains::common::closeness;
    use crate::domains::vocabulary::{BONDS, TIES};
    use crate::engine::Act;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        half_life_days: f64,
    }

    pub struct Level0 {
        set: Settings,
        burden: usize,
        alive: Vec<bool>,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, burden: 0, alive: Vec::new() }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.burden = world.writes("burden");
            world.reads_relation(BONDS);
            world.reads_relation(TIES);
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            let dead: Vec<usize> = (0..self.alive.len()).filter(|&i| self.alive[i] && !world.people[i].alive).collect();
            let mut hit = vec![0.0; world.people.len()];
            for c in world.contacts.iter().filter(|c| matches!(c.act, Act::Assault | Act::SexualViolence)) {
                hit[c.b] += 0.6;
            }
            let fade = 0.5f64.powf(1.0 / self.set.half_life_days);
            for i in world.living() {
                let lost: f64 = dead.iter().map(|&d| closeness(world, i, d)).sum();
                out.set_person(self.burden, i, (world.of(self.burden, i) * fade + lost + hit[i]).min(8.0));
            }
            self.alive = world.people.iter().map(|p| p.alive).collect();
        }
    }
}
