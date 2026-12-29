//! The shared space: every value that one module may hand to another. A module keeps
//! everything else to itself. To share something new, add one line here.
//!
//! Each value has exactly one writer in a run. A value nobody has written reads as 0, or
//! `known` returns nothing, so that a reader can state its own default.

use crate::engine::{Relation, Scope, Scope::City, Scope::Group, Scope::Person, Shared};

/// Relations between two people. Their positions are the ids below.
pub const RELATIONS: [Relation; 3] = [
    Relation { name: "ties", meaning: "how close, 0 to 1; trust of this person in the other, 0 to 1" },
    Relation { name: "regard", meaning: "what this person thinks of the other, -1 to 1" },
    Relation { name: "bonds", meaning: "romantic or sexual bond or dating: 0, 1 or 2" },
];
pub const TIES: usize = 0;
pub const REGARD: usize = 1;
pub const BONDS: usize = 2;

const MANY: f64 = f64::INFINITY;

const fn v(name: &'static str, scope: Scope, unit: &'static str, min: f64, max: f64) -> Shared {
    Shared { name, scope, unit, min, max }
}
/// A share or strength of one person.
const fn part(name: &'static str) -> Shared {
    v(name, Person, "0 to 1", 0.0, 1.0)
}
/// A yes or no, or a share, about the whole town.
const fn town(name: &'static str) -> Shared {
    v(name, City, "0 to 1", 0.0, 1.0)
}
const fn amount(name: &'static str, scope: Scope, unit: &'static str) -> Shared {
    v(name, scope, unit, 0.0, MANY)
}
const fn code(name: &'static str, scope: Scope, most: f64) -> Shared {
    v(name, scope, "code", 0.0, most)
}

pub const VALUES: &[Shared] = &[
    // The land and the sky.
    v("temperature", City, "degrees C", -100.0, 70.0),
    v("sunlight_hours", City, "hours", 0.0, 24.0),
    amount("humidity", City, "humidity"),
    amount("wind", City, "speed"),
    amount("sky", City, "code"),
    amount("heat_wave", City, "flag"),
    amount("cold_snap", City, "flag"),
    amount("hurricane", City, "flag"),
    town("fire"), town("flood"), town("earthquake"), town("tornado"), town("tsunami"),
    town("house_damage"),
    amount("fish_availability", City, "share of a full catch"),
    // Work, food and things.
    amount("food_days", City, "days"),
    amount("productivity", City, "times the starting yield"),
    amount("pantry_days", Person, "days"),
    amount("food", Group, "meals"),
    amount("hunger", Person, "days of food missed"),
    part("sheltered"),
    amount("houses", City, "houses"),
    amount("wood_wanted", City, "wood"),
    amount("fish_share", City, "fish per person and day"),
    amount("rule_quota", City, "fish per day"),
    amount("savings", Group, "money"),
    amount("debts", Group, "money"),
    amount("wealth", Person, "money"),
    amount("food_price", City, "money per meal"),
    town("energy_short"),
    town("granary"), town("clinic"), town("hall"), town("school"),
    // Rules and their keeping.
    part("cheats"),
    amount("banned_until", Person, "day"),
    town("sanction_certainty"),
    amount("sanction_severity_days", City, "days"),
    town("detection_now"),
    town("law_violence"), town("law_quarantine"),
    amount("police_officers", City, "people"),
    amount("group", Person, "number"),
    part("office"),
    amount("member_of", Person, "bits"),
    // People and each other.
    amount("household", Person, "number"),
    amount("partner", Person, "1 + id"),
    amount("polycule", Person, "number"),
    part("open_to_many"),
    town("sex_modelled"),
    amount("meeting_from_age", City, "years"),
    v("reputation", Person, "-1 to 1", -1.0, 1.0),
    code("place", Person, 4.0),
    // Days, know-how, tools and the world outside.
    code("activity", Person, 3.0),
    part("skill"),
    amount("tool_yield", City, "times a day's work"),
    amount("food_from_outside", City, "meals"),
    // Body.
    amount("sick", Person, "days of illness left"),
    // Character and mind.
    part("openness"), part("conscientiousness"), part("extraversion"), part("agreeableness"),
    part("neuroticism"), part("narcissism"), part("machiavellianism"), part("psychopathy"),
    part("sadism"), part("greed"), part("resilience"),
    part("stress"), part("trauma"), part("addiction"), part("impairment"),
    code("coping", Person, 4.0),
    part("sex_drive"), part("sociosexuality"),
    code("sex", Person, 2.0),
    code("gender", Person, 3.0),
    code("attraction_romantic", Person, 15.0),
    code("attraction_sexual", Person, 15.0),
    code("religion", Person, MANY),
    part("devotion"),
    v("leaning", Person, "-1 to 1", -1.0, 1.0),
    // Motivation, memory.
    part("need_body"), part("need_safety"), part("need_belonging"), part("need_esteem"), part("need_purpose"),
    part("satisfaction"),
    v("mood", Person, "0 to 100", 0.0, 100.0),
    code("aspiration", Person, 5.0),
    amount("goals_met", Person, "goals"),
    part("feel_joy"), part("feel_anger"), part("feel_fear"), part("feel_frustration"),
    part("feel_revolt"), part("feel_panic"), part("feel_anxiety"), part("feel_sadness"),
    part("feel_crying"), part("feel_grief"), part("feel_jealousy"), part("feel_envy"),
    part("feel_guilt"), part("feel_embarrassment"), part("feel_regret"), part("feel_lust"),
    part("feel_disgust"), part("feel_hopefulness"), part("feel_depression"), part("feel_courage"),
    part("feel_excitement"), part("feel_paranoia"),
    amount("burden", Person, "weight of memories"),
    amount("gladness", Person, "weight of memories"),
    code("thought", Person, 5.0),
];
