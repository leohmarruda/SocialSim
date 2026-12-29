//! The stable part: time, the register of people, shared quantities and values,
//! randomness and the settling of claims. It knows nothing about what they mean.

use serde::{Deserialize, Serialize};

/// How competing claims on a quantity are settled. Chosen per quantity by the city.
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sharing {
    /// If claims exceed the stock, everyone gets the same fraction of what they asked.
    Proportional,
    /// Claims are filled in full, in a new random order each day, until nothing is left.
    RandomOrder,
}

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Female,
    Male,
}

/// Who exists. An id is never reused.
pub struct Person {
    pub sex: Sex,
    born: i64, // day, negative if before the run
    pub parents: Option<(usize, usize)>,
    pub alive: bool,
    /// The day they died or moved away, and whether it was a move.
    pub gone: Option<(u32, bool)>,
}

/// One person in the family tree of a run.
#[derive(Serialize)]
pub struct Member {
    pub id: usize,
    pub sex: Sex,
    /// Mother and father; none for founders and newcomers.
    pub parents: Option<(usize, usize)>,
    /// Negative if born before the run.
    pub born: i64,
    pub died: Option<u32>,
    pub left: Option<u32>,
}

pub type Id = usize;

pub struct Quantity {
    pub name: String,
    pub stock: f64,
    pub sharing: Sharing,
    /// Whether people can eat it. Any such quantity counts as food.
    pub edible: bool,
    /// What each person was granted yesterday, visible to everyone.
    pub received: Vec<f64>,
}

/// A named number that one domain writes and any domain may read.
struct Value {
    name: String,
    data: Vec<f64>, // one per person, one per group, or a single one for the city
    per_person: bool,
}

/// One side of a tie between two people.
#[derive(Clone, Copy)]
pub struct Tie {
    pub other: usize,
    pub strength: f64, // 0 to 1
    pub trust: f64,    // 0 to 1, of this person in the other
}

/// A lasting romantic or sexual bond, between adults. A person may have several.
#[derive(Clone, Copy, PartialEq)]
pub enum Bond {
    Romantic,
    Sexual,
    /// Adolescents going out. Never sexual.
    Dating,
}

/// What two people did together.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// Any ordinary meeting.
    Meet,
    /// Consensual, between adults.
    Sex,
    /// Physical violence, by the first against the second.
    Assault,
    /// By the first against the second, both adults. An event only; nothing is described.
    SexualViolence,
}

/// Two people who met, and whether it went well.
#[derive(Clone, Copy)]
pub struct Contact {
    pub a: usize,
    pub b: usize,
    pub good: bool,
    pub act: Act,
}

pub struct World {
    pub day: u32,
    pub people: Vec<Person>,
    pub quantities: Vec<Quantity>,
    /// Each person's ties to others.
    pub ties: Vec<Vec<Tie>>,
    /// Who met yesterday.
    pub contacts: Vec<Contact>,
    values: Vec<Value>,
    /// What each person thinks of others, -1 to 1. One domain writes it.
    regard: Vec<Vec<(usize, f64)>>,
    /// Who is bonded to whom. One domain writes it, on both sides.
    bonds: Vec<Vec<(usize, Bond)>>,
}

impl World {
    pub fn new(quantities: Vec<Quantity>) -> Self {
        World { day: 0, people: Vec::new(), quantities, ties: Vec::new(), contacts: Vec::new(), values: Vec::new(), regard: Vec::new(), bonds: Vec::new() }
    }

    pub fn lovers(&self, person: usize) -> &[(usize, Bond)] {
        &self.bonds[person]
    }

    pub fn regard(&self, person: usize) -> &[(usize, f64)] {
        &self.regard[person]
    }

    /// What `person` thinks of `other`; 0 if nothing.
    pub fn regard_for(&self, person: usize, other: usize) -> f64 {
        self.regard[person].iter().find(|r| r.0 == other).map_or(0.0, |r| r.1)
    }

    /// What a person was granted yesterday of everything edible.
    pub fn food_received(&self, person: usize) -> f64 {
        self.quantities.iter().filter(|q| q.edible).map(|q| q.received[person]).sum()
    }

    pub fn has_food(&self) -> bool {
        self.quantities.iter().any(|q| q.edible)
    }

    pub fn id(&self, name: &str) -> Result<Id, String> {
        self.quantities
            .iter()
            .position(|q| q.name == name)
            .ok_or_else(|| format!("the city has no quantity '{name}'"))
    }

    /// The id of a value about each person, creating it at zero if it is new.
    pub fn person_value(&mut self, name: &str) -> Id {
        self.value(name, true)
    }

