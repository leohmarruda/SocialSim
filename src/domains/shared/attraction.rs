//! Gender, and whom a person is drawn to.

use crate::engine::{Sex, World};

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
