//! Couples and other bonds, pregnancy, birth, ageing and death.
//!
//! Most people keep to one partner. A share are open to several, and take another only
//! when everyone already bonded to either of the two is open too. Bonds are romantic or
//! sexual, between adults, and between a woman and a man (same-sex bonds are not modelled
//! yet). Relatives bond only rarely. Romantic bonds end with death; sexual ones may end.
//! Where the interaction domain models sex, a pregnancy needs it.
//!
//! Writes each person's bonds, "partner" (1 + the first romantic partner, or 0) and
//! "open_to_many". Every rate here is a guess.

use crate::domains::common::{circles, degree, may_attract};
use crate::engine::{Act, Bond, Domain, Id, Indicators, Intents, Rng, Sex, World};
use serde::Deserialize;

const DEATH: u64 = 2;
const CONCEIVE: u64 = 3;
const CHILD_SEX: u64 = 4;
const OPEN: u64 = 100;
const SEEK: u64 = 101;
const CHOOSE: u64 = 102;
const KIND_OF_BOND: u64 = 103;
const PART: u64 = 104; // plus 1000 per other person
const FATHER: u64 = 105;

const MOST_BONDS: usize = 4;
const SEEK_PER_DAY: f64 = 0.003;
const SEXUAL_ENDS_PER_DAY: f64 = 1.0 / 365.0;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    adult_age: f64,
    last_fertile_age: f64,
    conceive_per_day: f64,
    pregnancy_days: u32,
    /// Chance of pregnancy from one act, used instead of the daily one where sex is modelled.
    #[serde(default = "per_act")]
    conceive_per_act: f64,
    /// Share of people open to several partners.
    #[serde(default = "open_share")]
    non_monogamous_share: f64,
}

fn open_share() -> f64 {
    0.05
}

fn per_act() -> f64 {
    0.019
}

#[derive(Clone, Default)]
struct Life {
    bonds: Vec<(usize, Bond)>,
    due: Option<(u32, usize)>, // day of birth, father
    last_birth: Option<u32>,
}

pub struct Demography {
    set: Settings,
    hunger: Id,
    sheltered: Id,
    partner: Id, // published: 1 + the partner's id, or 0
    sex_modelled: Id,
    open: Id,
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
        Demography { set, hunger: 0, sheltered: 0, partner: 0, sex_modelled: 0, open: 0, life: Vec::new(), births: 0, deaths: [0; 3], ever_born: false, peak: 0, since_peak: [0; 3], couples: 0 }
    }
}

impl Life {
    fn partnered(&self) -> bool {
        self.bonds.iter().any(|b| b.1 == Bond::Romantic)
    }
}

impl Demography {
    fn open_to_many(&self, rng: &Rng, i: usize) -> bool {
        rng.draw(OPEN, i, 0) < self.set.non_monogamous_share
    }

    fn bond(&mut self, a: usize, b: usize, kind: Bond) {
        self.life[a].bonds.push((b, kind));
        self.life[b].bonds.push((a, kind));
    }

    /// Both open, as is everyone already bonded to either, and room for one more.
    fn may_add(&self, rng: &Rng, a: usize, b: usize) -> bool {
        [a, b].iter().all(|&i| {
            let held = &self.life[i].bonds;
            held.len() < MOST_BONDS && self.open_to_many(rng, i) && held.iter().all(|l| self.open_to_many(rng, l.0))
        }) && !self.life[a].bonds.iter().any(|l| l.0 == b)
    }

    fn form_bonds(&mut self, world: &World, rng: &Rng) {
        let day = world.day;
        let grown = self.set.adult_age.max(18.0);
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= grown).collect();
        let sex = |i: usize| world.people[i].sex;
        // First couples: someone unrelated if there is anyone, else a relative in the rare
        // case that the two are drawn to each other.
        for &w in adults.iter().filter(|&&i| sex(i) == Sex::Female) {
            if self.life[w].partnered() {
                continue;
            }
            let free = |m: usize| sex(m) == Sex::Male && !self.life[m].partnered() && self.life[m].bonds.is_empty();
            // Those open to several partners look first for others who are.
            let alike = |m: usize| self.open_to_many(rng, m) == self.open_to_many(rng, w);
            let stranger = |m: usize| free(m) && degree(world, w, m) == 0;
            let found = adults
                .iter()
                .copied()
                .find(|&m| stranger(m) && alike(m))
                .or_else(|| adults.iter().copied().find(|&m| stranger(m)))
                .or_else(|| adults.iter().copied().find(|&m| free(m) && may_attract(world, rng, w, m)));
            if let Some(m) = found {
                if self.life[w].bonds.is_empty() {
                    self.bond(w, m, Bond::Romantic);
                }
            }
        }
        // Sexual bonds may end.
        for &a in &adults {
            let ended: Vec<usize> = self.life[a]
                .bonds
                .iter()
                .filter(|l| l.0 > a && l.1 == Bond::Sexual && rng.draw(PART + 1000 * l.0 as u64, a, day) < SEXUAL_ENDS_PER_DAY)
                .map(|l| l.0)
                .collect();
            for b in ended {
                self.life[a].bonds.retain(|l| l.0 != b);
                self.life[b].bonds.retain(|l| l.0 != a);
            }
        }
        // Further bonds, mostly with someone already known.
        for &a in &adults {
            if !self.open_to_many(rng, a) || rng.draw(SEEK, a, day) >= SEEK_PER_DAY {
                continue;
            }
            let can = |b: usize| world.age(b) >= grown && world.people[b].alive && sex(b) != sex(a) && self.may_add(rng, a, b) && may_attract(world, rng, a, b);
            let mut choice: Vec<usize> = world.ties[a].iter().map(|t| t.other).filter(|&b| can(b)).collect();
            if choice.is_empty() {
                choice = adults.iter().copied().filter(|&b| can(b)).collect();
            }
            if choice.is_empty() {
                continue;
            }
            let b = choice[(rng.draw(CHOOSE, a, day) * choice.len() as f64) as usize];
            let kind = if rng.draw(KIND_OF_BOND, a, day) < 0.5 { Bond::Romantic } else { Bond::Sexual };
            self.bond(a, b, kind);
        }
    }
}

