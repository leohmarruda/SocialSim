//! Food, level 2: each household keeps its own larder, filled by what its members catch
//! and divided at home by the eating rule. A household may give away what it does not
//! need to those who have none.
//!
//! Optionally a part of what each brings in is shared among all households by need
//! ("shared_share"), food spoils ("spoils_per_day"), and a household that is still short
//! may steal ("steal_chance" a day): one of its adults takes from the household with the
//! most to spare, never the food of that household's meal today. A theft that is noticed
//! ("noticed_chance") is a bad meeting between the two.
//!
//! Food can also be kept longer ("preserve"): what a household holds beyond "fresh_days",
//! and what nobody took from the pool, is smoked (burning wood) or dried, in the same mix as
//! the day's intake, and spoils more slowly. It is eaten when the fresh food runs short.
//! What a household keeps beyond "give_above_days" also goes to those who have run out.
//! The work of smoking and drying is not counted.
//!
//! Reads "household". Writes per household "food" and, when preserving, "preserved", for
//! each person "hunger" and "pantry_days", and for the city "food_days".
//!
//! Future ideas:
//! - giving that depends on ties and past favours;
//! - gardens and private stores;
//! - households that hoard in bad times.

use crate::domains::food::{full, serve, Sharing};
use crate::domains::industry::at_age;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Smoke {
    foods: Vec<String>,
    wood_per_meal: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dry {
    foods: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preserve {
    /// Days of fresh food a household holds back.
    fresh_days: f64,
    /// Share of the preserved food lost each day.
    spoils_per_day: f64,
    #[serde(default)]
    smoke: Option<Smoke>,
    #[serde(default)]
    dry: Option<Dry>,
}

/// What the body holds, counted in days of the person's own meals.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reserves {
    days: f64,          // what a full body holds
    extra_per_day: f64, // share of a meal that can be eaten on top, to fill it again
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    sharing: Sharing,
    #[serde(default = "crate::domains::food::twice")]
    child_weight: f64,
    adult_age: f64,
    adult_meal: f64,
    child_meal: f64,
    /// Points of [age, share of an adult's meal], by rising age from 0; between two points
    /// it is in proportion. Empty: "child_meal" under "adult_age", "adult_meal" from it.
    #[serde(default)]
    meal_by_age: Vec<(f64, f64)>,
    /// Food beyond this many days is given to households that have run out. Null: never.
    give_above_days: Option<f64>,
    #[serde(default)]
    shared_share: f64,
    #[serde(default)]
    spoils_per_day: f64,
    #[serde(default)]
    steal_chance: f64,
    #[serde(default)]
    noticed_chance: f64,
    #[serde(default)]
    preserve: Option<Preserve>,
    /// Bodies that store and spend food. Publishes "reserve", the share of full, which
    /// demography can ask for before a woman conceives.
    #[serde(default)]
    reserves: Option<Reserves>,
}

pub struct Level2 {
    set: Settings,
    hunger: Id,
    household: Id,
    store: Id,
    pantry_days: Id,
    food_days: Id,
    outside: Id,
    loose: f64, // food of nobody's household: new catches before one exists, and leftovers
    hungry: u64,
    person_days: u64,
    given: f64,
    shared: f64,
    stolen: f64,
    thefts: u32,
    preserved: Id,
    wood: Id,
    smoked_foods: Vec<Id>,
    dried_foods: Vec<Id>,
    smoked: f64,
    dried: f64,
    held: f64,
    // The food account since the last report, and what there is now.
    taken_in: f64,
    eaten: f64,
    spoiled: f64,
    in_store: f64,
    needed: f64,
    under_half: u64,
    // Hunger through the year, by quarter.
    run: Vec<u32>, // days in a row each person has gone without a full meal
    quarter_days: [u64; 4],
    quarter_hungry: [u64; 4],
    quarter_danger: [u64; 4],
    runs: u64,
    run_days: u64,
    longest: u32,
    reserve: Id,
    spent: Vec<f64>, // days of meals each body is short of full
    reserve_sum: f64, // shares of full, summed over person-days since the last report
}

const STEAL: u64 = 310;
const THIEF: u64 = 311;
const NOTICED: u64 = 312;

impl Level2 {
    pub fn new(set: Settings) -> Self {
        Level2 { set, hunger: 0, household: 0, store: 0, pantry_days: 0, food_days: 0, outside: 0, loose: 0.0, hungry: 0, person_days: 0, given: 0.0, shared: 0.0, stolen: 0.0, thefts: 0, preserved: 0, wood: 0, smoked_foods: Vec::new(), dried_foods: Vec::new(), smoked: 0.0, dried: 0.0, held: 0.0, taken_in: 0.0, eaten: 0.0, spoiled: 0.0, in_store: 0.0, needed: 0.0, under_half: 0, run: Vec::new(), quarter_days: [0; 4], quarter_hungry: [0; 4], quarter_danger: [0; 4], runs: 0, run_days: 0, longest: 0, reserve: 0, spent: Vec::new(), reserve_sum: 0.0 }
    }

    fn meal(&self, world: &World, person: usize) -> f64 {
        let age = world.age(person);
        if !self.set.meal_by_age.is_empty() {
            return self.set.adult_meal * at_age(&self.set.meal_by_age, age);
        }
        if age < self.set.adult_age { self.set.child_meal } else { self.set.adult_meal }
    }

    /// Counts an unbroken hungry stretch that has just ended, by a full meal or by death.
    fn end_run(&mut self, person: usize) {
        let days = std::mem::take(&mut self.run[person]);
        if days > 0 {
            self.runs += 1;
            self.run_days += days as u64;
            self.longest = self.longest.max(days);
        }
    }

    /// Smokes and dries what nobody needs today. The pool's part is split by need.
    fn preserve(&mut self, world: &World, out: &mut Intents, need: &[f64], larder: &mut [f64], stored: &mut [f64]) {
        let Some(p) = &self.set.preserve else { return };
        let brought = |foods: &[Id]| foods.iter().map(|&f| world.quantities[f].received.iter().sum::<f64>()).sum::<f64>();
        let all: f64 = (0..world.people.len()).map(|i| world.food_received(i)).sum();
        let excess: Vec<f64> = (0..larder.len()).map(|h| if h > 0 && need[h] > 0.0 { (larder[h] - p.fresh_days * need[h]).max(0.0) } else { 0.0 }).collect();
        let surplus = excess.iter().sum::<f64>() + self.loose;
        if all > 0.0 && surplus > 0.0 {
            let dried = brought(&self.dried_foods) / all;
            let mut smoked = brought(&self.smoked_foods) / all;
            if let Some(s) = p.smoke.as_ref().filter(|s| s.wood_per_meal > 0.0) {
                // No more than there is wood for.
                smoked = smoked.min(world.quantities[self.wood].stock / s.wood_per_meal / surplus);
                out.add(self.wood, -smoked * surplus * s.wood_per_meal);
            }
            let kept = smoked + dried;
            let everyone: f64 = need.iter().skip(1).sum();
            for h in 1..larder.len() {
                larder[h] -= excess[h] * kept;
                stored[h] += excess[h] * kept;
                if everyone > 0.0 {
                    stored[h] += self.loose * kept * need[h] / everyone;
                }
            }
            if everyone > 0.0 {
                self.loose *= 1.0 - kept;
            }
            self.smoked += smoked * surplus;
            self.dried += dried * surplus;
        }
        self.held = stored.iter().sum();
    }
}

impl Domain for Level2 {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if !world.has_food() {
            return Err("the city has no quantity marked as food".into());
        }
        self.hunger = world.writes("hunger");
        self.household = world.reads("household");
        self.pantry_days = world.writes("pantry_days");
        self.store = world.writes("food");
        self.food_days = world.writes("food_days");
        self.outside = world.reads("food_from_outside");
        if let Some(r) = &self.set.reserves {
            if r.days <= 0.0 || r.extra_per_day < 0.0 {
                return Err("food: reserves need days above 0 and extra_per_day of 0 or more".into());
            }
            self.reserve = world.writes("reserve");
        }
        if let Some(p) = &self.set.preserve {
            self.preserved = world.writes("preserved");
            let ids = |foods: &[String]| foods.iter().map(|f| world.id(f)).collect::<Result<Vec<_>, _>>();
            if let Some(s) = &p.smoke {
                self.smoked_foods = ids(&s.foods)?;
                self.wood = world.id("wood")?;
            }
            if let Some(d) = &p.dry {
                self.dried_foods = ids(&d.foods)?;
            }
        }
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        self.run.resize(world.people.len(), 0);
        self.spent.resize(world.people.len(), 0.0); // the newly born and arrived are full
        let mut alive = vec![false; world.people.len()];
        for i in world.living() {
            alive[i] = true;
        }
        for i in (0..world.people.len()).filter(|&i| !alive[i]) {
            self.end_run(i);
        }
        let home = |i: usize| world.of(self.household, i) as usize;
        // Over everyone, since someone who has just died may still have brought food in.
        let top = (0..world.people.len()).map(home).max().unwrap_or(0).max(world.groups(self.store).saturating_sub(1));
        let quarter = (world.day % 365) as usize * 4 / 365;
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); top + 1];
        for i in world.living() {
            members[home(i)].push(i);
        }
        let kept = 1.0 - self.set.spoils_per_day;
        self.spoiled += (self.loose + (0..=top).map(|h| world.group(self.store, h)).sum::<f64>()) * self.set.spoils_per_day;
        self.loose *= kept;
        let mut larder: Vec<f64> = (0..=top).map(|h| world.group(self.store, h) * kept).collect();
        let mut to_share = 0.0;
        for i in 0..world.people.len() {
            let got = world.food_received(i);
            if got > 0.0 {
                self.taken_in += got;
                larder[home(i)] += got * (1.0 - self.set.shared_share);
                to_share += got * self.set.shared_share;
            }
        }
        let mut stored: Vec<f64> = vec![0.0; top + 1];
        if let Some(p) = &self.set.preserve {
            for h in 1..=top {
                stored[h] = world.group(self.preserved, h) * (1.0 - p.spoils_per_day);
                self.spoiled += world.group(self.preserved, h) * p.spoils_per_day;
                if members[h].is_empty() {
                    self.loose += std::mem::take(&mut stored[h]);
                }
            }
        }
        // An empty household's food, and anything outside a household, is pooled.
        for h in 0..=top {
            if h == 0 || members[h].is_empty() {
                self.loose += larder[h];
                larder[h] = 0.0;
            }
        }
        let need: Vec<f64> = members.iter().map(|m| m.iter().map(|&i| self.meal(world, i)).sum()).collect();
        self.loose += world.city(self.outside);
        self.taken_in += world.city(self.outside);
        // What is shared goes to every household by what it needs.
        let everyone: f64 = need.iter().skip(1).sum();
        if everyone > 0.0 {
            for h in 1..=top {
                larder[h] += to_share * need[h] / everyone;
            }
            self.shared += to_share;
        } else {
            self.loose += to_share;
        }
        // A household eats its preserved food before it counts as having run out.
        for h in 1..=top {
            let taken = (need[h] - larder[h]).clamp(0.0, stored[h]);
            larder[h] += taken;
            stored[h] -= taken;
        }
        // The pool goes first to households that have run out, then gifts follow.
        if let Some(keep) = self.set.give_above_days {
            for h in 1..=top {
                let spare = larder[h] - keep * need[h];
                if need[h] > 0.0 && spare > 0.0 {
                    larder[h] -= spare;
                    self.loose += spare;
                    self.given += spare;
                }
            }
        }
        for h in 1..=top {
            let short = need[h] - larder[h];
            if !members[h].is_empty() && short > 0.0 {
                let gift = short.min(self.loose);
                larder[h] += gift;
                self.loose -= gift;
            }
        }
        // Preserved food beyond what a household keeps also goes to those who have run out.
        if let Some(keep) = self.set.give_above_days {
            for h in 1..=top {
                for v in 1..=top {
                    let gift = (need[h] - larder[h]).min(stored[v] - keep * need[v]);
                    if v != h && !members[h].is_empty() && gift > 0.0 {
                        stored[v] -= gift;
                        larder[h] += gift;
                        self.given += gift;
                    }
                }
            }
        }

        for h in 1..=top {
            let short = need[h] - larder[h];
            if members[h].is_empty() || short <= 1e-9 || rng.draw(STEAL, h, world.day) >= self.set.steal_chance {
                continue;
            }
            let thieves: Vec<usize> = members[h].iter().copied().filter(|&i| world.age(i) >= self.set.adult_age).collect();
            let spare = |v: usize| larder[v] - need[v];
            let Some(victim) = (1..=top).filter(|&v| v != h && !members[v].is_empty() && spare(v) > 0.0).max_by(|&a, &b| spare(a).total_cmp(&spare(b))) else {
                continue;
            };
            if thieves.is_empty() {
                continue;
            }
            let taken = short.min(spare(victim));
            larder[victim] -= taken;
            larder[h] += taken;
            self.stolen += taken;
            self.thefts += 1;
            let thief = thieves[(rng.draw(THIEF, h, world.day) * thieves.len() as f64) as usize];
            if rng.draw(NOTICED, h, world.day) < self.set.noticed_chance {
                out.meet(thief, members[victim][0], false);
            }
        }

        self.preserve(world, out, &need, &mut larder, &mut stored);

        let (mut total, mut all_need) = (self.loose, 0.0);
        for h in 0..=top {
            if h > 0 && !members[h].is_empty() {
                let (sharing, weight, young) = (self.set.sharing, self.set.child_weight, self.set.adult_age);
                let meals: Vec<(usize, f64)> = members[h].iter().map(|&i| (i, self.meal(world, i))).collect();
                for (i, got) in serve(world, sharing, weight, young, &meals, &mut larder[h]) {
                    let fed = full(got, 1.0);
                    let missed = if fed { 0.0 } else { world.of(self.hunger, i) + (1.0 - got) };
                    out.set_person(self.hunger, i, missed);
                    self.quarter_days[quarter] += 1;
                    self.quarter_hungry[quarter] += !fed as u64;
                    self.quarter_danger[quarter] += (missed > 20.0) as u64;
                    if fed {
                        self.end_run(i);
                    } else {
                        self.run[i] += 1;
                    }
                    out.set_person(self.pantry_days, i, (larder[h] + stored[h]) / need[h]);
                    self.hungry += !fed as u64;
                    self.person_days += 1;
                    let meal = self.meal(world, i);
                    self.needed += meal;
                    self.eaten += got * meal;
                    self.under_half += (got < 0.5) as u64;
                    if let Some(r) = &self.set.reserves {
                        // A short day comes out of the body; a full one may add to it, from
                        // what the household still holds.
                        self.spent[i] = (self.spent[i] + (1.0 - got).max(0.0)).min(r.days);
                        if fed && meal > 0.0 {
                            let wanted = self.spent[i].min(r.extra_per_day) * meal;
                            let fresh = wanted.min(larder[h]);
                            let kept = (wanted - fresh).min(stored[h]);
                            larder[h] -= fresh;
                            stored[h] -= kept;
                            self.spent[i] -= (fresh + kept) / meal;
                            self.eaten += fresh + kept;
                        }
                        let share = 1.0 - self.spent[i] / r.days;
                        out.set_person(self.reserve, i, share);
                        self.reserve_sum += share;
                    }
                }
            }
            out.set_group(self.store, h, larder[h]);
            if self.set.preserve.is_some() {
                out.set_group(self.preserved, h, stored[h]);
            }
            total += larder[h] + stored[h];
            all_need += need[h];
        }
        self.in_store = total;
        out.set_city(self.food_days, if all_need > 0.0 { total / all_need } else { 0.0 });
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("days_hungry".into(), self.hungry as f64 / self.person_days.max(1) as f64));
        out.push(("food_given".into(), self.given));
        out.push(("food_shared".into(), self.shared));
        out.push(("food_stolen".into(), self.stolen));
        out.push(("thefts".into(), self.thefts as f64));
        out.push(("food_in".into(), self.taken_in));
        out.push(("food_eaten".into(), self.eaten));
        out.push(("food_spoiled".into(), self.spoiled));
        out.push(("food_in_store".into(), self.in_store));
        out.push(("meals_needed".into(), self.needed));
        out.push(("days_under_half".into(), self.under_half as f64 / self.person_days.max(1) as f64));
        for q in 0..4 {
            let days = self.quarter_days[q].max(1) as f64;
            out.push((format!("hungry_q{}", q + 1), self.quarter_hungry[q] as f64 / days));
            out.push((format!("starving_q{}", q + 1), self.quarter_danger[q] as f64 / days));
        }
        out.push(("hungry_stretch".into(), self.run_days as f64 / self.runs.max(1) as f64));
        out.push(("longest_stretch".into(), self.longest as f64));
        (self.quarter_days, self.quarter_hungry, self.quarter_danger, self.runs, self.run_days, self.longest) = ([0; 4], [0; 4], [0; 4], 0, 0, 0);
        (self.taken_in, self.eaten, self.spoiled, self.needed, self.under_half) = (0.0, 0.0, 0.0, 0.0, 0);
        if self.set.reserves.is_some() {
            out.push(("reserve".into(), self.reserve_sum / self.person_days.max(1) as f64));
            self.reserve_sum = 0.0;
        }
        if self.set.preserve.is_some() {
            out.push(("food_smoked".into(), self.smoked));
            out.push(("food_dried".into(), self.dried));
            out.push(("preserved_left".into(), self.held));
            (self.smoked, self.dried) = (0.0, 0.0);
        }
        (self.hungry, self.person_days, self.given, self.shared, self.stolen, self.thefts) = (0, 0, 0.0, 0.0, 0.0, 0);
    }
}
