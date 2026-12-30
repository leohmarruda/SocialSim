//! The indicators of a run. Each domain keeps its own, next to the state they are computed
//! from, and hands them over in `report`. This module gathers them and adds those that
//! belong to the town as a whole, read from the register of people, so they are there
//! whichever domains are in use.
//!
//! - "under5_deaths": deaths before the fifth birthday since the previous report, among
//!   those born during the run (founders and newcomers have no known birth here).
//! - "under5_mortality": the share of those born so far in the run who die before five,
//!   estimated as a life table does (Kaplan-Meier), so that children not yet five, and
//!   those who moved away, count for the time they were seen. 0 while nothing is known.

use crate::engine::{Domain, Indicators, Member, World};

const FIVE_YEARS: i64 = 5 * 365;

/// What has to be remembered between two reports.
#[derive(Default)]
pub struct Town {
    reported: u32, // the day of the previous report
}

impl Town {
    /// Every indicator there is now.
    pub fn collect(&mut self, world: &World, domains: &mut [Box<dyn Domain>]) -> Indicators {
        let mut now = Indicators::new();
        for d in domains {
            d.report(world, &mut now);
        }
        let people = world.register();
        let recent = people
            .iter()
            .filter(|p| born_here(p) && p.died.is_some_and(|d| d >= self.reported && d as i64 - p.born < FIVE_YEARS))
            .count();
        now.push(("under5_deaths".into(), recent as f64));
        now.push(("under5_mortality".into(), under5_mortality(&people, world.day)));
        self.reported = world.day;
        now
    }
}

fn born_here(p: &Member) -> bool {
    p.parents.is_some() && p.born >= 0
}

fn under5_mortality(people: &[Member], today: u32) -> f64 {
    // How long each child was seen, and whether that ended in death.
    let mut seen: Vec<(i64, bool)> = people
        .iter()
        .filter(|p| born_here(p))
        .map(|p| (p.died.or(p.left).unwrap_or(today) as i64 - p.born, p.died.is_some()))
        .collect();
    // On the same day, deaths come before those who drop out of sight.
    seen.sort_by_key(|&(age, died)| (age, !died));
    let mut surviving = 1.0;
    for (k, &(age, died)) in seen.iter().enumerate() {
        if died && age < FIVE_YEARS {
            surviving *= 1.0 - 1.0 / (seen.len() - k) as f64;
        }
    }
    1.0 - surviving
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Sex;

    #[test]
    fn under5_mortality_allows_for_children_not_followed_to_five() {
        let child = |born: i64, died: Option<u32>, left: Option<u32>| Member { id: 0, sex: Sex::Female, parents: Some((0, 1)), born, died, left, cause: None, ancestor: false };
        let founder = Member { parents: None, born: -100, ..child(0, Some(10), None) };
        // Four born: one dies at 100 days, one moves away at 200, one dies at 300, one lives.
        let people = [founder, child(0, Some(100), None), child(0, None, Some(200)), child(0, Some(300), None), child(0, None, None)];
        let expected = 1.0 - (3.0 / 4.0) * (1.0 / 2.0);
        assert!((under5_mortality(&people, 4000) - expected).abs() < 1e-12);
        // A death after the fifth birthday does not count.
        assert_eq!(under5_mortality(&[child(0, Some(2000), None)], 4000), 0.0);
        assert_eq!(under5_mortality(&[], 4000), 0.0);
    }
}
