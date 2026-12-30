//! What several domains read from the shared state in the same way. Helpers only:
//! domains still never call each other.
//!
//! Future ideas:
//! - shared notions of household and neighbourhood, so modules agree on who is near whom.

use crate::domains::vocabulary::{BONDS, TIES};
use crate::engine::{Link, Rng, Sex, World};

/// A lasting romantic or sexual bond between adults, or adolescents dating. A person may
/// have several.
#[derive(Clone, Copy, PartialEq)]
pub enum Bond {
    Romantic,
    Sexual,
    /// Adolescents going out. Never sexual.
    Dating,
}

/// The age from which people fish, and so choose whether to keep to the limit.
pub const WORKING_AGE: f64 = 16.0;

/// Whether someone will be of working age tomorrow, when a choice made today is acted on.
pub fn chooses(world: &World, person: usize) -> bool {
    world.age(person) + 1.0 / 365.0 >= WORKING_AGE - 1e-9
}

/// The two numbers of a tie.
pub trait TieLink {
    fn strength(&self) -> f64;
    fn trust(&self) -> f64;
}
impl TieLink for Link {
    fn strength(&self) -> f64 {
        self.values[0]
    }
    fn trust(&self) -> f64 {
        self.values[1]
    }
}

/// The kind of a bond.
pub trait BondLink {
    fn bond(&self) -> Bond;
}
impl BondLink for Link {
    fn bond(&self) -> Bond {
        [Bond::Romantic, Bond::Sexual, Bond::Dating][self.values[0] as usize]
    }
}

/// What one person is to another. Several can hold at once.
pub const RELATIONS: [&str; 11] = [
    "parent", "child", "sibling", "half_sibling", "grandparent", "grandchild",
    "aunt_or_uncle", "niece_or_nephew", "cousin", "co_parent", "in_law",
];

fn parents(world: &World, p: usize) -> impl Iterator<Item = usize> {
    world.people[p].parents.into_iter().flat_map(|(m, f)| [m, f])
}

/// How closely two are related: 1 parent, child or full sibling; 2 half sibling,
/// grandparent, grandchild, aunt, uncle, niece or nephew; 3 first cousin; 0 otherwise.
pub fn degree(world: &World, a: usize, b: usize) -> usize {
    let parent_of = |p: usize, c: usize| parents(world, c).any(|x| x == p);
    let shares_parent = |x: usize, y: usize| parents(world, x).any(|p| parent_of(p, y));
    let grand = |g: usize, c: usize| parents(world, c).any(|p| parent_of(g, p));
    let avuncular = |u: usize, c: usize| parents(world, c).any(|p| p != u && shares_parent(u, p));
    let full = world.people[a].parents.is_some() && world.people[a].parents == world.people[b].parents;
    if parent_of(a, b) || parent_of(b, a) || full {
        1
    } else if shares_parent(a, b) || grand(a, b) || grand(b, a) || avuncular(a, b) || avuncular(b, a) {
        2
    } else if parents(world, a).any(|x| parents(world, b).any(|y| x != y && shares_parent(x, y))) {
        3
    } else {
        0
    }
}

/// Close family.
pub fn kin(world: &World, a: usize, b: usize) -> bool {
    matches!(degree(world, a, b), 1 | 2)
}

/// Chance that two relatives of each degree could ever be drawn to each other. Incest is
/// strongly disfavoured but happens. These are guesses, not rates from any study.
const DESPITE_KINSHIP: [f64; 3] = [0.002, 0.01, 0.2];
const KINSHIP_STREAM: u64 = 1 << 40;

/// Whether a romantic or sexual bond is possible at all: adults only, and between
/// relatives only rarely. The answer for a pair stays the same all their lives.
pub fn may_attract(world: &World, rng: &Rng, a: usize, b: usize) -> bool {
    let related = degree(world, a, b);
    world.age(a) >= 18.0
        && world.age(b) >= 18.0
        && (related == 0 || rng.draw(KINSHIP_STREAM + a.max(b) as u64, a.min(b), 0) < DESPITE_KINSHIP[related - 1])
}

/// A person's gender: 1 woman, 2 man, 3 neither. Where none is recorded, it follows sex.
pub fn gender(world: &World, gender_value: usize, person: usize) -> u32 {
    match world.of(gender_value, person) as u32 {
        0 if world.people[person].sex == Sex::Female => 1,
        0 => 2,
        recorded => recorded,
    }
}

