//! Who is related to whom, and how that limits who is drawn to whom.

use crate::engine::{Rng, World};

/// What one person is to another. Several can hold at once.
pub const RELATIONS: [&str; 11] = [
    "parent", "child", "sibling", "half_sibling", "grandparent", "grandchild",
    "aunt_or_uncle", "niece_or_nephew", "cousin", "co_parent", "in_law",
];

/// How closely two are related: 1 parent, child or full sibling; 2 half sibling,
/// grandparent, grandchild, aunt, uncle, niece or nephew; 3 first cousin; 0 otherwise.
pub fn degree(world: &World, a: usize, b: usize) -> usize {
    let parent_of = |p: usize, c: usize| world.people[c].parent_ids().any(|x| x == p);
    let shares_parent = |x: usize, y: usize| world.people[x].parent_ids().any(|p| parent_of(p, y));
    let grand = |g: usize, c: usize| world.people[c].parent_ids().any(|p| parent_of(g, p));
    let avuncular = |u: usize, c: usize| world.people[c].parent_ids().any(|p| p != u && shares_parent(u, p));
    let full = world.people[a].parents.is_some() && world.people[a].parents == world.people[b].parents;
    if parent_of(a, b) || parent_of(b, a) || full {
        1
    } else if shares_parent(a, b) || grand(a, b) || grand(b, a) || avuncular(a, b) || avuncular(b, a) {
        2
    } else if world.people[a].parent_ids().any(|x| world.people[b].parent_ids().any(|y| x != y && shares_parent(x, y))) {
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

/// Each person's children, living or dead.
pub fn children(world: &World) -> Vec<Vec<usize>> {
    let mut of = vec![Vec::new(); world.people.len()];
    for c in 0..world.people.len() {
        for p in world.people[c].parent_ids() {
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
        let mut all: Vec<usize> = world.people[p].parent_ids().flat_map(|x| children[x].iter().copied()).filter(|&s| s != p).collect();
        all.sort();
        all.dedup();
        all
    };
    for p in world.people[me].parent_ids() {
        add(p, 0);
        for g in world.people[p].parent_ids() {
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
        for p in world.people[c].parent_ids() {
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
    let close = |p: usize| world.people[p].parent_ids().chain(children[p].iter().copied()).chain(siblings(p)).collect::<Vec<_>>();
    if let Some(mate) = partner(me) {
        for other in close(mate) {
            if !children[me].contains(&other) {
                add(other, 10);
            }
        }
    }
    for own in close(me) {
        if let Some(mate) = partner(own) {
            if !world.people[me].parent_ids().any(|p| p == mate) {
                add(mate, 10);
            }
        }
    }
    found
}
