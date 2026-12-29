//! Real estate: who owns which house (needs geography level 2 for the houses). An unowned
//! house goes to an adult living in it; at death it passes to a child, or to nobody.
//! Adults who own nothing and are not the owner's children pay rent to the owner (the
//! economy domain moves the money).
//!
//! Not modelled yet: buying and selling, prices, land and plots, public buildings.
//! All figures are guesses.
//!
//! Level 0: the module is left out.
//!
//! Writes, for each person, "houses_owned" and "rent_due" (money a day).
//!
//! Future ideas:
//! - buying, selling and prices by position;
//! - land and fishing grounds as property;
//! - eviction, homelessness and public housing.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    rent_per_day: f64,
}

pub struct RealEstate {
    set: Settings,
    house: Id,
    owned: Id,
    rent: Id,
    owner: BTreeMap<u64, usize>, // house number to person
    tenants: usize,
    owners: usize,
}

impl RealEstate {
    pub fn new(set: Settings) -> Self {
        RealEstate { set, house: 0, owned: 0, rent: 0, owner: BTreeMap::new(), tenants: 0, owners: 0 }
    }
}

impl Domain for RealEstate {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.rent_per_day < 0.0 {
            return Err("real_estate: rent_per_day is not below 0".into());
        }
        self.house = world.reads("home_house");
        self.owned = world.writes("houses_owned");
        self.rent = world.writes("rent_due");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let child_of = |c: usize, p: usize| world.people[c].parents.is_some_and(|(m, f)| m == p || f == p);
        let gone: Vec<(u64, usize)> = self.owner.iter().filter(|o| !world.people[*o.1].alive).map(|o| (*o.0, *o.1)).collect();
        for (house, was) in gone {
            match world.living().find(|&c| child_of(c, was)) {
                Some(heir) => self.owner.insert(house, heir),
                None => self.owner.remove(&house),
            };
        }
        let mut owned = vec![0u32; world.people.len()];
        for &p in self.owner.values() {
            owned[p] += 1;
        }
        for i in world.living() {
            let house = world.of(self.house, i) as u64;
            if house > 0 && world.age(i) >= 18.0 && owned[i] == 0 && !self.owner.contains_key(&house) {
                self.owner.insert(house, i);
                owned[i] += 1;
            }
        }
        (self.tenants, self.owners) = (0, 0);
        for i in world.living() {
            let owner = self.owner.get(&(world.of(self.house, i) as u64));
            let pays = world.age(i) >= 18.0 && owned[i] == 0 && owner.is_some_and(|&o| !child_of(i, o));
            out.set_person(self.owned, i, owned[i] as f64);
            out.set_person(self.rent, i, if pays { self.set.rent_per_day } else { 0.0 });
            self.tenants += pays as usize;
            self.owners += (owned[i] > 0) as usize;
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("owners".into(), self.owners as f64));
        out.push(("tenants".into(), self.tenants as f64));
    }
}
