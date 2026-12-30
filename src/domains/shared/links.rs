//! Reading ties and bonds between people.

use crate::domains::shared::kinship::kin;
use crate::domains::vocabulary::{BONDS, TIES};
use crate::engine::{Link, World};

/// A lasting romantic or sexual bond between adults, or adolescents dating. A person may
/// have several.
#[derive(Clone, Copy, PartialEq)]
pub enum Bond {
    Romantic,
    Sexual,
    /// Adolescents going out. Never sexual.
    Dating,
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

/// The share, weighted by strength, of a person's ties that are with people `did` holds
/// for. 0 with no ties.
pub fn tie_share(ties: &[Link], did: impl Fn(usize) -> bool) -> f64 {
    let known: f64 = ties.iter().map(|t| t.strength()).sum();
    let those: f64 = ties.iter().filter(|t| did(t.other)).map(|t| t.strength()).sum();
    if known > 0.0 { those / known } else { 0.0 }
}

/// How much losing `other` means to `me`, from 0 to 1.
pub fn closeness(world: &World, me: usize, other: usize) -> f64 {
    let parent_of = |child: usize, p: usize| world.people[child].is_child_of(p);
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
