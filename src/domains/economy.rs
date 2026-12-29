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
//!
//! Property (with law) and inequality belong here. Not modelled beyond money held.
//!
//! Stub, not implemented (from LiveTown's rules):
//! - Fines: paid from the household's money as far as it goes. A person harmed who lives in
//!   another home gets half, the town the rest. What is missing becomes a debt, repaid from
//!   half of all earnings, and it adds to stress.
//! - Tax: a share of the money above a tax-free amount goes to the treasury, and stops while
//!   the treasury already holds plenty. The treasury pays wages, pensions and common food.
//! - Money is never created or destroyed inside the town.
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - ownership of the catch, markets with bargaining, and trade with outside buyers;
//! - loans, debt and insurance;
//! - firms that employ people, and inequality that feeds into trust.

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

/// Level 2: outside buyers as well. Adults sell them fish caught beyond the town's need,
/// more the higher their price is against the food price, and the money comes into the
/// town from outside.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    food_price: f64,
    food_days_wanted: f64,
    wage_per_food: f64,
    wage_per_wood: f64,
    outside_price: f64,         // money for one fish
    price_swing: f64,           // share by which the outside price moves in a year or so
    fish_to_sell_per_day: f64,  // what one seller adds when the price equals the food price
}

struct Selling {
    outside_price: f64,
    price_swing: f64,
    per_day: f64,
    fish: Id,
    share: Id,
    cheats: Id,
    holdback: Id,
    banned: Id,
    sick: Id,
    sold: f64,
    earned: f64,
}

pub struct Economy {
    selling: Option<Selling>,
    set: Settings,
    money: Id,
    wood: Option<Id>,
    wealth_value: Id,
    price: Id,
    food_days: Id,
    tax: [Id; 2],  // rate and free amount, set by government
    rent: Id,      // set by real_estate
    owned: Id,     // houses each owns
    taxed: f64,
    rents: f64,
    wealth: Vec<f64>,
    wages: f64,
    unpaid: u64,
    meals: u64,
}

impl Economy {
    pub fn new(set: Settings) -> Self {
        Economy { selling: None, set, money: 0, wood: None, wealth_value: 0, price: 0, food_days: 0, tax: [0; 2], rent: 0, owned: 0, taxed: 0.0, rents: 0.0, wealth: Vec::new(), wages: 0.0, unpaid: 0, meals: 0 }
    }
}

impl Economy {
    pub fn market(m: Market) -> Self {
        let set = Settings { food_price: m.food_price, food_days_wanted: m.food_days_wanted, wage_per_food: m.wage_per_food, wage_per_wood: m.wage_per_wood };
        let selling = Selling { outside_price: m.outside_price, price_swing: m.price_swing, per_day: m.fish_to_sell_per_day, fish: 0, share: 0, cheats: 0, holdback: 0, banned: 0, sick: 0, sold: 0.0, earned: 0.0 };
        Economy { selling: Some(selling), ..Economy::new(set) }
    }

    /// Sells to outside buyers; what each adult earns goes straight to them.
    fn sell(&mut self, world: &World, out: &mut Intents) {
        let Some(m) = &mut self.selling else { return };
        let local = world.known(self.price, 0).unwrap_or(self.set.food_price).max(0.01);
        let price = m.outside_price * (1.0 + m.price_swing * (std::f64::consts::TAU * world.day as f64 / 500.0).sin());
        let each = m.per_day * (price / local).clamp(0.0, 3.0);
        let mut left = world.quantities[m.fish].stock;
        let caught = &world.quantities[m.fish].received;
        let share = world.city(m.share);
        for i in world.living().filter(|&i| world.age(i) >= 16.0) {
            if world.of(m.sick, i) > 0.0 || world.of(m.banned, i) > world.day as f64 {
                continue;
            }
            // Those who keep to the limit sell only what it still allows them.
            let allowed = if share > 0.0 && world.of(m.cheats, i) == 0.0 { (share - caught[i]).max(0.0) } else { f64::INFINITY };
            let fish = (each * (1.0 - world.of(m.holdback, i))).min(allowed).min(left).max(0.0);
            left -= fish;
            self.wealth[i] += fish * price;
            m.sold += fish;
            m.earned += fish * price;
        }
        out.add(m.fish, left - world.quantities[m.fish].stock);
    }
}

impl Domain for Economy {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.money = world.id("money")?;
        self.wood = world.id("wood").ok();
        self.wealth_value = world.writes("wealth");
        self.price = world.writes("food_price");
        self.food_days = world.reads("food_days");
        self.tax = ["tax_rate", "tax_free"].map(|n| world.reads(n));
        self.rent = world.reads("rent_due");
        self.owned = world.reads("houses_owned");
        if let Some(m) = &mut self.selling {
            m.fish = world.id("fish")?;
            m.share = world.reads("fish_share");
            m.cheats = world.reads("cheats");
            m.holdback = world.reads("holdback");
            m.banned = world.reads("banned_until");
            m.sick = world.reads("sick");
        }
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
        // Rent goes to the owners, by the houses each has; tax goes to the treasury.
        let mut rents = 0.0;
        for &i in &adults {
            let pays = world.of(self.rent, i).min(self.wealth[i]);
            self.wealth[i] -= pays;
            rents += pays;
        }
        let houses: f64 = adults.iter().map(|&i| world.of(self.owned, i)).sum();
        if houses > 0.0 {
            for &i in &adults {
                self.wealth[i] += rents * world.of(self.owned, i) / houses;
            }
            self.rents += rents;
        } else {
            paid += rents;
        }
        self.sell(world, out);
        let [rate, free] = self.tax.map(|id| world.city(id));
        for &i in &adults {
            let due = rate * (self.wealth[i] - free).max(0.0);
            self.wealth[i] -= due;
            paid += due;
            self.taxed += due;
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
        if let Some(m) = &mut self.selling {
            out.push(("fish_sold".into(), m.sold));
            out.push(("outside_earnings".into(), m.earned));
            (m.sold, m.earned) = (0.0, 0.0);
        }
        out.push(("taxes".into(), self.taxed));
        out.push(("rents".into(), self.rents));
        (self.wages, self.unpaid, self.meals, self.taxed, self.rents) = (0.0, 0, 0, 0.0, 0.0);
    }
}