/// Whether `a` is drawn to people of `b`'s gender. An attraction value is 8 plus one bit
/// per gender (1 women, 2 men, 4 neither); 0 means none is recorded, and then people are
/// taken to be drawn to the other sex.
pub fn drawn_to(world: &World, attraction: usize, gender_value: usize, a: usize, b: usize) -> bool {
    match world.of(attraction, a) as u32 {
        0 => world.people[a].sex != world.people[b].sex,
        mask => mask & (1 << (gender(world, gender_value, b) - 1)) != 0,
    }
}

/// The name of an attraction to the genders in `mask` (bits as above), for someone of
/// `own` gender. To be followed by "sexual" or "romantic".
pub fn orientation(own: u32, mask: u32) -> &'static str {
    match (mask & 7, own) {
        (0, _) => "a",
        (7, _) => "pan",
        (1 | 2 | 4, 3) => match mask & 7 {
            1 => "gyne",
            2 => "andro",
            _ => "homo",
        },
        (1, 1) | (2, 2) => "homo",
        (2, 1) | (1, 2) => "hetero",
        (4, _) => "skolio",
        _ => "bi",
    }
}

/// Each person's children, living or dead.
pub fn children(world: &World) -> Vec<Vec<usize>> {
    let mut of = vec![Vec::new(); world.people.len()];
    for c in 0..world.people.len() {
        for p in parents(world, c) {
            of[p].push(c);
        }
    }
    of
}

/// Everyone related to `me`, living or dead, each with a bit for every relation in
/// RELATIONS that holds. `partner` gives a person's partner, if any.
pub fn relatives(world: &World, children: &[Vec<usize>], me: usize, partner: &dyn Fn(usize) -> Option<usize>) -> Vec<(usize, u16)> {
    let mut found: Vec<(usize, u16)> = Vec::new();
    let mut add = |other: usize, relation: usize| {
        if other == me {
            return;
        }
        match found.iter_mut().find(|f| f.0 == other) {
            Some(f) => f.1 |= 1 << relation,
            None => found.push((other, 1 << relation)),
        }
    };
    // Those sharing at least one parent with `p`.
    let siblings = |p: usize| {
        let mut all: Vec<usize> = parents(world, p).flat_map(|x| children[x].iter().copied()).filter(|&s| s != p).collect();
        all.sort();
        all.dedup();
        all
    };
    for p in parents(world, me) {
        add(p, 0);
        for g in parents(world, p) {
            add(g, 4);
        }
        for u in siblings(p) {
            add(u, 6);
            for &c in &children[u] {
                add(c, 8);
            }
        }
    }
    for &c in &children[me] {
        add(c, 1);
        for &g in &children[c] {
            add(g, 5);
        }
        for p in parents(world, c) {
            add(p, 9);
        }
    }
    for s in siblings(me) {
        let full = world.people[s].parents == world.people[me].parents;
        add(s, if full { 2 } else { 3 });
        for &c in &children[s] {
            add(c, 7);
        }
    }
    // By marriage: the partner's close family, and the partners of one's own.
    let close = |p: usize| parents(world, p).chain(children[p].iter().copied()).chain(siblings(p)).collect::<Vec<_>>();
    if let Some(mate) = partner(me) {
        for other in close(mate) {
            if !children[me].contains(&other) {
                add(other, 10);
            }
        }
    }
    for own in close(me) {
        if let Some(mate) = partner(own) {
            if !parents(world, me).any(|p| p == mate) {
                add(mate, 10);
            }
        }
    }
    found
}

/// How much losing `other` means to `me`, from 0 to 1.
pub fn closeness(world: &World, me: usize, other: usize) -> f64 {
    let parent_of = |child: usize, p: usize| world.people[child].parents.is_some_and(|(m, f)| m == p || f == p);
    let lover = world.links(BONDS, me).iter().find(|l| l.other == other).map(|l| l.bond());
    if lover == Some(Bond::Romantic) || parent_of(other, me) {
        1.0
    } else if parent_of(me, other) {
        0.6
    } else if lover.is_some() || kin(world, me, other) || world.links(TIES, me).iter().any(|t| t.other == other && t.strength() > 0.5) {
        0.5
    } else {
        0.0
    }
}
