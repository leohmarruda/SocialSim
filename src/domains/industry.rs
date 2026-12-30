//! The town's industries: adults fish while the larder is low, otherwise cut wood if
//! the houses need it. Fishing can be limited by a daily quota or a closure.
//!
//! Optionally ("gather") they can also gather wild food. While the larder is low they
//! gather instead of fishing when the fishing is closed to them or a day's gathering
//! brings more than a day's fishing, and after a quota's share is filled they gather for
//! the rest of the day.
//!
//! Future ideas:
//! - trades with their own skills and tools, chosen by pay and taste;
//! - teams and boats that need cooperation;
//! - seasonal work.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const LUCK_STREAM: u64 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Gather {
    /// The city's quantity that is gathered.
    food: String,
    /// Meals one person gathers in a day where there is plenty.
    per_day: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default)]
    gather: Option<Gather>,
    /// The food the town goes after.
    #[serde(default = "fish")]
    food_source: String,
    adult_age: f64,
    food_days_wanted: f64,
    fish_per_day: f64, // most one person can catch
    wood_per_day: f64,
    luck: f64,
    daily_quota: Option<f64>, // fish the whole town may take per day, shared equally; null is no limit
    closed_below: f64,        // no fishing while the stock is under this
    /// Whose store decides whether someone fishes. "household" needs food level 2.
    #[serde(default)]
    decide_by: DecideBy,
    /// Share of a catch lost by someone wholly impaired. Needs personality.
    #[serde(default)]
    impairment_effect: f64,
}

#[derive(Deserialize, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
enum DecideBy {
    #[default]
    Town,
    Household,
}

pub fn fish() -> String {
    "fish".into()
}

pub struct Industry {
    set: Settings,
    fish: Id,
    wood: Id,
    food_days: Id,
    pantry_days: Id,
    impairment: Id,
    sick: Id,
    rule_quota: Id, // set by politics when it governs; 0 leaves the setting
    wood_wanted: Id,
    availability: Id, // share of a full catch that the ecology allows
    share: Id,        // published: what each may catch today, 0 if there is no quota
    activity: Id,     // set by habits
    skill: Id,        // set by knowledge_and_skills
    tool_yield: Id,   // set by technology
    productivity: Id, // set by innovation
    spirit_yield: Id, // set by supernatural
    travel: [Id; 2],  // to water and to wood, set by geography level 2
    assoc_quota: Id,  // set by an association
    holdback: Id,     // set by values level 2
    cheats: Id,       // set by law
    banned_until: Id, // set by law
    wild: Id,
    wild_availability: Id, // set by ecology
    gathered: f64,
    caught: f64,
    days: u64,
}

impl Industry {
    pub fn new(set: Settings) -> Self {
        Industry { set, fish: 0, wood: 0, food_days: 0, pantry_days: 0, impairment: 0, sick: 0, rule_quota: 0, wood_wanted: 0, availability: 0, share: 0, cheats: 0, banned_until: 0, activity: 0, skill: 0, tool_yield: 0, productivity: 0, spirit_yield: 0, travel: [0; 2], assoc_quota: 0, holdback: 0, wild: 0, wild_availability: 0, gathered: 0.0, caught: 0.0, days: 0 }
    }
}

