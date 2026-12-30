//! The catch limit: who it applies to and who has broken it.

use crate::engine::World;

/// The age from which people fish, and so choose whether to keep to the limit.
pub const WORKING_AGE: f64 = 16.0;

/// Whether someone will be of working age tomorrow, when a choice made today is acted on.
pub fn chooses(world: &World, person: usize) -> bool {
    world.age(person) + 1.0 / 365.0 >= WORKING_AGE - 1e-9
}

/// Whether a catch is more than the share each may take. A share of 0 is no limit.
pub fn over_limit(share: f64, caught: f64) -> bool {
    share > 0.0 && caught > share + 1e-9
}
