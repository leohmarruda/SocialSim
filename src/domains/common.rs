//! What several domains read from the shared state in the same way. Helpers only:
//! domains still never call each other.

use crate::engine::World;

/// Parent, child, or sharing a parent.
pub fn kin(world: &World, a: usize, b: usize) -> bool {
    let (pa, pb) = (world.people[a].parents, world.people[b].parents);
    let child_of = |p: Option<(usize, usize)>, x: usize| p.is_some_and(|(m, f)| m == x || f == x);
    let siblings = matches!((pa, pb), (Some(x), Some(y)) if x.0 == y.0 || x.1 == y.1);
    child_of(pa, b) || child_of(pb, a) || siblings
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
