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
    /// What a domain said took them.
    pub cause: Option<&'static str>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<&'static str>,
}

/// One day as it stood, for inspecting a run. The engine only names what was declared.
#[derive(Serialize)]
pub struct Snapshot {
    pub stocks: std::collections::BTreeMap<String, f64>,
    pub city: std::collections::BTreeMap<&'static str, f64>,
    pub names: Vec<&'static str>,
    pub got_names: Vec<String>,
    /// Id, the values named in `names`, and what was received of those in `got_names`.
    pub people: Vec<(usize, Vec<Option<f64>>, Vec<f64>)>,
    /// Who met: the two, whether it went well, and what they did.
    pub met: Vec<(usize, usize, bool, &'static str)>,
    /// Person, relation and what they hold about others; only on some days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<(usize, &'static str, Vec<(usize, f64, f64)>)>>,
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

/// What a shared value is about.
#[derive(Clone, Copy, PartialEq)]
pub enum Scope {
    Person,
    Group,
    City,
}

/// The declaration of a shared value.
#[derive(Clone, Copy)]
pub struct Shared {
    pub name: &'static str,
    pub scope: Scope,
    pub unit: &'static str,
    pub min: f64,
    pub max: f64,
}

/// The declaration of a relation: two numbers one person holds about another.
#[derive(Clone, Copy)]
pub struct Relation {
    pub name: &'static str,
    pub meaning: &'static str,
}

/// One person's side of a relation with another.
#[derive(Clone, Copy)]
pub struct Link {
    pub other: usize,
    pub values: [f64; 2],
}

/// Who writes and who reads something in this run.
#[derive(Default, Clone)]
struct Use {
    writer: Option<usize>,
    readers: Vec<usize>,
}

struct Value {
    spec: Shared,
    data: Vec<f64>, // NaN where nothing has been written
    wired: Use,
}

struct Linked {
    spec: Relation,
    of: Vec<Vec<Link>>,
    wired: Use,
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
    /// Who met yesterday.
    pub contacts: Vec<Contact>,
    values: Vec<Value>,
    relations: Vec<Linked>,
    /// The domain being set up, and what it declared wrongly.
    declaring: (usize, &'static str),
    names: Vec<String>,
    mistakes: Vec<String>,
    /// Time each domain has taken, by its position, and the person-days simulated.
    pub spent: Vec<std::time::Duration>,
    pub person_days: u64,
}

impl World {
    pub fn new(quantities: Vec<Quantity>, values: &[Shared], relations: &[Relation]) -> Self {
        let values = values
            .iter()
            .map(|&spec| Value { spec, data: if spec.scope == Scope::City { vec![f64::NAN] } else { Vec::new() }, wired: Use::default() })
            .collect();
        let relations = relations.iter().map(|&spec| Linked { spec, of: Vec::new(), wired: Use::default() }).collect();
        World { day: 0, people: Vec::new(), quantities, contacts: Vec::new(), values, relations, declaring: (0, ""), names: Vec::new(), mistakes: Vec::new(), spent: Vec::new(), person_days: 0 }
    }

    /// The domain whose declarations follow.
    pub fn declare_for(&mut self, name: &str) {
        self.declaring = (self.names.len(), "");
        self.names.push(name.to_string());
    }

    fn find(&mut self, name: &str) -> Id {
        self.values.iter().position(|v| v.spec.name == name).unwrap_or_else(|| {
            self.mistakes.push(format!("'{}' uses '{name}', which is not a shared value", self.names[self.declaring.0]));
            0
        })
    }

    fn declare(wired: &mut Use, domain: usize, writes: bool, name: &str, names: &[String], mistakes: &mut Vec<String>) {
        if !writes {
            if !wired.readers.contains(&domain) {
                wired.readers.push(domain);
            }
        } else if wired.writer.is_some_and(|w| w != domain) {
            mistakes.push(format!("both '{}' and '{}' write '{name}'", names[wired.writer.expect("some")], names[domain]));
        } else {
            wired.writer = Some(domain);
        }
    }

    /// Declares that the domain reads a shared value, and gives its id.
    pub fn reads(&mut self, name: &str) -> Id {
        let id = self.find(name);
        World::declare(&mut self.values[id].wired, self.declaring.0, false, name, &self.names, &mut self.mistakes);
        id
    }

    /// Declares that the domain writes a shared value, and gives its id.
    pub fn writes(&mut self, name: &str) -> Id {
        let id = self.find(name);
        World::declare(&mut self.values[id].wired, self.declaring.0, true, name, &self.names, &mut self.mistakes);
        id
    }

    pub fn reads_relation(&mut self, id: Id) {
        let r = &mut self.relations[id];
        World::declare(&mut r.wired, self.declaring.0, false, r.spec.name, &self.names, &mut self.mistakes);
    }

    pub fn writes_relation(&mut self, id: Id) {
        let r = &mut self.relations[id];
        World::declare(&mut r.wired, self.declaring.0, true, r.spec.name, &self.names, &mut self.mistakes);
    }

    /// Whether every declaration so far was sound.
    pub fn check(&self) -> Result<(), String> {
        if self.mistakes.is_empty() { Ok(()) } else { Err(self.mistakes.join("; ")) }
    }

    /// Which domain writes each shared thing in use, and which read it.
    pub fn wiring(&self) -> std::collections::BTreeMap<String, (Option<String>, Vec<String>)> {
        let named = |u: &Use| (u.writer.map(|w| self.names[w].clone()), u.readers.iter().map(|&r| self.names[r].clone()).collect::<Vec<_>>());
        let values = self.values.iter().map(|v| (v.spec.name, &v.wired));
        values
            .chain(self.relations.iter().map(|r| (r.spec.name, &r.wired)))
            .filter(|(_, u)| u.writer.is_some() || !u.readers.is_empty())
            .map(|(name, u)| {
                let (writer, mut readers) = named(u);
                readers.sort();
                (name.to_string(), (writer, readers))
            })
            .collect()
    }

    /// The id of a shared value, for setting the city's starting figures.
    pub fn value_named(&self, name: &str) -> Result<Id, String> {
        self.values.iter().position(|v| v.spec.name == name).ok_or_else(|| format!("'{name}' is not a shared value"))
    }

    pub fn links(&self, relation: Id, person: usize) -> &[Link] {
        &self.relations[relation].of[person]
    }

    /// The first number `person` holds about `other`; 0 if nothing.
    pub fn link_to(&self, relation: Id, person: usize, other: usize) -> f64 {
        self.links(relation, person).iter().find(|l| l.other == other).map_or(0.0, |l| l.values[0])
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

    /// A value as it was last written, or nothing.
    pub fn known(&self, value: Id, at: usize) -> Option<f64> {
        self.values[value].data.get(at).copied().filter(|x| !x.is_nan())
    }

    /// A value about a group of people. Groups are numbered by whichever domain forms them.
    pub fn group(&self, value: Id, group: usize) -> f64 {
        self.known(value, group).unwrap_or(0.0)
    }

    /// One more than the highest group written.
    pub fn groups(&self, value: Id) -> usize {
        self.values[value].data.len()
    }

    pub fn of(&self, value: Id, person: usize) -> f64 {
        let x = self.values[value].data[person];
        if x.is_nan() { 0.0 } else { x }
    }

    pub fn city(&self, value: Id) -> f64 {
        self.of(value, 0)
    }

    /// Age in years.
    pub fn age(&self, person: usize) -> f64 {
        (self.day as i64 - self.people[person].born) as f64 / 365.0
    }

    /// Everyone there has been, for the family tree.
    pub fn register(&self) -> Vec<Member> {
        let member = |(id, p): (usize, &Person)| {
            let day = |moved: bool| p.gone.filter(|g| g.1 == moved).map(|g| g.0);
            Member { id, sex: p.sex, parents: p.parents, born: p.born, died: day(false), left: day(true), cause: p.cause }
        };
        self.people.iter().enumerate().map(member).collect()
    }

    /// What can be seen of the living (or of `only` those) today.
    pub fn snapshot(&self, only: &[usize], with_links: bool) -> Snapshot {
        // Three figures are enough to read, and keep the page small.
        let short = |x: f64| if x == 0.0 || !x.is_finite() { 0.0 } else { format!("{x:.3e}").parse().unwrap_or(x) };
        let shown: Vec<usize> = self.living().filter(|&i| only.is_empty() || only.contains(&i)).collect();
        let used = |v: &&Value| v.wired.writer.is_some();
        let person: Vec<&Value> = self.values.iter().filter(used).filter(|v| v.spec.scope == Scope::Person).collect();
        let at = |v: &Value, i: usize| v.data.get(i).copied().filter(|x| !x.is_nan()).map(short);
        let seen = |i: usize| only.is_empty() || only.contains(&i);
        Snapshot {
            stocks: self.quantities.iter().map(|q| (q.name.clone(), short(q.stock))).collect(),
            city: self.values.iter().filter(used).filter(|v| v.spec.scope == Scope::City).filter_map(|v| Some((v.spec.name, at(v, 0)?))).collect(),
            names: person.iter().map(|v| v.spec.name).collect(),
            got_names: self.quantities.iter().map(|q| q.name.clone()).collect(),
            people: shown.iter().map(|&i| (i, person.iter().map(|v| at(v, i)).collect(), self.quantities.iter().map(|q| short(q.received[i])).collect())).collect(),
            met: self
                .contacts
                .iter()
                .filter(|c| seen(c.a) || seen(c.b))
                .map(|c| {
                    let act = match c.act {
                        Act::Meet => "meet",
                        Act::Sex => "sex",
                        Act::Assault => "assault",
                        Act::SexualViolence => "sexual_violence",
                    };
                    (c.a, c.b, c.good, act)
                })
                .collect(),
            links: with_links.then(|| {
                let of = |i: usize| self.relations.iter().filter(move |r| !r.of[i].is_empty()).map(move |r| (i, r.spec.name, r.of[i].iter().map(|l| (l.other, short(l.values[0]), short(l.values[1]))).collect()));
                shown.iter().flat_map(|&i| of(i)).collect()
            }),
        }
    }

    pub fn living(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.people.len()).filter(|&i| self.people[i].alive)
    }

    /// Adds a person of the given age in years.
    pub fn add_person(&mut self, sex: Sex, age: f64, parents: Option<(usize, usize)>) {
        let born = self.day as i64 - (age * 365.0) as i64;
        self.people.push(Person { sex, born, parents, alive: true, gone: None, cause: None });
        for r in &mut self.relations {
            r.of.push(Vec::new());
        }
        for q in &mut self.quantities {
            q.received.push(0.0);
        }
        for v in self.values.iter_mut().filter(|v| v.spec.scope == Scope::Person) {
            v.data.push(f64::NAN);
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
    gone: Vec<(usize, bool, &'static str)>, // whether they moved away, and why they are gone
    contacts: Vec<Contact>,
    links: Vec<(Id, usize, Vec<Link>)>,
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
    /// Replaces what one person holds about others in a relation.
    pub fn set_links(&mut self, relation: Id, person: usize, links: Vec<Link>) {
        self.links.push((relation, person, links));
    }
    pub fn die(&mut self, person: usize, cause: &'static str) {
        self.gone.push((person, false, cause));
    }
    /// Moves away. Like a death, the person takes no further part.
    pub fn leave(&mut self, person: usize) {
        self.gone.push((person, true, ""));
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
    for (value, at, to) in intents.writes {
        world.values[value].data[at] = to;
    }
}

/// One day: every domain proposes from the same view, the engine settles, then every domain updates.
pub fn step(world: &mut World, domains: &mut [Box<dyn Domain>], rng: &Rng) {
    let mut intents = Intents::default();
    for (n, d) in domains.iter_mut().enumerate() {
        let (writes, links) = (intents.writes.len(), intents.links.len());
        let began = std::time::Instant::now();
        d.propose(world, rng, &mut intents);
        world.spent.resize(world.spent.len().max(n + 1), Default::default());
        world.spent[n] += began.elapsed();
        // A domain may only write what it declared.
        for &(value, _, to) in &intents.writes[writes..] {
            let v = &world.values[value];
            assert!(v.wired.writer == Some(n), "'{}' writes '{}' without declaring it", world.names[n], v.spec.name);
            assert!(to >= v.spec.min - 1e-6 && to <= v.spec.max + 1e-6, "'{}' wrote {to} to '{}' ({})", world.names[n], v.spec.name, v.spec.unit);
        }
        for &(relation, _, _) in &intents.links[links..] {
            let r = &world.relations[relation];
            assert!(r.wired.writer == Some(n), "'{}' writes '{}' ({}) without declaring it", world.names[n], r.spec.name, r.spec.meaning);
        }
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
            data.resize(at + 1, f64::NAN);
        }
        data[at] = to;
    }
    for (relation, person, links) in intents.links {
        world.relations[relation].of[person] = links;
    }
    intents.contacts.sort_by_key(|c| (c.a, c.b, c.good, c.act));
    world.contacts = intents.contacts;
    // Someone who both died and moved on the same day is counted as dead.
    let mut gone = intents.gone;
    gone.sort();
    for (person, moved, cause) in gone {
        let p = &mut world.people[person];
        if p.alive {
            (p.alive, p.gone, p.cause) = (false, Some((day, moved)), (!moved).then_some(cause));
        }
    }
    world.day += 1;
    // Births before arrivals, so ids do not depend on which domain ran first.
    intents.joining.sort_by_key(|j| j.2.map_or((true, 0), |parents| (false, parents.0)));
    for (sex, age, parents) in intents.joining {
        world.add_person(sex, age, parents);
    }
    for (n, d) in domains.iter_mut().enumerate() {
        let began = std::time::Instant::now();
        d.apply(world);
        world.spent[n] += began.elapsed();
    }
    world.person_days += world.living().count() as u64;
}
