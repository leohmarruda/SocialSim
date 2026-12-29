//! Personality and mental health. Each person has lasting traits (the Big Five, the dark
//! tetrad, greed, resilience), partly taken from their parents, and states that change
//! with what happens to them: stress, trauma, addiction, and a usual way of coping.
//!
//! Stress rises with hunger, quarrels, loss and damaged houses. Loss, long hunger and
//! disasters leave trauma, which fades over years. Stressed adults who cope by avoidance
//! may slide into an addiction. It names no substance and costs no money yet.
//!
//! All strengths are guesses with no source behind them. Not a clinical model.
//!
//! Each adult also has a sex drive (libido). Each person has a gender that usually but not always matches
//! their sex. Whom they are drawn to is a list of genders, held separately for romance and
//! for sex and named by `common::orientation`.
//! Childhood's mark on character belongs here and in memory; it is not modelled yet. Sociosexuality is how willing someone is to
//! have sex without commitment (Penke and Asendorpf's idea, here a single number). Sexual
//! attraction and sociosexuality are recorded only from 18.
//!
//! Sex drive acts on how often couples have sex; the attractions on who bonds with whom;
//! sociosexuality on sexual bonds. The shares of orientations, their agreement and the
//! difference between the sexes are rough figures from memory, not yet checked.
//!
//! Writes, for each person, every trait in TRAITS, "stress", "trauma", "addiction",
//! "coping" (1 problem solving, 2 support, 3 avoidance, 4 faith; 0 not yet) and
//! "impairment" (0 to 1, how much all this gets in the way of work), all from 0 to 1;
//! also "sex_drive" (0 to 1, adults), "sex" (1 female, 2 male) and "gender" (1 woman, 2 man,
//! 3 neither); "attraction_romantic", "attraction_sexual" (8 plus a bit per gender) and
//! "sociosexuality" (0 to 1).
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - traits shaped by childhood and by events;
//! - leaders and followers;
//! - traits that suit a person to a trade or office.
//!
//! Stubs, not implemented:
//! - intelligence: one general ability. It speeds learning, raises the chance that an idea
//!   works and lengthens how far ahead consequences are weighed. It decides neither honesty
//!   nor values, and gives no immunity to biases.
//! - creativity: how readily someone thinks of something new or tries an unusual response.
//!   It raises the chance of having an idea, apart from whether the idea works. It overlaps
//!   openness, so keep it only if it explains something openness does not.
//! Both would be partly inherited and partly shaped by childhood (hunger, teaching), with
//! the same spread for every group and sex. Switch each off on the same seeds.

use crate::domains::common::{closeness, orientation};
use crate::domains::common::TieLink;
use crate::domains::vocabulary::TIES;
use crate::engine::{Act, Domain, Id, Indicators, Intents, Rng, Sex, World};
use serde::Deserialize;

const TRAIT: u64 = 80; // plus 100 per trait
const HABIT: u64 = 81;
const LEAN: u64 = 82; // plus 100 per way of coping
const GENDER: u64 = 83;
const DRIVE: u64 = 84;
const ATTRACTION: u64 = 85;
const AGREE: u64 = 86;
const CASUAL: u64 = 87;

const NAMES: [&str; 8] = ["hetero", "homo", "bi", "pan", "a", "gyne", "andro", "skolio"];

pub const TRAITS: [&str; 11] = [
    "openness", "conscientiousness", "extraversion", "agreeableness", "neuroticism",
    "narcissism", "machiavellianism", "psychopathy", "sadism", "greed", "resilience",
];
const CONSCIENTIOUS: usize = 1;
const EXTRAVERT: usize = 2;
const NEUROTIC: usize = 4;
const RESILIENT: usize = 10;
/// The dark tetrad: low in most people.
const DARK: std::ops::Range<usize> = 5..9;
const COPING: [&str; 4] = ["coping_problem", "coping_support", "coping_avoidance", "coping_faith"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    heritability: f64,           // share of the parents' distance from average passed on
    stress_recovery: f64,        // share of stress shed on a quiet day
    trauma_half_life_days: f64,
    addiction_risk: f64,         // daily chance of a step, for a stressed avoider
    /// Share whose gender does not match their sex. A guess.
    #[serde(default = "diverse")]
    gender_diverse_share: f64,
    /// Share not simply drawn to the other sex. A rough figure.
    #[serde(default = "other_than_hetero")]
    not_heterosexual_share: f64,
}