    /// The id of a value about the whole city, creating it at zero if it is new.
    pub fn city_value(&mut self, name: &str) -> Id {
        self.value(name, false)
    }

    fn value(&mut self, name: &str, per_person: bool) -> Id {
        if let Some(i) = self.values.iter().position(|v| v.name == name) {
            return i;
        }
        let data = vec![0.0; if per_person { self.people.len() } else { 1 }];
        self.values.push(Value { name: name.into(), data, per_person });
        self.values.len() - 1
    }

    /// The id of a value about groups of people, such as households. Groups are
    /// numbered by whichever domain forms them; one never written reads as zero.
    pub fn group_value(&mut self, name: &str) -> Id {
        self.value(name, false)
    }

    pub fn group(&self, value: Id, group: usize) -> f64 {
        self.values[value].data.get(group).copied().unwrap_or(0.0)
    }

    pub fn groups(&self, value: Id) -> usize {
        self.values[value].data.len()
    }

    pub fn of(&self, value: Id, person: usize) -> f64 {
        self.values[value].data[person]
    }

    pub fn city(&self, value: Id) -> f64 {
        self.values[value].data[0]
    }

    /// Age in years.
    pub fn age(&self, person: usize) -> f64 {
        (self.day as i64 - self.people[person].born) as f64 / 365.0
    }

    /// Everyone there has been, for the family tree.
    pub fn register(&self) -> Vec<Member> {
        let member = |(id, p): (usize, &Person)| {
            let day = |moved: bool| p.gone.filter(|g| g.1 == moved).map(|g| g.0);
            Member { id, sex: p.sex, parents: p.parents, born: p.born, died: day(false), left: day(true) }
        };
        self.people.iter().enumerate().map(member).collect()
    }

    pub fn living(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.people.len()).filter(|&i| self.people[i].alive)
    }

    /// Adds a person of the given age in years.
    pub fn add_person(&mut self, sex: Sex, age: f64, parents: Option<(usize, usize)>) {
        let born = self.day as i64 - (age * 365.0) as i64;
        self.people.push(Person { sex, born, parents, alive: true, gone: None });
        self.ties.push(Vec::new());
        self.regard.push(Vec::new());
        self.bonds.push(Vec::new());
        for q in &mut self.quantities {
            q.received.push(0.0);
        }
        for v in self.values.iter_mut().filter(|v| v.per_person) {
            v.data.push(0.0);
        }
    }
}

/// What domains ask for. Nothing changes until the engine settles it.
#[derive(Default)]
pub struct Intents {
    claims: Vec<(Id, usize, f64)>,
    additions: Vec<(Id, f64)>,
    writes: Vec<(Id, usize, f64)>,
    joining: Vec<(Sex, f64, Option<(usize, usize)>)>,
    gone: Vec<(usize, bool)>, // and whether they moved away
    contacts: Vec<Contact>,
    ties: Vec<(usize, Vec<Tie>)>,
    regard: Vec<(usize, Vec<(usize, f64)>)>,
    bonds: Vec<(usize, Vec<(usize, Bond)>)>,
}

impl Intents {
    pub fn claim(&mut self, quantity: Id, person: usize, amount: f64) {
        self.claims.push((quantity, person, amount));
    }
    pub fn add(&mut self, quantity: Id, amount: f64) {
        self.additions.push((quantity, amount));
    }
    pub fn set_person(&mut self, value: Id, person: usize, to: f64) {
        self.writes.push((value, person, to));
    }
    pub fn set_group(&mut self, value: Id, group: usize, to: f64) {
        self.writes.push((value, group, to));
    }
    pub fn set_city(&mut self, value: Id, to: f64) {
        self.writes.push((value, 0, to));
    }
    /// A birth (age 0, with parents) or an arrival from outside.
    pub fn join(&mut self, sex: Sex, age: f64, parents: Option<(usize, usize)>) {
        self.joining.push((sex, age, parents));
    }
    pub fn meet(&mut self, a: usize, b: usize, good: bool) {
        self.contacts.push(Contact { a, b, good, act: Act::Meet });
    }
    pub fn violence(&mut self, by: usize, against: usize, act: Act) {
        self.contacts.push(Contact { a: by, b: against, good: false, act });
    }
    pub fn sex(&mut self, a: usize, b: usize) {
        self.contacts.push(Contact { a, b, good: true, act: Act::Sex });
    }
    /// Replaces one person's ties. Only one domain should own them.
    pub fn set_ties(&mut self, person: usize, ties: Vec<Tie>) {
        self.ties.push((person, ties));
    }
    /// Replaces what one person thinks of others. Only one domain should own it.
    pub fn set_regard(&mut self, person: usize, regard: Vec<(usize, f64)>) {
        self.regard.push((person, regard));
    }
    pub fn set_bonds(&mut self, person: usize, bonds: Vec<(usize, Bond)>) {
        self.bonds.push((person, bonds));
    }
    pub fn die(&mut self, person: usize) {
        self.gone.push((person, false));
    }
    /// Moves away. Like a death, the person takes no further part.
    pub fn leave(&mut self, person: usize) {
        self.gone.push((person, true));
    }
}

