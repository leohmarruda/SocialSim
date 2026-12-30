//! A larger copy of a town, to measure what the model costs as it grows.

use super::{City, Experiment, Run};

impl Experiment {
    /// One year of the first condition, on a town `k` times the size with as much more
    /// of everything, for timing.
    pub fn measure(&self, city: &City, k: usize) -> Result<Run, String> {
        let mut city = city.clone();
        city.people = city.people.iter().cloned().cycle().take(city.people.len() * k).collect();
        city.quantities.values_mut().for_each(|q| q.initial *= k as f64);
        city.values.iter_mut().filter(|v| v.0 == "houses").for_each(|v| *v.1 *= k as f64);
        let mut ex = self.clone();
        ex.time.years = 1;
        for land in ["/hectares", "/wild/hectares"] {
            if let Some(x) = ex.domains.get_mut("ecology").and_then(|c| c.parameters.pointer_mut(land)) {
                *x = (x.as_f64().unwrap_or(0.0) * k as f64).into();
            }
        }
        // Limits on the whole town's catch grow with it.
        for (domain, name) in [("industry", "daily_quota"), ("politics", "start_quota")] {
            if let Some(limit) = ex.domains.get_mut(domain).and_then(|c| c.parameters.get_mut(name)) {
                if let Some(x) = limit.as_f64() {
                    *limit = (x * k as f64).into();
                }
            }
        }
        let mut condition = self.conditions().swap_remove(0);
        condition.remove("ecology.hectares");
        ex.run(&city, &condition, ex.seed, false)
    }
}
