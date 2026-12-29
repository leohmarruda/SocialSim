//! Economy, level 1: accounts only. The town treasury (the city's "money") pays wages for
//! what people bring in, and they pay it back for their meals at a price that rises when
//! the larder is low. Food is still shared by need, so no one goes without for being poor.
//! The dead leave their money to their children. Nothing else depends on it yet except
//! what is read from "wealth".
//!
//! Writes "wealth" for each person and the city's "food_price".
//!
//! Not modelled yet: private property in food, trade between towns, travelling sellers,
//! firms, employment, trades and skills, credit and debt, taxes, rents, fines paid in
//! money, farming as work.

use crate::engine::{Domain, Id, Indicators, Intents, World, Rng};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    food_price: f64, // for a meal when the larder holds what is wanted
    food_days_wanted: f64,
    wage_per_food: f64,
    wage_per_wood: f64,
}

pub struct Economy {
    set: Settings,
    money: Id,
    wood: Option<Id>,
    wealth_value: Id,
    price: Id,
    food_days: Id,
    wealth: Vec<f64>,
    wages: f64,
    unpaid: u64,
    meals: u64,
}

impl Economy {
    pub fn new(set: Settings) -> Self {
        Economy { set, money: 0, wood: None, wealth_value: 0, price: 0, food_days: 0, wealth: Vec::new(), wages: 0.0, unpaid: 0, meals: 0 }
    }
}

impl Domain for Economy {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.money = world.id("money")?;
        self.wood = world.id("wood").ok();
        self.wealth_value = world.writes("wealth");
        self.price = world.writes("food_price");
        self.food_days = world.reads("food_days");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.wealth.resize(world.people.len(), 0.0);
        // What the dead held goes to their living children, or back to the treasury.
        let mut returned = 0.0;
        for i in 0..world.people.len() {
            if world.people[i].alive || self.wealth[i] == 0.0 {
                continue;
            }
            let left = std::mem::take(&mut self.wealth[i]);
            let heirs: Vec<usize> = world.living().filter(|&c| world.people[c].parents.is_some_and(|(m, f)| m == i || f == i)).collect();
            for &h in &heirs {
                self.wealth[h] += left / heirs.len() as f64;
            }
            if heirs.is_empty() {
                returned += left;
            }
        }
        // Wages, cut back if the treasury cannot pay them in full.
        let earned: Vec<(usize, f64)> = world
            .living()
            .map(|i| {
                let wood = self.wood.map_or(0.0, |w| world.quantities[w].received[i]);
                (i, world.food_received(i) * self.set.wage_per_food + wood * self.set.wage_per_wood)
            })
            .collect();
        let owed: f64 = earned.iter().map(|e| e.1).sum();
        let can = if owed > 0.0 { (world.quantities[self.money].stock / owed).min(1.0) } else { 0.0 };
        for (i, wage) in earned {
            self.wealth[i] += wage * can;
        }
        self.wages += owed * can;
        // Meals: adults pay for themselves, and an equal part of the children's.
        let stored = world.city(self.food_days);
        let price = self.set.food_price * (self.set.food_days_wanted / stored.max(1.0)).clamp(0.5, 4.0);
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= 16.0).collect();
        let children = world.living().count() - adults.len();
        let each = price * (1.0 + 0.6 * children as f64 / adults.len().max(1) as f64);
        let mut paid = 0.0;
        for &i in &adults {
            let pays = each.min(self.wealth[i]);
            self.wealth[i] -= pays;
            paid += pays;
            self.meals += 1;
            self.unpaid += (pays < each - 1e-9) as u64;
        }
        out.add(self.money, paid + returned - owed * can);
        out.set_city(self.price, price);
        for i in world.living() {
            out.set_person(self.wealth_value, i, self.wealth[i]);
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let mut held: Vec<f64> = world.living().filter(|&i| world.age(i) >= 16.0).map(|i| world.of(self.wealth_value, i)).collect();
        held.sort_by(f64::total_cmp);
        let (n, total) = (held.len() as f64, held.iter().sum::<f64>());
        let ranked: f64 = held.iter().enumerate().map(|(k, w)| (k as f64 + 1.0) * w).sum();
        let gini = if total > 0.0 { 2.0 * ranked / (n * total) - (n + 1.0) / n } else { 0.0 };
        out.push(("money_held".into(), total));
        out.push(("wealth_gini".into(), gini));
        out.push(("food_price".into(), world.city(self.price)));
        out.push(("wages".into(), self.wages));
        out.push(("unable_to_pay_share".into(), self.unpaid as f64 / self.meals.max(1) as f64));
        (self.wages, self.unpaid, self.meals) = (0.0, 0, 0);
    }
}

/// Level 0: what a day's work pays, from the town's money. Nothing is bought.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        pay_per_day_worked: f64,
    }

    pub struct Level0 {
        set: Settings,
        money: usize,
        wood: Option<usize>,
        wealth: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, money: 0, wood: None, wealth: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.money = world.id("money")?;
            self.wood = world.id("wood").ok();
            self.wealth = world.writes("wealth");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            let worked: Vec<usize> = world
                .living()
                .filter(|&i| world.food_received(i) > 0.0 || self.wood.is_some_and(|w| world.quantities[w].received[i] > 0.0))
                .collect();
            let owed = self.set.pay_per_day_worked * worked.len() as f64;
            let paid = if owed > 0.0 { (world.quantities[self.money].stock / owed).min(1.0) } else { 0.0 };
            for i in worked {
                out.set_person(self.wealth, i, world.of(self.wealth, i) + self.set.pay_per_day_worked * paid);
            }
            out.add(self.money, -owed * paid);
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            out.push(("money_held".into(), world.living().map(|i| world.of(self.wealth, i)).sum()));
        }
    }
}