pub type Indicators = Vec<(String, f64)>;

/// The contract every domain follows.
pub trait Domain {
    /// Look up the shared quantities and values it uses.
    fn init(&mut self, world: &mut World) -> Result<(), String>;
    /// Read the shared state and ask for changes.
    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents);
    /// Update private state from what happened.
    fn apply(&mut self, _world: &World) {}
    /// Indicators now. Counts and shares cover the time since the previous report.
    fn report(&mut self, _world: &World, _out: &mut Indicators) {}
    /// Asked once when a run ends: what this domain saw that helps explain how it went.
    fn explain(&self, _world: &World) -> Option<&'static str> {
        None
    }
}

/// A number in [0, 1) that depends only on (seed, stream, person, day), so the
/// order in which domains run cannot change it.
pub struct Rng(pub u64);

/// Stream used by the engine. Domains use their own, from 1 up.
const SHARING_STREAM: u64 = 0;

impl Rng {
    pub fn draw(&self, stream: u64, person: usize, day: u32) -> f64 {
        fn mix(x: u64) -> u64 {
            let mut x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            x ^ (x >> 31)
        }
        // The seed is scrambled first, so neighbouring seeds share nothing.
        let mut x = mix(self.0);
        for v in [stream, person as u64, day as u64] {
            x = mix(x.wrapping_add(v));
        }
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Sets the city's starting values before the first day.
pub fn settle_start(world: &mut World, intents: Intents) {
    for (value, person, to) in intents.writes {
        world.values[value].data[person] = to;
    }
}

/// One day: every domain proposes from the same view, the engine settles, then every domain updates.
pub fn step(world: &mut World, domains: &mut [Box<dyn Domain>], rng: &Rng) {
    let mut intents = Intents::default();
    for d in domains.iter_mut() {
        d.propose(world, rng, &mut intents);
    }
    let day = world.day;
    for (id, q) in world.quantities.iter_mut().enumerate() {
        let mut claims: Vec<(usize, f64)> =
            intents.claims.iter().filter(|c| c.0 == id).map(|c| (c.1, c.2)).collect();
        let asked: f64 = claims.iter().map(|c| c.1).sum();
        let fraction = match q.sharing {
            Sharing::Proportional if asked > q.stock => q.stock / asked,
            _ => 1.0,
        };
        if let Sharing::RandomOrder = q.sharing {
            claims.sort_by(|a, b| {
                rng.draw(SHARING_STREAM, a.0, day).total_cmp(&rng.draw(SHARING_STREAM, b.0, day))
            });
        }
        q.received.fill(0.0);
        let mut left = q.stock;
        for (person, amount) in claims {
            let granted = (amount * fraction).min(left);
            q.received[person] += granted;
            left -= granted;
        }
        let mut adds: Vec<f64> = intents.additions.iter().filter(|a| a.0 == id).map(|a| a.1).collect();
        adds.sort_by(f64::total_cmp); // so the sum does not depend on the order of domains
        let added: f64 = adds.into_iter().sum();
        q.stock = (left + added).max(0.0);
    }
    for (value, at, to) in intents.writes {
        let data = &mut world.values[value].data;
        if at >= data.len() {
            data.resize(at + 1, 0.0);
        }
        data[at] = to;
    }
    for (person, ties) in intents.ties {
        world.ties[person] = ties;
    }
    for (person, regard) in intents.regard {
        world.regard[person] = regard;
    }
    for (person, bonds) in intents.bonds {
        world.bonds[person] = bonds;
    }
    intents.contacts.sort_by_key(|c| (c.a, c.b, c.good, c.act));
    world.contacts = intents.contacts;
    // Someone who both died and moved on the same day is counted as dead.
    let mut gone = intents.gone;
    gone.sort();
    for (person, moved) in gone {
        let p = &mut world.people[person];
        if p.alive {
            (p.alive, p.gone) = (false, Some((day, moved)));
        }
    }
    world.day += 1;
    // Births before arrivals, so ids do not depend on which domain ran first.
    intents.joining.sort_by_key(|j| j.2.map_or((true, 0), |parents| (false, parents.0)));
    for (sex, age, parents) in intents.joining {
        world.add_person(sex, age, parents);
    }
    for d in domains.iter_mut() {
        d.apply(world);
    }
}