fn other_than_hetero() -> f64 {
    0.08
}

/// A list of genders drawn to, as 8 plus bits, from two lasting draws: whether it is the
/// usual one, and which other. `own` is the person's gender and `born` their sex.
fn attraction(other_share: f64, own: u32, born: u32, usual: f64, which: f64) -> u32 {
    let others = 3 - born; // the bit of the other sex, as a gender
    let mask = if usual >= other_share {
        1 << (others - 1)
    } else if which < 0.5 {
        3 // women and men
    } else if which < 0.8 {
        1 << (born - 1) // the same sex
    } else if which < 0.87 {
        7 // every gender
    } else {
        0 // none
    };
    // Someone of neither gender who is drawn to the usual is drawn to both.
    8 + if own == 3 && usual >= other_share { 3 } else { mask }
}

fn diverse() -> f64 {
    0.01
}

pub struct Personality {
    set: Settings,
    traits: [Id; 11],
    stress: Id,
    trauma: Id,
    addiction: Id,
    coping: Id,
    impairment: Id,
    sex: Id,
    gender: Id,
    drive: Id,
    romantic: Id,
    sexual: Id,
    casual: Id,
    hunger: Id,
    damage: Id,
    burden: Id, // from memory
    devotion: Id,
    known: usize,
    alive: Vec<bool>,
    hungry_days: Vec<u32>,
    sum: [f64; 3], // stress, trauma, addiction over person-days
    person_days: u64,
}

impl Personality {
    pub fn new(set: Settings) -> Self {
        Personality { set, traits: [0; 11], stress: 0, trauma: 0, addiction: 0, coping: 0, impairment: 0, sex: 0, gender: 0, drive: 0, romantic: 0, sexual: 0, casual: 0, hunger: 0, damage: 0, burden: 0, devotion: 0, known: 0, alive: Vec::new(), hungry_days: Vec::new(), sum: [0.0; 3], person_days: 0 }
    }
}

