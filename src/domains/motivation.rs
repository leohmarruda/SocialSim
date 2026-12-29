//! Motivations and emotions.
//!
//! Needs follow Maslow's order as in LiveTown: body, safety, belonging, esteem, purpose.
//! An unmet lower need dims the higher ones in life satisfaction, never switching them off.
//! At 16 each person takes a life aspiration and works through its goals.
//!
//! Emotions are passing states of one person, each fading at its own pace. Affects are
//! durable and have an object (trust is not among them: relationships holds it): another person, or oneself (pride, shame, disappointment).
//! Kin love each other. Infatuation, desire and lust arise only between adults, a woman and
//! a man as demography forms couples, and only rarely between relatives. Those open to
//! several partners are much less jealous.
//!
//! Every trigger and strength here is a guess; nothing is sourced or calibrated. Traits,
//! if the city has the personality domain, make feelings stronger or weaker.
//!
//! Writes, for each person, "need_<level>", "satisfaction", "aspiration" (1 to 5, 0 none
//! yet), "goals_met", "feel_<emotion>"; and, for the engine, each person's regard for
//! others (-1 to 1).

use crate::domains::common::{closeness, drawn_to, may_attract};
use crate::domains::common::{Bond, BondLink, TieLink};
use crate::domains::vocabulary::{BONDS, REGARD, TIES};
use crate::engine::{Act, Link, Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const ASPIRE: u64 = 90; // plus 100 per aspiration
const CHANCE: u64 = 91; // plus 100 per use and per other person

/// Name and days for the feeling to halve.
const EMOTIONS: [(&str, f32); 22] = [
    ("joy", 2.0), ("anger", 2.0), ("fear", 2.0), ("frustration", 5.0), ("revolt", 10.0),
    ("panic", 0.5), ("anxiety", 7.0), ("sadness", 7.0), ("crying", 0.5), ("grief", 60.0),
    ("jealousy", 5.0), ("envy", 5.0), ("guilt", 14.0), ("embarrassment", 3.0), ("regret", 30.0),
    ("lust", 0.5), ("disgust", 2.0), ("hopefulness", 14.0), ("depression", 90.0), ("courage", 3.0),
    ("excitement", 2.0), ("paranoia", 20.0),
];
const JOY: usize = 0;
const ANGER: usize = 1;
const FEAR: usize = 2;
const FRUSTRATION: usize = 3;
const REVOLT: usize = 4;
const PANIC: usize = 5;
const ANXIETY: usize = 6;
const SADNESS: usize = 7;
const CRYING: usize = 8;
const GRIEF: usize = 9;
const JEALOUSY: usize = 10;
const ENVY: usize = 11;
const GUILT: usize = 12;
const EMBARRASSMENT: usize = 13;
const REGRET: usize = 14;
const LUST: usize = 15;
const DISGUST: usize = 16;
const HOPE: usize = 17;
const DEPRESSION: usize = 18;
const COURAGE: usize = 19;
const EXCITEMENT: usize = 20;
const PARANOIA: usize = 21;
const PLEASANT: [usize; 5] = [JOY, LUST, HOPE, COURAGE, EXCITEMENT];

const AFFECTS: [(&str, f32); 16] = [
    ("love", 720.0), ("liking", 180.0), ("disliking", 180.0),
    ("infatuation", 90.0), ("aversion", 365.0), ("desire", 14.0), ("hate", 720.0), ("interest", 30.0),
    ("worry", 7.0), ("prejudice", 720.0), ("denial", 14.0), ("contempt", 90.0), ("compassion", 30.0),
    ("pride", 180.0), ("shame", 90.0), ("disappointment", 90.0),
];
const LOVE: usize = 0;
const LIKING: usize = 1;
const DISLIKING: usize = 2;
const INFATUATION: usize = 3;
const AVERSION: usize = 4;
const DESIRE: usize = 5;
const HATE: usize = 6;
const INTEREST: usize = 7;
const WORRY: usize = 8;
const PREJUDICE: usize = 9;
const DENIAL: usize = 10;
const CONTEMPT: usize = 11;
const COMPASSION: usize = 12;
const PRIDE: usize = 13;
const SHAME: usize = 14;
const DISAPPOINTMENT: usize = 15;
/// Fainter than this is forgotten.
const FAINT: f32 = 0.02;

const NEEDS: [&str; 5] = ["body", "safety", "belonging", "esteem", "purpose"];
const ASPIRATIONS: [&str; 5] = ["family", "friendship", "standing", "security", "faith"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    intensity: f64, // scales how strongly anything is felt; 1 is as written
}

type Affect = (u32, [f32; 16]);

#[derive(Clone, Default)]
struct Mind {
    emotions: [f32; 22],
    affects: Vec<Affect>,
    aspiration: usize, // 1 + the index, 0 before 16
    step: usize,
    since_step: u32,
    goals_met: u32,
}

impl Mind {
    /// Grows an affect towards 1.
    fn grow(&mut self, other: usize, which: usize, by: f64) {
        let at = match self.affects.iter().position(|a| a.0 == other as u32) {
            Some(at) => at,
            None => {
                self.affects.push((other as u32, [0.0; 16]));
                self.affects.len() - 1
            }
        };
        let v = &mut self.affects[at].1[which];
        *v += (by.clamp(0.0, 1.0) as f32) * (1.0 - *v);
    }
    fn holds(&self, other: usize, which: usize) -> f64 {
        self.affects.iter().find(|a| a.0 == other as u32).map_or(0.0, |a| a.1[which] as f64)
    }
    fn knows(&self, other: usize) -> bool {
        self.affects.iter().any(|a| a.0 == other as u32)
    }
}

pub struct Motivation {
    set: Settings,
    needs: [Id; 5],
    satisfaction: Id,
    mood: Id,
    mood_sum: f64,
    low_mood: u64,
    aspiration: Id,
    goals: Id,
    feel: [Id; 22],
    // Read, from other domains if they are there.
    hunger: Id,
    sheltered: Id,
    open: Id,
    pull: Id,
    gender: Id,
    food_days: Id,
    pantry_days: Id,
    office: Id,
    group: Id,
    religion: Id,
    devotion: Id,
    savings: Id,
    household: Id,
    damage: Id,
    share: Id,
    banned: Id,
    openness: Id,
    conscientiousness: Id,
    extraversion: Id,
    agreeableness: Id,
    neuroticism: Id,
    narcissism: Id,
    greed: Id,
    psychopathy: Id,
    sadism: Id,
    resilience: Id,
    stress: Id,
    fish: Option<Id>,
    minds: Vec<Mind>,
    alive: Vec<bool>,
    emotion_sum: [f64; 22],
    need_sum: [f64; 5],
    satisfaction_sum: f64,
    person_days: u64,
}

impl Motivation {
    pub fn new(set: Settings) -> Self {
        Motivation { set, needs: [0; 5], satisfaction: 0, mood: 0, mood_sum: 0.0, low_mood: 0, aspiration: 0, goals: 0, feel: [0; 22], hunger: 0, sheltered: 0, open: 0, pull: 0, gender: 0, food_days: 0, pantry_days: 0, office: 0, group: 0, religion: 0, devotion: 0, savings: 0, household: 0, damage: 0, share: 0, banned: 0, openness: 0, conscientiousness: 0, extraversion: 0, agreeableness: 0, neuroticism: 0, narcissism: 0, greed: 0, psychopathy: 0, sadism: 0, resilience: 0, stress: 0, fish: None, minds: Vec::new(), alive: Vec::new(), emotion_sum: [0.0; 22], need_sum: [0.0; 5], satisfaction_sum: 0.0, person_days: 0 }
    }
}

impl Domain for Motivation {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.writes_relation(REGARD);
        world.reads_relation(TIES);
        world.reads_relation(BONDS);
        self.needs = NEEDS.map(|n| world.writes(&format!("need_{n}")));
        self.feel = EMOTIONS.map(|e| world.writes(&format!("feel_{}", e.0)));
        self.satisfaction = world.writes("satisfaction");
        self.aspiration = world.writes("aspiration");
        self.mood = world.writes("mood");
        self.goals = world.writes("goals_met");
        let mut person = |name: &str| world.reads(name);
        self.hunger = person("hunger");
        self.sheltered = person("sheltered");
        self.open = person("open_to_many");
        self.pull = person("attraction_sexual");
        self.gender = person("gender");
        self.pantry_days = person("pantry_days");
        self.office = person("office");
        self.group = person("group");
        self.religion = person("religion");
        self.devotion = person("devotion");
        self.household = person("household");
        self.banned = person("banned_until");
        self.openness = person("openness");
        self.conscientiousness = person("conscientiousness");
        self.extraversion = person("extraversion");
        self.agreeableness = person("agreeableness");
        self.neuroticism = person("neuroticism");
        self.narcissism = person("narcissism");
        self.greed = person("greed");
        self.psychopathy = person("psychopathy");
        self.sadism = person("sadism");
        self.resilience = person("resilience");
        self.stress = person("stress");
        self.savings = world.reads("savings");
        self.food_days = world.reads("food_days");
        self.damage = world.reads("house_damage");
        self.share = world.reads("fish_share");
        self.fish = world.id("fish").ok();
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let (n, day) = (world.people.len(), world.day);
        let alive = |i: usize| world.people[i].alive;
        let of = |id: Id, i: usize| world.of(id, i);
        let may_court = |a: usize, b: usize| drawn_to(world, self.pull, self.gender, a, b) && may_attract(world, rng, a, b);
        let romantic = |a: usize, b: usize| world.links(BONDS, a).iter().any(|l| l.other == b && l.bond() == Bond::Romantic);
        let dead: Vec<usize> = (0..self.alive.len()).filter(|&i| self.alive[i] && !alive(i)).collect();
        let first_new = self.minds.len();
        self.minds.resize(n, Mind::default());
        // Kin start out loving each other; children bring joy.
        for i in (first_new..n).filter(|&i| alive(i)) {
            let Some((m, f)) = world.people[i].parents else { continue };
            for p in [m, f] {
                self.minds[p].grow(i, LOVE, 0.8);
                self.minds[i].grow(p, LOVE, 0.7);
                self.minds[p].emotions[JOY] = 1.0;
                self.minds[p].grow(p, PRIDE, 0.4);
            }
        }

        let share = world.city(self.share);
        let broke = |i: usize| share > 0.0 && self.fish.is_some_and(|f| world.quantities[f].received[i] > share + 1e-9);
        let strength = self.set.intensity;
        // Adds to an emotion, stronger in the neurotic (or, if pleasant, the outgoing).
        let temper: Vec<(f64, f64)> = (0..n).map(|i| (0.5 + of(self.neuroticism, i), 0.5 + of(self.extraversion, i))).collect();
        let stir = |minds: &mut [Mind], i: usize, e: usize, by: f64| {
            let t = if PLEASANT.contains(&e) { temper[i].1 } else { temper[i].0 };
            let v = &mut minds[i].emotions[e];
            *v += ((by * t * strength).clamp(0.0, 1.0) as f32) * (1.0 - *v);
        };

        // Yesterday's meetings.
        for (at, c) in world.contacts.iter().enumerate() {
            // Violence is felt by each side in its own way, not as a meeting.
            if matches!(c.act, Act::Assault | Act::SexualViolence) {
                let (by, against) = (c.a, c.b);
                if alive(against) {
                    let heavy = if c.act == Act::SexualViolence { 1.0 } else { 0.6 };
                    stir(&mut self.minds, against, FEAR, heavy);
                    stir(&mut self.minds, against, ANGER, 0.5 * heavy);
                    stir(&mut self.minds, against, SADNESS, 0.6 * heavy);
                    self.minds[against].grow(by, HATE, 0.6 * heavy);
                    self.minds[against].grow(by, AVERSION, 0.8 * heavy);
                }
                if alive(by) {
                    let conscience = of(self.conscientiousness, by) * (1.0 - of(self.psychopathy, by));
                    stir(&mut self.minds, by, GUILT, 0.6 * conscience);
                }
                continue;
            }
            for (me, other) in [(c.a, c.b), (c.b, c.a)] {
                if !alive(me) || !alive(other) {
                    continue;
                }
                let roll = |minds_use: u64| rng.draw(CHANCE + 100 * minds_use + 10_000 * at as u64, me, day);
                let open = of(self.openness, me);
                if !self.minds[me].knows(other) {
                    self.minds[me].grow(other, INTEREST, 0.2 + 0.4 * open);
                    stir(&mut self.minds, me, EXCITEMENT, 0.1 * open);
                    let differs = of(self.group, me) != of(self.group, other) || of(self.religion, me) != of(self.religion, other);
                    if differs {
                        self.minds[me].grow(other, PREJUDICE, 0.3 * (1.0 - open));
                    }
                }
                if c.good {
                    let wary = self.minds[me].holds(other, PREJUDICE);
                    self.minds[me].grow(other, LIKING, 0.08 * (1.0 - 0.5 * wary));
                    if let Some(a) = self.minds[me].affects.iter_mut().find(|a| a.0 == other as u32) {
                        a.1[PREJUDICE] *= 0.9;
                        a.1[DISLIKING] *= 0.9;
                    }
                    let fondness = self.minds[me].holds(other, LIKING);
                    stir(&mut self.minds, me, JOY, 0.1 * fondness);
                } else {
                    let liked = self.minds[me].holds(other, LIKING);
                    self.minds[me].grow(other, DISLIKING, 0.12);
                    self.minds[me].grow(other, DISAPPOINTMENT, 0.3 * liked);
                    stir(&mut self.minds, me, ANGER, 0.15);
                    stir(&mut self.minds, me, EMBARRASSMENT, 0.1 * of(self.agreeableness, me));
                    let sore = self.minds[me].holds(other, DISLIKING);
                    if sore > 0.4 {
                        self.minds[me].grow(other, AVERSION, 0.1);
                        if self.minds[me].emotions[ANGER] > 0.3 {
                            self.minds[me].grow(other, HATE, 0.05 * sore);
                        }
                    }
                }
                // Seeing someone who has just broken the quota.
                if broke(other) && !broke(me) {
                    let strict = of(self.conscientiousness, me);
                    self.minds[me].grow(other, CONTEMPT, 0.1 * strict);
                    stir(&mut self.minds, me, DISGUST, 0.1 * strict);
                    stir(&mut self.minds, me, ANGER, 0.05);
                }
                // Those who are going without.
                if of(self.hunger, other) > 0.0 && of(self.hunger, me) == 0.0 {
                    self.minds[me].grow(other, COMPASSION, 0.2 * of(self.agreeableness, me));
                    stir(&mut self.minds, me, JOY, 0.1 * of(self.sadism, me));
                }
                // Those who have more.
                let has = |i: usize| world.group(self.savings, of(self.household, i) as usize);
                if has(other) > 2.0 * has(me) + 1.0 || of(self.needs[3], other) > of(self.needs[3], me) + 0.3 {
                    stir(&mut self.minds, me, ENVY, 0.05 * (0.5 + of(self.greed, me)));
                }
                if may_court(me, other) && c.good {
                    let partner = romantic(me, other);
                    let smitten = self.minds[me].holds(other, INFATUATION);
                    if smitten == 0.0 && roll(1) < 0.01 {
                        self.minds[me].grow(other, INFATUATION, 0.6);
                    }
                    if partner || smitten > 0.0 {
                        self.minds[me].grow(other, DESIRE, 0.2);
                        stir(&mut self.minds, me, LUST, 0.3);
                    }
                    if partner {
                        self.minds[me].grow(other, LOVE, 0.01);
                    }
                }
                // `other`'s partner may hear of friendly company that could be a rival.
                if c.good {
                    for p in world.links(BONDS, other).iter().map(|l| l.other) {
                        let minds_it = if of(self.open, p) > 0.0 { 0.3 } else { 1.0 };
                        if p != me && alive(p) && may_court(me, other) && !world.links(BONDS, me).iter().any(|l| l.other == p) && roll(2) < 0.05 {
                            stir(&mut self.minds, p, JEALOUSY, 0.3 * minds_it);
                        }
                    }
                }
            }
        }

        // What is left of those who died.
        for &d in &dead {
            for i in (0..n).filter(|&i| alive(i)) {
                let near = closeness(world, i, d).max(self.minds[i].holds(d, LOVE));
                if near <= 0.0 {
                    continue;
                }
                stir(&mut self.minds, i, GRIEF, near);
                stir(&mut self.minds, i, SADNESS, near);
                self.minds[i].grow(d, DENIAL, 0.6 * near);
                let bitterness = self.minds[i].holds(d, DISLIKING);
                stir(&mut self.minds, i, REGRET, 0.5 * bitterness);
            }
        }

        let damage = world.city(self.damage);
        let slow: Vec<f32> = EMOTIONS.iter().map(|e| 0.5f32.powf(1.0 / e.1)).collect();
        let durable: Vec<f32> = AFFECTS.iter().map(|a| 0.5f32.powf(1.0 / a.1)).collect();
        // How many others think well of each person.
        let mut admirers = vec![0u32; n];
        for i in (0..n).filter(|&i| alive(i)) {
            for &Link { other, values: [r, _] } in world.links(REGARD, i) {
                if r > 0.3 {
                    admirers[other] += 1;
                }
            }
        }

        let mut living_children = vec![0u32; n];
        for c in (0..n).filter(|&c| alive(c)) {
            if let Some((m, f)) = world.people[c].parents {
                living_children[m] += 1;
                living_children[f] += 1;
            }
        }

        for i in (0..n).filter(|&i| alive(i)) {
            let hungry = of(self.hunger, i);
            let ties = world.links(TIES, i);
            let tied: f64 = ties.iter().map(|t| t.strength()).sum();
            let close = ties.iter().filter(|t| t.strength() > 0.5).count();
            let partnered = world.links(BONDS, i).iter().any(|l| l.bond() == Bond::Romantic);
            let stored = of(self.pantry_days, i).max(world.city(self.food_days));
            let housed = of(self.sheltered, i) > 0.0;
            let devotion = of(self.devotion, i);
            let caught = of(self.banned, i) > day as f64;

            if hungry > 0.0 {
                stir(&mut self.minds, i, FEAR, 0.05);
                stir(&mut self.minds, i, FRUSTRATION, 0.1);
                if share > 0.0 {
                    stir(&mut self.minds, i, REVOLT, 0.02);
                }
            }
            if damage > 0.0 {
                stir(&mut self.minds, i, FEAR, damage * 3.0);
                stir(&mut self.minds, i, PANIC, damage * 3.0);
            }
            if broke(i) {
                let feels = of(self.conscientiousness, i) * (1.0 - of(self.psychopathy, i));
                stir(&mut self.minds, i, GUILT, 0.2 * feels);
            }
            if caught {
                stir(&mut self.minds, i, EMBARRASSMENT, 0.1);
                self.minds[i].grow(i, SHAME, 0.03);
            }
            // Worry over loved ones who go hungry.
            let loved: Vec<usize> = self.minds[i].affects.iter().filter(|a| a.1[LOVE] > 0.3).map(|a| a.0 as usize).collect();
            for &o in loved.iter().filter(|&&o| alive(o) && of(self.hunger, o) > 0.0) {
                self.minds[i].grow(o, WORRY, 0.2);
                stir(&mut self.minds, i, ANXIETY, 0.03);
            }

            // Needs, lowest first.
            let need = [
                (1.0 - hungry / 10.0).max(0.0),
                (1.0 - if housed { 0.0 } else { 0.4 } - if stored < 3.0 { 0.3 } else { 0.0 } - damage - 0.3 * of(self.stress, i)).clamp(0.0, 1.0),
                0.7 * (tied / 3.0).min(1.0) + if partnered { 0.3 } else { 0.0 },
                0.3 + 0.4 * (admirers[i] as f64 / 5.0).min(1.0) + if of(self.office, i) > 0.0 { 0.3 } else { 0.0 } - if caught { 0.2 } else { 0.0 },
                (0.3 + 0.5 * self.minds[i].step as f64 / 3.0 + 0.2 * devotion).min(1.0),
            ];
            let (mut weighted, mut weights, mut open) = (0.0, 0.0, 1.0);
            for &level in &need {
                weighted += open * level;
                weights += open;
                let t = ((level - 0.2) / 0.4).clamp(0.0, 1.0);
                open *= 0.3 + 0.7 * t * t * (3.0 - 2.0 * t);
            }
            let now = weighted / weights;
            let was = of(self.satisfaction, i);
            let satisfaction = if was == 0.0 { now } else { was + 0.03 * (now - was) };

            if need[1] < 0.5 {
                stir(&mut self.minds, i, ANXIETY, 0.05 * (0.5 - need[1]));
            }
            if need[2] < 0.2 {
                stir(&mut self.minds, i, SADNESS, 0.02);
            }
            if satisfaction < 0.4 && self.minds[i].emotions[SADNESS] > 0.3 {
                stir(&mut self.minds, i, DEPRESSION, 0.01);
            }
            if satisfaction > was && satisfaction > 0.6 {
                stir(&mut self.minds, i, HOPE, 0.02);
            }
            if self.minds[i].emotions[FEAR] > 0.3 {
                let brave = of(self.resilience, i) * (tied / 3.0).min(1.0);
                stir(&mut self.minds, i, COURAGE, 0.1 * brave);
            }
            let wary = ties.iter().filter(|t| t.trust() < 0.3).count() as f64 / ties.len().max(1) as f64;
            if wary > 0.5 {
                stir(&mut self.minds, i, PARANOIA, 0.02 * (0.5 + of(self.psychopathy, i)));
            }
            if self.minds[i].emotions[GRIEF] > 0.5 || self.minds[i].emotions[SADNESS] > 0.7 {
                if rng.draw(CHANCE + 300, i, day) < 0.3 {
                    self.minds[i].emotions[CRYING] = 1.0;
                }
            }

            // Aspiration and goals, looked at once a month.
            if self.minds[i].aspiration == 0 && world.age(i) >= 16.0 {
                let pull = [
                    of(self.agreeableness, i),
                    of(self.extraversion, i),
                    (of(self.narcissism, i) + of(self.greed, i)) / 2.0,
                    (of(self.neuroticism, i) + of(self.conscientiousness, i)) / 2.0,
                    devotion,
                ];
                let score = |k: usize| pull[k] + 0.5 * rng.draw(ASPIRE + 100 * k as u64, i, 0);
                self.minds[i].aspiration = 1 + (0..5).max_by(|&a, &b| score(a).total_cmp(&score(b))).expect("five aspirations");
                self.minds[i].since_step = day;
            }
            if day % 30 == 0 && self.minds[i].aspiration > 0 && self.minds[i].step < 3 {
                let children = living_children[i];
                let step = self.minds[i].step;
                let done = match self.minds[i].aspiration {
                    1 => [partnered, children >= 1, children >= 2][step],
                    2 => close >= [1, 3, 5][step],
                    3 => [admirers[i] >= 3, of(self.office, i) > 0.0, admirers[i] >= 6][step],
                    4 => [housed, stored >= 7.0, stored >= 30.0][step],
                    _ => devotion > [0.25, 0.5, 0.75][step],
                };
                if done {
                    self.minds[i].step += 1;
                    self.minds[i].since_step = day;
                    stir(&mut self.minds, i, JOY, 0.5);
                    stir(&mut self.minds, i, HOPE, 0.3);
                    stir(&mut self.minds, i, EXCITEMENT, 0.3);
                    if self.minds[i].step == 3 {
                        self.minds[i].goals_met += 1;
                        self.minds[i].grow(i, PRIDE, 0.6);
                    }
                } else if day - self.minds[i].since_step > 730 {
                    stir(&mut self.minds, i, FRUSTRATION, 0.3);
                    self.minds[i].grow(i, DISAPPOINTMENT, 0.1);
                }
            }

            // Mood: satisfaction, moved by the strongest feeling of each sign.
            let strongest = |pleasant: bool| {
                let felt = self.minds[i].emotions.iter().enumerate().filter(|(e, _)| PLEASANT.contains(e) == pleasant);
                felt.fold(0.0f32, |most, (_, &v)| most.max(v)) as f64
            };
            let mood = (100.0 * satisfaction + 20.0 * strongest(true) - 30.0 * strongest(false)).clamp(1.0, 100.0);
            out.set_person(self.mood, i, mood);
            self.mood_sum += mood;
            self.low_mood += (mood < 30.0) as u64;

            // Publish, then let it all fade.
            for (e, &id) in self.feel.iter().enumerate() {
                let v = self.minds[i].emotions[e] as f64;
                out.set_person(id, i, v);
                self.emotion_sum[e] += v;
                self.minds[i].emotions[e] *= slow[e];
            }
            for (k, &id) in self.needs.iter().enumerate() {
                out.set_person(id, i, need[k]);
                self.need_sum[k] += need[k];
            }
            out.set_person(self.satisfaction, i, satisfaction);
            out.set_person(self.aspiration, i, self.minds[i].aspiration as f64);
            out.set_person(self.goals, i, self.minds[i].goals_met as f64);
            self.satisfaction_sum += satisfaction;
            self.person_days += 1;

            let mind = &mut self.minds[i];
            for a in &mut mind.affects {
                for (v, f) in a.1.iter_mut().zip(&durable) {
                    *v *= f;
                }
            }
            mind.affects.retain(|a| a.1.iter().any(|&v| v > FAINT));
            let regard = mind
                .affects
                .iter()
                .filter(|a| a.0 as usize != i && alive(a.0 as usize))
                .map(|(o, v)| {
                    let warm = v[LOVE] + v[LIKING] + v[INFATUATION] + 0.3 * v[COMPASSION];
                    let cold = v[DISLIKING] + v[HATE] + v[AVERSION] + v[CONTEMPT] + 0.5 * v[PREJUDICE];
                    Link { other: *o as usize, values: [((warm - cold) as f64).clamp(-1.0, 1.0), 0.0] }
                })
                .collect();
            out.set_links(REGARD, i, regard);
        }
        self.alive = world.people.iter().map(|p| p.alive).collect();
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let living: Vec<usize> = world.living().collect();
        let n = living.len().max(1) as f64;
        let days = self.person_days.max(1) as f64;
        out.push(("life_satisfaction".into(), self.satisfaction_sum / days));
        out.push(("mood".into(), self.mood_sum / days));
        out.push(("low_mood_share".into(), self.low_mood as f64 / days));
        let count = |test: fn(f64) -> bool| living.iter().flat_map(|&i| world.links(REGARD, i)).filter(|r| test(r.values[0])).count() as f64 / n;
        out.push(("likes".into(), count(|r| r > 0.3)));
        out.push(("dislikes".into(), count(|r| r < -0.3)));
        (self.mood_sum, self.low_mood) = (0.0, 0);
        for (name, sum) in NEEDS.iter().zip(self.need_sum) {
            out.push((format!("need_{name}"), sum / days));
        }
        for (e, sum) in EMOTIONS.iter().zip(self.emotion_sum) {
            out.push((format!("emotion_{}", e.0), sum / days));
        }
        // How much of each affect the average person holds, over all its objects.
        for (k, a) in AFFECTS.iter().enumerate() {
            let held: f64 = living.iter().flat_map(|&i| self.minds.get(i).into_iter().flat_map(|m| &m.affects)).map(|a| a.1[k] as f64).sum();
            out.push((format!("affect_{}", a.0), held / n));
        }
        for (k, name) in ASPIRATIONS.iter().enumerate() {
            let held = living.iter().filter(|&&i| self.minds.get(i).is_some_and(|m| m.aspiration == k + 1)).count();
            out.push((format!("aspire_{name}"), held as f64 / n));
        }
        let met: u32 = living.iter().filter_map(|&i| self.minds.get(i)).map(|m| m.goals_met).sum();
        out.push(("goals_met".into(), met as f64 / n));
        (self.emotion_sum, self.need_sum, self.satisfaction_sum, self.person_days) = ([0.0; 22], [0.0; 5], 0.0, 0);
    }
}

/// Level 0: a mood from 0 to 100 that hunger lowers and that returns to 60.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        recovery_per_day: f64,
    }

    pub struct Level0 {
        set: Settings,
        mood: usize,
        satisfaction: usize,
        hunger: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, mood: 0, satisfaction: 0, hunger: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.mood = world.writes("mood");
            self.satisfaction = world.writes("satisfaction");
            self.hunger = world.reads("hunger");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            for i in world.living() {
                let was = world.known(self.mood, i).unwrap_or(60.0);
                let hungry = if world.of(self.hunger, i) > 0.0 { 3.0 } else { 0.0 };
                let mood = (was + self.set.recovery_per_day * (60.0 - was) - hungry).clamp(1.0, 100.0);
                out.set_person(self.mood, i, mood);
                out.set_person(self.satisfaction, i, mood / 100.0);
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            let n = world.living().count().max(1) as f64;
            out.push(("mood".into(), world.living().map(|i| world.of(self.mood, i)).sum::<f64>() / n));
        }
    }
}
