//! The town's industries: adults fish while the larder is low, otherwise cut wood if
//! the houses need it. Fishing can be limited by a daily quota or a closure.
//!
//! Optionally ("gather") they can also gather wild food. While the larder is low they
//! gather instead of fishing when the fishing is closed to them or a day's gathering
//! brings more than a day's fishing brings on average (its catch times its chance), and after a quota's share is filled they gather for
//! the rest of the day.
//!
//! Optionally ("hunt") a fixed share of the workers hunt while the larder is low and there
//! is game, unless gathering would bring more. A hunt may bring nothing back, or a lot.
//!
//! Optionally ("by_age") how much a day's work brings depends on age, so that children and
//! elders bring in less. Water carried (water.rs) and burying and mourning (burial.rs) take
//! time from the day, and nobody
//! works on a day the camp moves (see ecology).
//!
//! Shelter comes after food, so a hungry town would let its houses fall. With "mend_share"
//! that share of the workers, on any day wood or clearing is wanted, sees to the houses
//! whatever the larder holds. Debris is cleared before wood is cut.
//!
//! Future ideas:
//! - trades with their own skills and tools, chosen by pay and taste;
//! - teams and boats that need cooperation;
//! - seasonal work.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const LUCK_STREAM: u64 = 1;
const HUNTER_STREAM: u64 = 302;
const HUNT_STREAM: u64 = 303;
const MEND_STREAM: u64 = 304;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hunt {
    /// The city's quantity that is hunted.
    food: String,
    /// Meals one hunter brings in a day, on average, where there is plenty of game.
    per_day: f64,
    /// Chance that a day's hunt brings anything.
    success: f64,
    /// Share of the workers who hunt.
    share: f64,
}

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
    #[serde(default)]
    hunt: Option<Hunt>,
    /// Points of [age, share of a full day's work], by rising age; work between two points
    /// is in proportion, and there is none before the first. Empty: "adult_age" and up work fully.
    #[serde(default)]
    by_age: Vec<(f64, f64)>,
    /// Share of workers who see to the houses even when food is short.
    #[serde(default)]
    mend_share: f64,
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
    game: Id,
    game_availability: Id, // set by ecology
    fetching: Id,          // set by water
    death_duty: Id,        // set by burial
    moving_camp: Id,       // set by ecology
    hunted: f64,
    rubble: Id,   // set by housing
    clearing: Id, // published: person-days of clearing done today
    gathered: f64,
    caught: f64,
    days: u64,
}