impl Domain for Personality {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.reads_relation(TIES);
        world.reads_relation(crate::domains::vocabulary::BONDS);
        if !(0.0..=1.0).contains(&self.set.heritability) || self.set.trauma_half_life_days <= 0.0 {
            return Err("personality: heritability is 0 to 1 and the trauma half-life above 0".into());
        }
        self.traits = TRAITS.map(|n| world.writes(n));
        self.stress = world.writes("stress");
        self.trauma = world.writes("trauma");
        self.addiction = world.writes("addiction");
        self.coping = world.writes("coping");
        self.impairment = world.writes("impairment");
        self.sex = world.writes("sex");
        self.gender = world.writes("gender");
        self.drive = world.writes("sex_drive");
        self.romantic = world.writes("attraction_romantic");
        self.sexual = world.writes("attraction_sexual");
        self.casual = world.writes("sociosexuality");
        self.hunger = world.reads("hunger");
        self.damage = world.reads("house_damage");
        self.burden = world.reads("burden");
        self.devotion = world.reads("devotion");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let n = world.people.len();
        self.hungry_days.resize(n, 0);
        // Traits of those who are new.
        for i in self.known..n {
            for (t, &id) in self.traits.iter().enumerate() {
                let stream = TRAIT + 100 * t as u64;
                let (centre, own) = if DARK.contains(&t) {
                    let u = rng.draw(stream, i, 0);
                    (1.0 / 3.0, u * u)
                } else {
                    (0.5, (0..3).map(|k| rng.draw(stream + 10_000 * k, i, 1)).sum::<f64>() / 3.0)
                };
                let h = self.set.heritability;
                let value = match world.people[i].parents {
                    // Keeps the spread of a trait the same from one generation to the next.
                    Some((m, f)) => {
                        let parents = (world.of(id, m) + world.of(id, f)) / 2.0;
                        centre + h * (parents - centre) + (1.0 - h * h / 2.0).sqrt() * (own - centre)
                    }
                    None => own,
                };
                out.set_person(id, i, value.clamp(0.01, 1.0));
            }
        }
        for i in self.known..n {
            let sex = if world.people[i].sex == Sex::Female { 1.0 } else { 2.0 };
            let roll = rng.draw(GENDER, i, 0);
            // Of those who differ, half are the other of woman and man, half neither.
            let gender = if roll >= self.set.gender_diverse_share {
                sex
            } else if roll < self.set.gender_diverse_share / 2.0 {
                3.0 - sex
            } else {
                3.0
            };
            out.set_person(self.sex, i, sex);
            out.set_person(self.gender, i, gender);
            let drive = (0..3).map(|k| rng.draw(DRIVE + 10_000 * k, i, 1)).sum::<f64>() / 3.0;
            if world.age(i) >= 18.0 {
                out.set_person(self.drive, i, drive.clamp(0.01, 1.0));
            }
            let born = sex as u32;
            let pull = attraction(self.set.not_heterosexual_share, gender as u32, born, rng.draw(ATTRACTION, i, 0), rng.draw(ATTRACTION, i, 1));
            out.set_person(self.romantic, i, pull as f64);
        }
        // What is recorded only of adults, once.
        for i in (0..self.known).filter(|&i| world.people[i].alive && world.age(i) >= 18.0 && world.of(self.sexual, i) == 0.0) {
            let romantic = world.of(self.romantic, i) as u32;
            let (own, born) = (world.of(self.gender, i) as u32, world.of(self.sex, i) as u32);
            // Usually the same as the romantic list.
            let pull = if rng.draw(AGREE, i, 0) < 0.95 {
                romantic
            } else {
                attraction(self.set.not_heterosexual_share, own, born, rng.draw(AGREE, i, 1), rng.draw(AGREE, i, 2))
            };
            out.set_person(self.sexual, i, pull as f64);
            let drive = (0..3).map(|k| rng.draw(DRIVE + 10_000 * k, i, 1)).sum::<f64>() / 3.0;
            out.set_person(self.drive, i, drive.clamp(0.01, 1.0));
            // Higher on average in men.
            let lean = if born == 2 { 0.1 } else { -0.05 };
            let casual = (0..3).map(|k| rng.draw(CASUAL + 10_000 * k, i, 1)).sum::<f64>() / 3.0 + lean;
            out.set_person(self.casual, i, casual.clamp(0.01, 1.0));
        }
        // Who has died since yesterday.
        let dead: Vec<usize> = (0..self.alive.len()).filter(|&i| self.alive[i] && !world.people[i].alive).collect();
        let mut upset = vec![0.0f64; n];
        for c in world.contacts.iter().filter(|c| !c.good) {
            upset[c.a] += 0.03;
            upset[c.b] += 0.03;
        }
        // What violence does to the one it is done to.
        let mut harmed = vec![0.0f64; n];
        for c in &world.contacts {
            harmed[c.b] += match c.act {
                Act::Assault => 0.15,
                Act::SexualViolence => 0.45,
                _ => 0.0,
            };
        }
        let damage = world.city(self.damage);
        let fade = 0.5f64.powf(1.0 / self.set.trauma_half_life_days);
        // Traits exist from the day after a person appears.
        for i in world.living().filter(|&i| i < self.known) {
            let of = |id: Id| world.of(id, i);
            let neurotic = of(self.traits[NEUROTIC]);
            let resilient = of(self.traits[RESILIENT]);
            let conscientious = of(self.traits[CONSCIENTIOUS]);
            let (was, trauma, addiction) = (of(self.stress), of(self.trauma), of(self.addiction));
            let hungry = of(self.hunger) > 0.0;
            self.hungry_days[i] = if hungry { self.hungry_days[i] + 1 } else { 0 };
            let loss = dead.iter().map(|&d| closeness(world, i, d)).fold(0.0, f64::max);

            let blow = if hungry { 0.04 } else { 0.0 } + upset[i] + 0.5 * loss + 0.5 * damage + 0.005 * addiction + 0.005 * trauma + 0.002 * of(self.burden) + harmed[i];
            let ties: f64 = world.links(TIES, i).iter().map(|t| t.strength()).sum();
            // How they cope: what comes most naturally, chosen once they are stressed.
            let mut coping = of(self.coping) as usize;
            if coping == 0 && was > 0.3 {
                let pull = [conscientious, if ties > 0.0 { of(self.traits[EXTRAVERT]) } else { 0.0 }, neurotic, of(self.devotion)];
                let score = |k: usize| pull[k] + 0.3 * rng.draw(LEAN + 100 * k as u64, i, 0);
                coping = 1 + (0..4).max_by(|&a, &b| score(a).total_cmp(&score(b))).expect("four ways");
                out.set_person(self.coping, i, coping as f64);
            }
            let help = match coping {
                1 => 1.3,
                2 => 1.0 + 0.6 * (ties / 3.0).min(1.0),
                3 => 1.4,
                4 => 1.0 + 0.5 * of(self.devotion),
                _ => 1.0,
            };
            let recovery = self.set.stress_recovery * help * (0.5 + resilient);
            let stress = (was * (1.0 - recovery) + blow * (0.5 + neurotic) * (1.0 - 0.5 * resilient) * (1.0 - was)).clamp(0.0, 1.0);

            let mut hurt = 0.6 * loss + 0.5 * damage + harmed[i];
            if self.hungry_days[i] > 10 {
                hurt += 0.01;
            }
            let trauma = (trauma * fade + hurt * (1.0 - 0.7 * resilient) * (1.0 - trauma)).clamp(0.0, 1.0);

            // A habit fades over two years, faster among people who care.
            let mut addiction = addiction * (1.0 - (1.0 + (ties / 3.0).min(1.0)) / 730.0);
            let at_risk = stress > 0.5 && world.age(i) >= 16.0;
            let escape = if coping == 3 { 1.0 } else { 0.1 };
            if at_risk && rng.draw(HABIT, i, world.day) < self.set.addiction_risk * escape * (1.5 - conscientious) {
                addiction += 0.1 * (1.0 - addiction);
            }

            out.set_person(self.stress, i, stress);
            out.set_person(self.trauma, i, trauma);
            out.set_person(self.addiction, i, addiction);
            out.set_person(self.impairment, i, (0.3 * stress + 0.3 * trauma + 0.5 * addiction).min(1.0));
            self.sum[0] += stress;
            self.sum[1] += trauma;
            self.sum[2] += addiction;
            self.person_days += 1;
        }
        self.known = n;
        self.alive = world.people.iter().map(|p| p.alive).collect();
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let living: Vec<usize> = world.living().collect();
        let n = living.len().max(1) as f64;
        let share = |test: &dyn Fn(usize) -> bool| living.iter().filter(|&&i| test(i)).count() as f64 / n;
        let days = self.person_days.max(1) as f64;
        out.push(("stress".into(), self.sum[0] / days));
        out.push(("trauma".into(), self.sum[1] / days));
        out.push(("addiction".into(), self.sum[2] / days));
        out.push(("traumatised_share".into(), share(&|i| world.of(self.trauma, i) > 0.3)));
        out.push(("addicted_share".into(), share(&|i| world.of(self.addiction, i) > 0.3)));
        for (t, name) in TRAITS.iter().enumerate() {
            let mean = living.iter().map(|&i| world.of(self.traits[t], i)).sum::<f64>() / n;
            out.push((format!("trait_{name}"), mean));
        }
        out.push(("gender_differs_share".into(), share(&|i| world.of(self.gender, i) != world.of(self.sex, i))));
        let adults: Vec<usize> = living.iter().copied().filter(|&i| world.of(self.sexual, i) > 0.0).collect();
        out.push(("sex_drive".into(), adults.iter().map(|&i| world.of(self.drive, i)).sum::<f64>() / adults.len().max(1) as f64));
        let named = |id: Id, name: &str| {
            let is = adults.iter().filter(|&&i| orientation(world.of(self.gender, i) as u32, world.of(id, i) as u32) == name).count();
            is as f64 / adults.len().max(1) as f64
        };
        for name in NAMES {
            out.push((format!("{name}sexual_share"), named(self.sexual, name)));
            out.push((format!("{name}romantic_share"), named(self.romantic, name)));
        }
        out.push(("sociosexuality".into(), adults.iter().map(|&i| world.of(self.casual, i)).sum::<f64>() / adults.len().max(1) as f64));
        for (k, name) in COPING.iter().enumerate() {
            out.push((name.to_string(), share(&|i| world.of(self.coping, i) as usize == k + 1)));
        }
        (self.sum, self.person_days) = ([0.0; 3], 0);
    }
}