impl Domain for Industry {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id(&self.set.food_source)?;
        self.wood = world.id("wood")?;
        self.food_days = world.reads("food_days");
        self.impairment = world.reads("impairment");
        self.sick = world.reads("sick");
        self.rule_quota = world.reads("rule_quota");
        if self.set.decide_by == DecideBy::Household {
            self.pantry_days = world.reads("pantry_days");
        }
        self.wood_wanted = world.reads("wood_wanted");
        self.availability = world.reads("fish_availability");
        self.share = world.writes("fish_share");
        self.cheats = world.reads("cheats");
        self.banned_until = world.reads("banned_until");
        self.activity = world.reads("activity");
        self.skill = world.reads("skill");
        self.tool_yield = world.reads("tool_yield");
        self.productivity = world.reads("productivity");
        self.spirit_yield = world.reads("spirit_yield");
        self.travel = ["travel_water", "travel_wood"].map(|n| world.reads(n));
        self.assoc_quota = world.reads("assoc_quota");
        self.holdback = world.reads("holdback");
        if let Some(g) = &self.set.gather {
            self.wild = world.id(&g.food)?;
            self.wild_availability = world.reads("wild_availability");
        }
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= self.set.adult_age).collect();
        let open = world.quantities[self.fish].stock >= self.set.closed_below;
        let banned = |i: usize| world.of(self.banned_until, i) > world.day as f64;
        let allowed = adults.iter().filter(|&&i| !banned(i)).count();
        let decided = Some(world.city(self.rule_quota)).filter(|&q| q > 0.0);
        let ours = Some(world.city(self.assoc_quota)).filter(|&q| q > 0.0);
        let limit = [decided.or(self.set.daily_quota), ours].into_iter().flatten().reduce(f64::min);
        let share = limit.map_or(f64::INFINITY, |q| q / allowed.max(1) as f64);
        out.set_city(self.share, if share.is_finite() { share } else { 0.0 });
        for i in adults {
            if world.of(self.sick, i) > 0.0 || world.known(self.activity, i).is_some_and(|a| a != 1.0) {
                continue;
            }
            let work = brought(world, self.skill, self.tool_yield, i) * world.known(self.productivity, 0).unwrap_or(1.0);
            let stored = match self.set.decide_by {
                DecideBy::Town => world.city(self.food_days),
                DecideBy::Household => world.of(self.pantry_days, i),
            };
            let hungry = stored < self.set.food_days_wanted;
            let able = || 1.0 - self.set.impairment_effect * world.of(self.impairment, i);
            let reach = || {
                self.set.fish_per_day * world.city(self.availability) * able() * work * (1.0 - world.of(self.travel[0], i))
                    * world.known(self.spirit_yield, 0).unwrap_or(1.0)
            };
            // What a full day of gathering would bring; nothing where there is none.
            let gathering = self.set.gather.as_ref().map_or(0.0, |g| {
                g.per_day * world.known(self.wild_availability, 0).unwrap_or(1.0) * able() * work * (1.0 - world.of(self.travel[1], i))
            });
            let fishing = open && hungry && !banned(i) && (gathering <= 0.0 || reach() >= gathering);
            if fishing {
                let mut spent = 1.0; // share of the day
                if rng.draw(LUCK_STREAM, i, world.day) < self.set.luck {
                    let reach = reach();
                    let limit = if world.of(self.cheats, i) > 0.0 { f64::INFINITY } else { share };
                    out.claim(self.fish, i, reach.min(limit) * (1.0 - world.of(self.holdback, i)));
                    if reach > limit {
                        spent = limit / reach;
                    }
                }
                if gathering * (1.0 - spent) > 0.0 {
                    out.claim(self.wild, i, gathering * (1.0 - spent));
                }
            } else if hungry && gathering > 0.0 {
                out.claim(self.wild, i, gathering);
            } else if world.city(self.wood_wanted) > 0.0 {
                out.claim(self.wood, i, self.set.wood_per_day * work * (1.0 - world.of(self.travel[1], i)));
            }
        }
    }

    fn apply(&mut self, world: &World) {
        self.caught += world.quantities[self.fish].received.iter().sum::<f64>();
        if self.set.gather.is_some() {
            self.gathered += world.quantities[self.wild].received.iter().sum::<f64>();
        }
        self.days += 1;
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("fish_caught_per_day".into(), self.caught / self.days.max(1) as f64));
        if self.set.gather.is_some() {
            out.push(("gathered_per_day".into(), self.gathered / self.days.max(1) as f64));
        }
        (self.caught, self.gathered, self.days) = (0.0, 0.0, 0);
    }
}

/// What a person's day brings with their skill and the town's tools, as a share of a
/// master's with whole tools. 1 where neither is modelled.
fn brought(world: &World, skill: Id, tool_yield: Id, person: usize) -> f64 {
    let skill = world.known(skill, person).map_or(1.0, |s| 0.5 + 0.5 * s);
    skill * world.known(tool_yield, 0).unwrap_or(1.0)
}

/// Level 0: what one working adult brings in a day: food while the town holds less than ten
/// days of it (their own store, or else the
/// town's), otherwise wood if the houses want it. A catch limit, if there is one, is
/// shared equally and kept by all who do not mean to cheat.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        #[serde(default = "crate::domains::industry::fish")]
        food_source: String,
        food_per_day: f64,
        wood_per_day: f64,
    }

    pub struct Level0 {
        set: Settings,
        food: usize,
        wood: usize,
        food_days: usize,
        wood_wanted: usize,
        banned: usize,
        sick: usize,
        productivity: usize,
        quota: usize,
        share: usize,
        cheats: usize,
        pantry: usize,
        activity: usize,
        skill: usize,
        tool_yield: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, food: 0, wood: 0, food_days: 0, wood_wanted: 0, banned: 0, sick: 0, productivity: 0, quota: 0, share: 0, cheats: 0, pantry: 0, activity: 0, skill: 0, tool_yield: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.food = world.id(&self.set.food_source)?;
            self.wood = world.id("wood")?;
            self.food_days = world.reads("food_days");
            self.wood_wanted = world.reads("wood_wanted");
            self.banned = world.reads("banned_until");
            self.sick = world.reads("sick");
            self.productivity = world.reads("productivity");
            self.quota = world.reads("rule_quota");
            self.share = world.writes("fish_share");
            self.cheats = world.reads("cheats");
            self.pantry = world.reads("pantry_days");
            self.activity = world.reads("activity");
            self.skill = world.reads("skill");
            self.tool_yield = world.reads("tool_yield");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            let better = world.known(self.productivity, 0).unwrap_or(1.0);
            let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= 16.0 && world.of(self.sick, i) == 0.0 && world.known(self.activity, i).is_none_or(|a| a == 1.0)).collect();
            let limit = world.city(self.quota);
            let share = if limit > 0.0 { limit / adults.len().max(1) as f64 } else { 0.0 };
            out.set_city(self.share, share);
            for i in adults {
                let work = better * super::brought(world, self.skill, self.tool_yield, i);
                let stored = world.known(self.pantry, i).unwrap_or_else(|| world.city(self.food_days));
                if stored < 10.0 && world.of(self.banned, i) <= world.day as f64 {
                    let kept = share > 0.0 && world.of(self.cheats, i) == 0.0;
                    out.claim(self.food, i, (self.set.food_per_day * work).min(if kept { share } else { f64::INFINITY }));
                } else if world.city(self.wood_wanted) > 0.0 {
                    out.claim(self.wood, i, self.set.wood_per_day * work);
                }
            }
        }
    }
}