impl Industry {
    pub fn new(set: Settings) -> Self {
        Industry { set, fish: 0, wood: 0, food_days: 0, pantry_days: 0, impairment: 0, sick: 0, rule_quota: 0, wood_wanted: 0, availability: 0, share: 0, cheats: 0, banned_until: 0, activity: 0, skill: 0, tool_yield: 0, productivity: 0, spirit_yield: 0, travel: [0; 2], assoc_quota: 0, holdback: 0, wild: 0, wild_availability: 0, game: 0, game_availability: 0, fetching: 0, death_duty: 0, moving_camp: 0, hunted: 0.0, rubble: 0, clearing: 0, gathered: 0.0, caught: 0.0, days: 0 }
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
        if let Some(h) = &self.set.hunt {
            self.game = world.id(&h.food)?;
            self.game_availability = world.reads("game_availability");
        }
        self.fetching = world.reads("fetching");
        self.death_duty = world.reads("death_duty");
        self.moving_camp = world.reads("moving_camp");
        self.rubble = world.reads("rubble");
        self.clearing = world.writes("clearing");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let by_age = &self.set.by_age;
        let adults: Vec<usize> = world
            .living()
            .filter(|&i| if by_age.is_empty() { world.age(i) >= self.set.adult_age } else { at_age(by_age, world.age(i)) > 0.0 })
            .collect();
        let open = world.quantities[self.fish].stock >= self.set.closed_below;
        let banned = |i: usize| world.of(self.banned_until, i) > world.day as f64;
        let allowed = adults.iter().filter(|&&i| !banned(i)).count();
        let decided = Some(world.city(self.rule_quota)).filter(|&q| q > 0.0);
        let ours = Some(world.city(self.assoc_quota)).filter(|&q| q > 0.0);
        let limit = [decided.or(self.set.daily_quota), ours].into_iter().flatten().reduce(f64::min);
        let share = limit.map_or(f64::INFINITY, |q| q / allowed.max(1) as f64);
        out.set_city(self.share, if share.is_finite() { share } else { 0.0 });
        let mut cleared = 0.0;
        if world.city(self.moving_camp) > 0.0 {
            out.set_city(self.clearing, cleared);
            return;
        }
        let rubble = world.city(self.rubble);
        let shelter_wanted = world.city(self.wood_wanted) > 0.0 || rubble > 0.0;
        for i in adults {
            if world.of(self.sick, i) > 0.0 || world.known(self.activity, i).is_some_and(|a| a != 1.0) {
                continue;
            }
            let grown = if by_age.is_empty() { 1.0 } else { at_age(by_age, world.age(i)) };
            let free = (1.0 - world.of(self.fetching, i)) * (1.0 - world.of(self.death_duty, i));
            let work = brought(world, self.skill, self.tool_yield, i) * world.known(self.productivity, 0).unwrap_or(1.0) * grown * free;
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
            let fishing = open && hungry && !banned(i) && (gathering <= 0.0 || self.set.luck * reach() >= gathering);
            let hunt = self.set.hunt.as_ref().filter(|h| {
                // Only while a day's hunt brings at least as much, on average, as gathering.
                let game = world.city(self.game_availability);
                hungry && rng.draw(HUNTER_STREAM, i, 0) < h.share && game > 0.0 && h.per_day * game * able() * work * (1.0 - world.of(self.travel[1], i)) >= gathering
            });
            let mending = shelter_wanted && rng.draw(MEND_STREAM, i, world.day) < self.set.mend_share;
            let mut shelter = |out: &mut Intents| {
                let able = work * (1.0 - world.of(self.travel[1], i));
                if rubble > 0.0 {
                    cleared += able;
                } else if world.city(self.wood_wanted) > 0.0 {
                    out.claim(self.wood, i, self.set.wood_per_day * able);
                }
            };
            if mending {
                shelter(out);
            } else if let Some(h) = hunt {
                if rng.draw(HUNT_STREAM, i, world.day) < h.success {
                    let brought = h.per_day / h.success * world.city(self.game_availability) * able() * work;
                    out.claim(self.game, i, brought * (1.0 - world.of(self.travel[1], i)));
                }
            } else if fishing {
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
            } else if shelter_wanted {
                shelter(out);
            }
        }
        out.set_city(self.clearing, cleared);
    }

    fn apply(&mut self, world: &World) {
        self.caught += world.quantities[self.fish].received.iter().sum::<f64>();
        if self.set.gather.is_some() {
            self.gathered += world.quantities[self.wild].received.iter().sum::<f64>();
        }
        if self.set.hunt.is_some() {
            self.hunted += world.quantities[self.game].received.iter().sum::<f64>();
        }
        self.days += 1;
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("fish_caught_per_day".into(), self.caught / self.days.max(1) as f64));
        if self.set.gather.is_some() {
            out.push(("gathered_per_day".into(), self.gathered / self.days.max(1) as f64));
        }
        if self.set.hunt.is_some() {
            out.push(("hunted_per_day".into(), self.hunted / self.days.max(1) as f64));
        }
        (self.caught, self.gathered, self.hunted, self.days) = (0.0, 0.0, 0.0, 0);
    }
}

/// The share of a full day's work at an age, read between the given points.
pub(crate) fn at_age(points: &[(f64, f64)], age: f64) -> f64 {
    let after = points.partition_point(|p| p.0 <= age);
    match (after.checked_sub(1).map(|k| points[k]), points.get(after)) {
        (None, _) => 0.0,
        (Some((_, share)), None) => share,
        (Some((a, x)), Some(&(b, y))) => x + (y - x) * (age - a) / (b - a),
    }
}

#[cfg(test)]
#[test]
fn work_at_an_age_lies_between_the_points_around_it() {
    let points = [(5.0, 0.0), (15.0, 0.5), (25.0, 1.0)];
    assert_eq!([2.0, 5.0, 10.0, 20.0, 70.0].map(|age| at_age(&points, age)), [0.0, 0.0, 0.25, 0.75, 1.0]);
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

        fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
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