impl Domain for Demography {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.hunger = world.person_value("hunger");
        self.sheltered = world.person_value("sheltered");
        self.partner = world.person_value("partner");
        self.sex_modelled = world.city_value("sex_modelled");
        self.open = world.person_value("open_to_many");
        self.life = vec![Life::default(); world.people.len()];
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        let grown = self.set.adult_age.max(18.0);
        let women: Vec<usize> = world.living().filter(|&i| world.people[i].sex == Sex::Female && world.age(i) >= grown).collect();
        self.life.resize(world.people.len(), Life::default());
        self.form_bonds(world, rng);
        for i in world.living() {
            let bonds = &self.life[i].bonds;
            let first = bonds.iter().find(|l| l.1 == Bond::Romantic);
            out.set_person(self.partner, i, first.map_or(0.0, |l| (l.0 + 1) as f64));
            out.set_person(self.open, i, self.open_to_many(rng, i) as u8 as f64);
            out.set_bonds(i, bonds.clone());
        }
        // The dead hold no bonds. The living still see theirs on the day of a death.
        for i in (0..world.people.len()).filter(|&i| !world.people[i].alive && !world.lovers(i).is_empty()) {
            out.set_bonds(i, Vec::new());
        }
        // Pregnancy and birth.
        for &w in &women {
            let life = &self.life[w];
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
            // The chance today, and who the father would be: one of the men concerned.
            let modelled = world.city(self.sex_modelled) > 0.0;
            let men: Vec<usize> = if modelled {
                world.contacts.iter()
                    .filter(|c| c.act == Act::Sex && (c.a == w || c.b == w))
                    .map(|c| if c.a == w { c.b } else { c.a })
                    .filter(|&m| world.people[m].sex == Sex::Male)
                    .collect()
            } else {
                life.bonds.iter().map(|l| l.0).filter(|&m| world.people[m].sex == Sex::Male).collect()
            };
            let chance = if modelled { self.set.conceive_per_act } else { self.set.conceive_per_day };
            let father = men.get((rng.draw(FATHER, w, day) * men.len() as f64) as usize).copied();
            if let Some(m) = father {
                if rested
                    && world.age(w) <= self.set.last_fertile_age
                    && world.of(self.hunger, w) == 0.0
                    && world.of(self.sheltered, w) > 0.0
                    && rng.draw(CONCEIVE, w, day) < chance
                {
                    self.life[w].due = Some((day + self.set.pregnancy_days, m));
                }
            }
        }
        self.couples = women
            .iter()
            .filter(|&&w| !self.life[w].bonds.is_empty() && world.age(w) <= self.set.last_fertile_age)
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
    }

    fn apply(&mut self, world: &World) {
        self.life.resize(world.people.len(), Life::default());
        for i in 0..self.life.len() {
            if !world.people[i].alive {
                for (other, _) in std::mem::take(&mut self.life[i].bonds) {
                    self.life[other].bonds.retain(|l| l.0 != i);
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
        // Bonds as they stand.
        let (mut several, mut related) = (0usize, 0usize);
        for i in world.living() {
            several += (world.lovers(i).len() >= 2) as usize;
            related += world.lovers(i).iter().filter(|l| l.0 > i && degree(world, i, l.0) > 0).count();
        }
        let groups = circles(world.people.len(), |i| world.lovers(i).iter().map(|l| l.0).filter(|&o| world.people[o].alive).collect());
        out.push(("several_partners_share".into(), several as f64 / alive.max(1) as f64));
        out.push(("polycules".into(), groups.iter().filter(|&&g| g >= 3).count() as f64));
        out.push(("largest_polycule".into(), groups.iter().copied().filter(|&g| g >= 3).max().unwrap_or(0) as f64));
        out.push(("related_couples".into(), related as f64));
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
