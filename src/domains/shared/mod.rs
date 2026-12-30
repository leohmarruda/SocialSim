//! What several domains read from the shared state in the same way. Helpers only:
//! domains still never call each other.
//!
//! Future ideas:
//! - shared notions of household and neighbourhood, so modules agree on who is near whom.

pub mod attraction;
pub mod kinship;
pub mod links;
pub mod pick;
pub mod quota;
