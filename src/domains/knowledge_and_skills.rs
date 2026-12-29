//! Knowledge and skills: how well each adult knows their work. One general skill, 0 to 1.
//! A novice brings in half of what a master does. Skill dies with its holder.
//!
//! Level 0: skill comes from practice. Level 1: it also comes from the most skilled
//! person one has a tie to or a parent, so a town can lose what nobody passed on.
//! Founders and newcomers know what their years would have taught them.
//!
//! All figures are guesses. Left out: separate trades, schooling, writing things down,
//! forgetting, and teaching taking the teacher's time.
//!
//! Writes each adult's "skill".
//!
//! Future ideas:
//! - separate skills for separate trades;
//! - schools, apprenticeship and writing;
//! - knowledge of the resource itself: how many fish are left.

use crate::domains::common::TieLink;
use crate::domains::vocabulary::TIES;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const ADULT: f64 = 16.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    years_to_learn: f64, // from nothing to mastery alone
    years_taught: f64,   // the same beside a master
}

pub struct Knowledge {
    set: Settings,
    skill: Id,
    activity: Id,
}

impl Knowledge {
    pub fn new(set: Settings) -> Self {
        Knowledge { set, skill: 0, activity: 0 }
    }
}

/// One day of practice for every adult; `teacher` gives the extra learned from others.
fn practise(world: &World, out: &mut Intents, skill: Id, activity: Id, years: f64, teacher: impl Fn(usize, f64) -> f64) {
    for i in world.living().filter(|&i| world.age(i) >= ADULT) {
        let now = match world.known(skill, i) {
            None => ((world.age(i) - ADULT) / years).min(1.0),
            Some(own) => {
                let practised = world.known(activity, i).is_none_or(|a| a == 1.0);
                own + if practised { 1.0 / (365.0 * years) + teacher(i, own) } else { 0.0 }
            }
        };
        out.set_person(skill, i, now.min(1.0));
    }
}

fn report_skill(world: &World, skill: Id, out: &mut Indicators) {
    let known: Vec<f64> = world.living().filter_map(|i| world.known(skill, i)).collect();
    out.push(("skill".into(), known.iter().sum::<f64>() / known.len().max(1) as f64));
    out.push(("masters".into(), known.iter().filter(|&&s| s >= 0.8).count() as f64));
}

impl Domain for Knowledge {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.years_to_learn <= 0.0 || self.set.years_taught <= 0.0 {
            return Err("knowledge_and_skills: years must be above 0".into());
        }
        world.reads_relation(TIES);
        self.skill = world.writes("skill");
        self.activity = world.reads("activity");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        practise(world, out, self.skill, self.activity, self.set.years_to_learn, |i, own| {
            let tied = world.links(TIES, i).iter().filter(|t| t.strength() > 0.0).map(|t| t.other);
            let parents = world.people[i].parents.into_iter().flat_map(|(m, f)| [m, f]);
            let best = tied.chain(parents).filter(|&p| world.people[p].alive).map(|p| world.of(self.skill, p)).fold(0.0, f64::max);
            (best - own).max(0.0) / (365.0 * self.set.years_taught)
        });
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        report_skill(world, self.skill, out);
    }
}

/// Level 0: skill comes from practice alone.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        years_to_learn: f64,
    }

    pub struct Level0 {
        set: Settings,
        skill: usize,
        activity: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, skill: 0, activity: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            if self.set.years_to_learn <= 0.0 {
                return Err("knowledge_and_skills: years must be above 0".into());
            }
            self.skill = world.writes("skill");
            self.activity = world.reads("activity");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            super::practise(world, out, self.skill, self.activity, self.set.years_to_learn, |_, _| 0.0);
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            super::report_skill(world, self.skill, out);
        }
    }
}
