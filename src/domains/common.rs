//! What several domains read from the shared state in the same way. Helpers only:
//! domains still never call each other.

use crate::engine::World;

/// What one person is to another. Several can hold at once.
pub const RELATIONS: [&str; 11] = [
    "parent", "child", "sibling", "half_sibling", "grandparent", "grandchild",
    "aunt_or_uncle", "niece_or_nephew", "cousin", "co_parent", "in_law",
];

fn parents(world: &World, p: usize) -> impl Iterator<Item = usize> {
    world.people[p].parents.into_iter().flat_map(|(m, f)| [m, f])
}

/// Too close to pair: parent, child, sibling or half sibling, grandparent, grandchild,
/// aunt, uncle, niece or nephew. Cousins are not.
pub fn kin(world: &World, a: usize, b: usize) -> bool {
    let parent_of = |p: usize, c: usize| parents(world, c).any(|x| x == p);
    let shares_parent = |x: usize, y: usize| parents(world, x).any(|p| parent_of(p, y));
    let grand = |g: usize, c: usize| parents(world, c).any(|p| parent_of(g, p));
    let avuncular = |u: usize, c: usize| parents(world, c).any(|p| p != u && shares_parent(u, p));
    parent_of(a, b) || parent_of(b, a) || shares_parent(a, b) || grand(a, b) || grand(b, a) || avuncular(a, b) || avuncular(b, a)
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

/// How much losing `other` means to `me`, from 0 to 1. `partner` is the published value.
pub fn closeness(world: &World, me: usize, other: usize, partner: f64) -> f64 {
    let parent_of = |child: usize, p: usize| world.people[child].parents.is_some_and(|(m, f)| m == p || f == p);
    if partner == (other + 1) as f64 || parent_of(other, me) {
        1.0
    } else if parent_of(me, other) {
        0.6
    } else if kin(world, me, other) || world.ties[me].iter().any(|t| t.other == other && t.strength > 0.5) {
        0.5
    } else {
        0.0
    }
}
