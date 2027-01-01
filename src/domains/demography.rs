//! Couples and other bonds, pregnancy, birth, ageing and death. Levels 1 and 2 (level 0 is
//! at the end of the file).
//!
//! Level 1: couples of two, teenagers dating, pregnancy (by a fixed daily chance with a
//! bonded partner), miscarriage and death in childbirth, founder families and death.
//!
//! Level 2 adds what differs from person to person: being open to several partners, the
//! group relationships that follow, sexual bonds without commitment, and, where the
//! interaction domain models sex, pregnancy from each act. The rest of this note describes
//! level 2.
//!
//! Most people keep to one partner. A share are open to several, and take another only
//! when everyone already bonded to either of the two is open too. Bonds are romantic or
//! sexual, between adults who are both drawn that way (personality says to whom; without it,
//! to the other sex). Pregnancy needs a female and a male. Those with no bond may take a
//! sexual one, the more readily the higher their sociosexuality. Relatives bond only rarely. Romantic bonds end with death; sexual ones may end.
//! Where the interaction domain models sex, a pregnancy needs it.
//!
//! Where three or more are joined by such bonds they also form a group relationship of
//! their own, on top of the pairs: it has a number, a starting day, and meets weekly.
//!
//! From "dating_from_age" (14 unless set; 0 turns it off) adolescents close in age may go
//! out. Dating is never sexual and leads to no pregnancy. A pair still together when both
//! are adults stays together as a couple.
//!
//! Writes "polycule" (the group's number, or 0) for each person, each person's bonds, "partner" (1 + the first romantic partner, or 0) and
//! "open_to_many". Every rate here is a guess, except the early-life risk of death.
//!
//! Young children die more often: an extra risk of "infant_death_rate" a year at birth,
//! falling by a factor of e every 1/"infant_death_decline" years. It is the juvenile term
//! of the Siler curve, with the hunter-gatherer average of Gurven and Kaplan 2007, Table 2
//! (see research/behaviour-sources.md). That figure covers every cause, illness and
//! violence included, so lower it where other modules add those.
//!
//! Optionally a share of pregnancies end early ("miscarriage_share"), a birth may kill the
//! mother ("maternal_death_per_birth"), and first couples keep within an age gap
//! ("max_age_gap"), each taking the closest in age. These are single fixed figures.
//! Risks that depend on age, hunger or health, courtship and separation would belong to a
//! level 2.
//!
//! Future ideas:
//! - death rates from a life table, with other modules removing their own causes;
//! - fertility that responds to food, housing and schooling;
//! - households splitting and young people leaving home.

use crate::domains::shared::pick::other_index;
use crate::domains::shared::attraction::drawn_to;
use crate::domains::shared::kinship::{degree, may_attract};
use crate::domains::shared::links::{Bond, BondLink};
use crate::domains::vocabulary::{BONDS, TIES};
use crate::engine::{Act, Link, Domain, Id, Indicators, Intents, Rng, Sex, World};
use serde::Deserialize;

const DEATH: u64 = 2;
const CONCEIVE: u64 = 3;
const CHILD_SEX: u64 = 4;
const OPEN: u64 = 100;
const SEEK: u64 = 101;
const CHOOSE: u64 = 102;
const KIND_OF_BOND: u64 = 103;
const PART: u64 = 104; // plus 1000 per other person
const FATHER: u64 = 105;
const DATE: u64 = 106;
const DATE_WHOM: u64 = 107;
const PARTING: u64 = 108; // plus 1000 per other person
const GROUP_TALK: u64 = 109;
const FLING: u64 = 120;
const MISCARRY: u64 = 121;
const LOSS_DAY: u64 = 122;
const CHILDBIRTH: u64 = 123;
/// Losses fall within this many days of conception.
const EARLY_DAYS: f64 = 140.0;
/// How long after a loss before another pregnancy can start.
const AFTER_LOSS: u32 = 90;

const DATE_PER_DAY: f64 = 0.003;
const DATING_ENDS_PER_DAY: f64 = 1.0 / 180.0;

const MOST_BONDS: usize = 4;
/// Past this many days of water missed, each further day may kill. Both figures are guesses.
pub const MOST_DRY_DAYS: f64 = 3.0;
pub const THIRST_PER_DAY: f64 = 0.3;
/// Each body left unburied adds this to everyone's risk of dying that day. A guess.
pub const RISK_PER_BODY_DAY: f64 = 0.0005;
const SEEK_PER_DAY: f64 = 0.003;
const SEXUAL_ENDS_PER_DAY: f64 = 1.0 / 365.0;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    adult_age: f64,
    last_fertile_age: f64,
    conceive_per_day: f64,
    pregnancy_days: u32,
    /// Chance of pregnancy from one act, used instead of the daily one where sex is modelled.
    #[serde(default)]
    conceive_per_act: Option<f64>,
    /// Share of people open to several partners.
    #[serde(default)]
    non_monogamous_share: Option<f64>,
    /// Age from which adolescents may date; 0 leaves it out.
    #[serde(default = "teen")]
    dating_from_age: f64,
    /// Risk of death a year at every age, and a part that starts at "old_age_death_rate"
    /// and grows by a factor of e every 1/"old_age_growth" years: the other two terms of
    /// the Siler curve.
    #[serde(default = "background_rate")]
    background_death_rate: f64,
    #[serde(default = "old_age_rate")]
    old_age_death_rate: f64,
    #[serde(default = "old_age_growth")]
    old_age_growth: f64,
    /// Poor food makes illness deadlier: at 20 meals missed the risk above is multiplied
    /// by 1 + this, and less in proportion before. 0 leaves it out.
    #[serde(default)]
    hunger_illness: f64,
    /// With food's "reserves": the share of full a woman's reserves need for her to
    /// conceive. It takes the place of having eaten a full meal since she last went short.
    #[serde(default)]
    conceive_reserve: Option<f64>,
    /// Hunger itself kills once more than this many meals have been missed.
    #[serde(default = "starve_after")]
    starve_after: f64,
    #[serde(default = "starve_rate")]
    starve_per_day: f64,
    /// Early-life risk of death, a year, at birth; 0 leaves it out.
    #[serde(default = "infant_rate")]
    infant_death_rate: f64,
    #[serde(default = "infant_decline")]
    infant_death_decline: f64,
    /// Start the founders as families (see `found_families`) instead of as strangers.
    #[serde(default)]
    #[allow(dead_code)] // read when the town is set up, before this module is
    founder_families: bool,
    /// Widest age difference at which a first couple forms; 0 ignores age.
    #[serde(default)]
    max_age_gap: f64,
    /// Share of pregnancies lost in the first weeks; 0 leaves it out.
    #[serde(default)]
    miscarriage_share: f64,
    /// Chance that the mother dies at a birth; 0 leaves it out.
    #[serde(default)]
    maternal_death_per_birth: f64,
}

fn background_rate() -> f64 {
    0.003
}

fn old_age_rate() -> f64 {
    0.00005
}

fn old_age_growth() -> f64 {
    0.09
}

fn starve_after() -> f64 {
    20.0
}

fn starve_rate() -> f64 {
    0.05
}

fn teen() -> f64 {
    14.0
}

fn infant_rate() -> f64 {
    0.422
}

fn infant_decline() -> f64 {
    1.131
}

fn open_share() -> f64 {
    0.05
}

fn per_act() -> f64 {
    0.019
}

#[derive(Clone, Default)]
struct Life {
    bonds: Vec<(usize, Bond)>,
    due: Option<(u32, usize)>, // day of birth, father
    last_birth: Option<u32>,
    loses_on: Option<u32>, // the day this pregnancy will end early
    lost_on: Option<u32>,  // the day the last one did
}

pub struct Demography {
    set: Settings,
    full: bool, // level 2
    hunger: Id,
    reserve: Id,
    thirst: Id,
    unburied: Id,
    sheltered: Id,
    partner: Id, // published: 1 + the partner's id, or 0
    sex_modelled: Id,
    open: Id,
    polycule: Id,
    gender: Id,
    romantic: Id,
    sexual: Id,
    casual: Id,
    formed: Vec<u32>, // the day each group began
    life: Vec<Life>,
    births: u32,
    deaths: [u32; 5], // by age or illness, lack of shelter, hunger, thirst, the unburied
    childbirth: u32,  // mothers who died giving birth
    miscarriages: u32,
    // For explaining an extinction.
    peak: usize,
    since_peak: [u32; 5],
    couples: usize, // couples in which the woman can still have a child
}

impl Demography {
    /// Level 1: several partners, casual bonds and sex act by act are left out.
    pub fn new(set: Settings) -> Result<Self, String> {
        if set.non_monogamous_share.is_some() || set.conceive_per_act.is_some() {
            return Err("domain 'demography': several partners and conception per act need level 2".into());
        }
        Ok(Self::with(set, false))
    }

    pub fn level2(set: Settings) -> Self {
        Self::with(set, true)
    }

    fn with(set: Settings, full: bool) -> Self {
        Demography { set, full, reserve: 0, hunger: 0, thirst: 0, unburied: 0, sheltered: 0, partner: 0, sex_modelled: 0, open: 0, polycule: 0, gender: 0, romantic: 0, sexual: 0, casual: 0, formed: Vec::new(), life: Vec::new(), births: 0, deaths: [0; 5], childbirth: 0, miscarriages: 0, peak: 0, since_peak: [0; 5], couples: 0 }
    }
}

impl Life {
    fn partnered(&self) -> bool {
        self.bonds.iter().any(|b| b.1 == Bond::Romantic)
    }

    fn dating(&self) -> bool {
        self.bonds.iter().any(|b| b.1 == Bond::Dating)
    }

    /// Bonds between adults.
    fn adult_bonds(&self) -> impl Iterator<Item = &(usize, Bond)> {
        self.bonds.iter().filter(|b| b.1 != Bond::Dating)
    }
}

impl Demography {
    fn open_to_many(&self, rng: &Rng, i: usize) -> bool {
        self.full && rng.draw(OPEN, i, 0) < self.set.non_monogamous_share.unwrap_or_else(open_share)
    }

    /// Each drawn to the other, for that kind of bond.
    fn mutual(&self, world: &World, a: usize, b: usize, kind: Bond) -> bool {
        let pull = if kind == Bond::Sexual { self.sexual } else { self.romantic };
        drawn_to(world, pull, self.gender, a, b) && drawn_to(world, pull, self.gender, b, a)
    }

    fn bond(&mut self, a: usize, b: usize, kind: Bond) {
        self.life[a].bonds.push((b, kind));
        self.life[b].bonds.push((a, kind));
    }

    /// Both open, as is everyone already bonded to either, and room for one more.
    fn may_add(&self, rng: &Rng, a: usize, b: usize) -> bool {
        [a, b].iter().all(|&i| {
            let held = &self.life[i].bonds;
            !self.life[i].dating() && held.len() < MOST_BONDS && self.open_to_many(rng, i) && held.iter().all(|l| self.open_to_many(rng, l.0))
        }) && !self.life[a].bonds.iter().any(|l| l.0 == b)
    }

    /// Adolescents going out. Once both are adults the pair becomes a couple, unless one
    /// of them already has a partner.
    fn date(&mut self, world: &World, rng: &Rng) {
        let day = world.day;
        let from = self.set.dating_from_age;
        for a in world.living() {
            let Some(b) = self.life[a].bonds.iter().find(|l| l.1 == Bond::Dating).map(|l| l.0) else { continue };
            if b < a {
                continue;
            }
            let both_adult = world.age(a) >= 18.0 && world.age(b) >= 18.0;
            if both_adult || rng.draw(PARTING + 1000 * b as u64, a, day) < DATING_ENDS_PER_DAY {
                self.life[a].bonds.retain(|l| l.0 != b);
                self.life[b].bonds.retain(|l| l.0 != a);
                if both_adult && !self.life[a].partnered() && !self.life[b].partnered() {
                    self.bond(a, b, Bond::Romantic);
                }
            }
        }
        if from <= 0.0 {
            return;
        }
        let young = |i: usize| world.age(i) >= from.max(14.0) && world.age(i) < 18.0;
        let teens: Vec<usize> = world.living().filter(|&i| young(i)).collect();
        for &a in &teens {
            if !self.life[a].bonds.is_empty() || rng.draw(DATE, a, day) >= DATE_PER_DAY {
                continue;
            }
            let choice: Vec<usize> = teens
                .iter()
                .copied()
                .filter(|&b| b != a && self.mutual(world, a, b, Bond::Dating) && self.life[b].bonds.is_empty())
                .filter(|&b| (world.age(a) - world.age(b)).abs() <= 2.0 && degree(world, a, b) == 0)
                .collect();
            if let Some(&b) = choice.get((rng.draw(DATE_WHOM, a, day) * choice.len() as f64) as usize) {
                self.bond(a, b, Bond::Dating);
            }
        }
    }

    /// Keeps the group relationships in step with who is bonded to whom. A group keeps
    /// its number while any of its members carries it on.
    fn groups(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let n = world.people.len();
        let mut group = vec![0usize; n];
        let mut taken = Vec::new();
        for start in world.living() {
            if group[start] != 0 || self.life[start].adult_bonds().next().is_none() {
                continue;
            }
            let (mut members, mut next) = (vec![start], vec![start]);
            while let Some(i) = next.pop() {
                for &(j, _) in self.life[i].adult_bonds() {
                    if world.people[j].alive() && !members.contains(&j) {
                        members.push(j);
                        next.push(j);
                    }
                }
            }
            if members.len() < 3 {
                continue;
            }
            members.sort();
            let held = members.iter().map(|&m| world.of(self.polycule, m) as usize).find(|&g| g > 0 && !taken.contains(&g));
            let id = held.unwrap_or_else(|| {
                self.formed.push(world.day);
                self.formed.len()
            });
            taken.push(id);
            for (at, &m) in members.iter().enumerate() {
                group[m] = id;
                // Once a week each member talks with another, whether or not they are a pair.
                if world.day % 7 == 0 {
                    let k = other_index(rng.draw(GROUP_TALK, m, world.day), at, members.len());
                    out.meet(m, members[k], true);
                }
            }
        }
        for i in world.living() {
            out.set_person(self.polycule, i, group[i] as f64);
        }
    }

    fn form_bonds(&mut self, world: &World, rng: &Rng) {
        let day = world.day;
        let grown = self.set.adult_age.max(18.0);
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= grown).collect();
        let sex = |i: usize| world.people[i].sex;
        self.date(world, rng);
        // First couples: someone unrelated if there is anyone, else a relative in the rare
        // case that the two are drawn to each other. Women look first, then men.
        let single: Vec<usize> = adults.iter().copied().filter(|&i| !self.life[i].partnered() && !self.life[i].dating()).collect();
        let seekers = single.iter().filter(|&&i| sex(i) == Sex::Female).chain(single.iter().filter(|&&i| sex(i) == Sex::Male));
        for &w in seekers {
            if self.life[w].partnered() || self.life[w].dating() {
                continue;
            }
            let free = |m: usize| m != w && !self.life[m].partnered() && !self.life[m].dating() && self.mutual(world, w, m, Bond::Romantic);
            // Those open to several partners look first for others who are.
            let alike = |m: usize| self.open_to_many(rng, m) == self.open_to_many(rng, w);
            let stranger = |m: usize| free(m) && degree(world, w, m) == 0;
            // With a widest gap set, the closest in age within it; otherwise the first.
            let gap = self.set.max_age_gap;
            let apart = |m: usize| (world.age(w) - world.age(m)).abs();
            let pick = |fits: &dyn Fn(usize) -> bool| {
                let mut all = single.iter().copied().filter(|&m| fits(m) && (gap <= 0.0 || apart(m) <= gap));
                if gap <= 0.0 { all.next() } else { all.min_by(|&a, &b| apart(a).total_cmp(&apart(b))) }
            };
            let found = pick(&|m| stranger(m) && alike(m))
                .or_else(|| pick(&stranger))
                .or_else(|| pick(&|m| free(m) && may_attract(world, rng, w, m)));
            if let Some(m) = found {
                // Casual bonds end for those who keep to one partner.
                for i in [w, m] {
                    if !self.open_to_many(rng, i) {
                        for (other, _) in std::mem::take(&mut self.life[i].bonds) {
                            self.life[other].bonds.retain(|l| l.0 != i);
                        }
                    }
                }
                if !self.life[w].bonds.iter().any(|l| l.0 == m) {
                    self.bond(w, m, Bond::Romantic);
                }
            }
        }
        // Sex without commitment, between two who have no bond at all.
        let full = self.full;
        for &a in adults.iter().filter(|_| full) {
            let willing = world.of(self.casual, a);
            if !self.life[a].bonds.is_empty() || rng.draw(FLING, a, day) >= SEEK_PER_DAY * willing * willing {
                continue;
            }
            let found = adults.iter().copied().find(|&b| {
                b != a && self.life[b].bonds.is_empty() && world.of(self.casual, b) > 0.3 && self.mutual(world, a, b, Bond::Sexual) && may_attract(world, rng, a, b)
            });
            if let Some(b) = found {
                self.bond(a, b, Bond::Sexual);
            }
        }
        // Sexual bonds may end.
        for &a in &adults {
            let ended: Vec<usize> = self.life[a]
                .bonds
                .iter()
                .filter(|l| l.0 > a && l.1 == Bond::Sexual && rng.draw(PART + 1000 * l.0 as u64, a, day) < SEXUAL_ENDS_PER_DAY)
                .map(|l| l.0)
                .collect();
            for b in ended {
                self.life[a].bonds.retain(|l| l.0 != b);
                self.life[b].bonds.retain(|l| l.0 != a);
            }
        }
        // Further bonds, mostly with someone already known.
        for &a in &adults {
            if !self.open_to_many(rng, a) || rng.draw(SEEK, a, day) >= SEEK_PER_DAY {
                continue;
            }
            // Romantic or sexual; the readier for sex without commitment, the likelier sexual.
            let willing = Some(world.of(self.casual, a)).filter(|&c| c > 0.0).unwrap_or(0.5);
            let kind = if rng.draw(KIND_OF_BOND, a, day) < willing { Bond::Sexual } else { Bond::Romantic };
            let can = |b: usize| {
                b != a && world.age(b) >= grown && world.people[b].alive() && self.mutual(world, a, b, kind) && self.may_add(rng, a, b) && may_attract(world, rng, a, b)
            };
            let mut choice: Vec<usize> = world.links(TIES, a).iter().map(|t| t.other).filter(|&b| can(b)).collect();
            if choice.is_empty() {
                choice = adults.iter().copied().filter(|&b| can(b)).collect();
            }
            if choice.is_empty() {
                continue;
            }
            let b = choice[(rng.draw(CHOOSE, a, day) * choice.len() as f64) as usize];
            self.bond(a, b, kind);
        }
    }
}

impl Domain for Demography {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.writes_relation(BONDS);
        world.reads_relation(TIES);
        self.hunger = world.reads("hunger");
        if self.set.conceive_reserve.is_some() {
            self.reserve = world.reads("reserve");
        }
        self.thirst = world.reads("thirst");
        self.unburied = world.reads("unburied");
        self.sheltered = world.reads("sheltered");
        self.partner = world.writes("partner");
        self.sex_modelled = world.reads("sex_modelled");
        self.open = world.writes("open_to_many");
        self.polycule = world.writes("polycule");
        self.gender = world.reads("gender");
        self.romantic = world.reads("attraction_romantic");
        self.sexual = world.reads("attraction_sexual");
        self.casual = world.reads("sociosexuality");
        self.life = vec![Life::default(); world.people.len()];
        // Couples who were together before the run.
        for i in 0..world.people.len() {
            self.life[i].bonds = world.links(BONDS, i).iter().map(|l| (l.other, l.bond())).collect();
        }
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        let grown = self.set.adult_age.max(18.0);
        let women: Vec<usize> = world.living().filter(|&i| world.people[i].sex == Sex::Female && world.age(i) >= grown).collect();
        self.life.resize(world.people.len(), Life::default());
        self.form_bonds(world, rng);
        for i in world.living() {
            let bonds = &self.life[i].bonds;
            let first = bonds.iter().find(|l| l.1 == Bond::Romantic);
            out.set_person(self.partner, i, first.map_or(0.0, |l| (l.0 + 1) as f64));
            out.set_person(self.open, i, self.open_to_many(rng, i) as u8 as f64);
            out.set_links(BONDS, i, bonds.iter().map(|&(other, kind)| Link { other, values: [kind as usize as f64, 0.0] }).collect());
        }
        self.groups(world, rng, out);
        // The dead hold no bonds. The living still see theirs on the day of a death.
        for i in (0..world.people.len()).filter(|&i| !world.people[i].alive() && !world.links(BONDS, i).is_empty()) {
            out.set_links(BONDS, i, Vec::new());
        }
        // Pregnancy and birth.
        let mut died_giving_birth = vec![false; world.people.len()];
        for &w in &women {
            if self.life[w].loses_on.is_some_and(|d| day >= d) {
                let life = &mut self.life[w];
                (life.due, life.loses_on, life.lost_on) = (None, None, Some(day));
                self.miscarriages += 1;
                continue;
            }
            let life = &self.life[w];
            if let Some((due, father)) = life.due {
                if day >= due {
                    let sex = if rng.draw(CHILD_SEX, w, day) < 0.5 { Sex::Female } else { Sex::Male };
                    out.join(sex, 0.0, Some((w, father)));
                    self.births += 1;
                    self.life[w].due = None;
                    self.life[w].last_birth = Some(day);
                    if rng.draw(CHILDBIRTH, w, day) < self.set.maternal_death_per_birth {
                        out.die(w, "childbirth");
                        died_giving_birth[w] = true;
                        self.childbirth += 1;
                    }
                }
                continue;
            }
            let rested = life.last_birth.is_none_or(|d| day - d >= 365) && life.lost_on.is_none_or(|d| day - d >= AFTER_LOSS);
            // The chance today, and who the father would be: one of the men concerned.
            let modelled = self.full && world.city(self.sex_modelled) > 0.0;
            let man = |m: usize| world.people[m].sex == Sex::Male && world.age(m) >= 18.0;
            let men: Vec<usize> = if modelled {
                world.contacts.iter()
                    .filter_map(|c| match c.act {
                        Act::Sex if c.a == w => Some(c.b),
                        Act::Sex if c.b == w => Some(c.a),
                        // Recorded with the doer first and the victim second.
                        Act::SexualViolence if c.b == w => Some(c.a),
                        _ => None,
                    })
                    .filter(|&m| man(m))
                    .collect()
            } else {
                life.adult_bonds().map(|l| l.0).filter(|&m| man(m)).collect()
            };
            let chance = if modelled { self.set.conceive_per_act.unwrap_or_else(per_act) } else { self.set.conceive_per_day };
            let father = men.get((rng.draw(FATHER, w, day) * men.len() as f64) as usize).copied();
            if let Some(m) = father {
                if rested
                    && world.age(w) <= self.set.last_fertile_age
                    && match self.set.conceive_reserve.and_then(|least| world.known(self.reserve, w).map(|r| r >= least)) {
                        Some(enough) => enough,
                        None => world.of(self.hunger, w) == 0.0,
                    }
                    && world.of(self.thirst, w) == 0.0
                    && world.of(self.sheltered, w) > 0.0
                    && rng.draw(CONCEIVE, w, day) < chance
                {
                    self.life[w].due = Some((day + self.set.pregnancy_days, m));
                    if rng.draw(MISCARRY, w, day) < self.set.miscarriage_share {
                        let early = EARLY_DAYS.min(self.set.pregnancy_days as f64);
                        self.life[w].loses_on = Some(day + 1 + (rng.draw(LOSS_DAY, w, day) * early) as u32);
                    }
                }
            }
        }
        self.couples = women
            .iter()
            .filter(|&&w| self.life[w].adult_bonds().next().is_some() && world.age(w) <= self.set.last_fertile_age)
            .count();
        let alive = world.living().count();
        if alive >= self.peak {
            (self.peak, self.since_peak) = (alive, [0; 5]);
        }
        // Death: high at birth, rising again with age, and with hunger and no shelter.
        for i in world.living().filter(|&i| !died_giving_birth[i]) {
            let age = world.age(i);
            let grown_risk = (self.set.background_death_rate + self.set.old_age_death_rate * (self.set.old_age_growth * age).exp()) / 365.0;
            let early = self.set.infant_death_rate * (-self.set.infant_death_decline * age).exp() / 365.0;
            let poorly_fed = 1.0 + self.set.hunger_illness * (world.of(self.hunger, i) / 20.0).min(1.0);
            let natural = (grown_risk + early) * poorly_fed;
            let housed = if world.of(self.sheltered, i) == 0.0 { natural + 2.0 * grown_risk } else { natural };
            let hunger = if world.of(self.hunger, i) > self.set.starve_after { self.set.starve_per_day } else { 0.0 };
            let thirst = if world.of(self.thirst, i) > MOST_DRY_DAYS { THIRST_PER_DAY } else { 0.0 };
            let roll = rng.draw(DEATH, i, day);
            let bodies = world.city(self.unburied) * RISK_PER_BODY_DAY;
            if roll < housed + hunger + thirst + bodies {
                let cause = if roll < natural { 0 } else if roll < housed { 1 } else if roll < housed + hunger { 2 } else if roll < housed + hunger + thirst { 3 } else { 4 };
                out.die(i, ["age or illness", "no shelter", "hunger", "thirst", "disease from the unburied"][cause]);
                self.deaths[cause] += 1;
                self.since_peak[cause] += 1;
            }
        }
    }

    fn apply(&mut self, world: &World) {
        self.life.resize(world.people.len(), Life::default());
        for i in 0..self.life.len() {
            if !world.people[i].alive() {
                for (other, _) in std::mem::take(&mut self.life[i].bonds) {
                    self.life[other].bonds.retain(|l| l.0 != i);
                }
                (self.life[i].due, self.life[i].loses_on) = (None, None);
            }
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let alive = world.living().count();
        out.push(("population".into(), alive as f64));
        out.push(("extinct".into(), (alive == 0) as u8 as f64));
        out.push(("births".into(), self.births as f64));
        out.push(("deaths".into(), (self.deaths.iter().sum::<u32>() + self.childbirth) as f64));
        out.push(("deaths_childbirth".into(), self.childbirth as f64));
        out.push(("miscarriages".into(), self.miscarriages as f64));
        for (name, n) in ["deaths_age", "deaths_exposure", "deaths_hunger", "deaths_thirst", "deaths_unburied"].iter().zip(self.deaths) {
            out.push((name.to_string(), n as f64));
        }
        out.push(("fertile_couples".into(), self.couples as f64));
        // Bonds as they stand.
        let (mut several, mut related, mut dating) = (0usize, 0usize, 0usize);
        for i in world.living() {
            several += (world.links(BONDS, i).iter().filter(|l| l.bond() != Bond::Dating).count() >= 2) as usize;
            dating += world.links(BONDS, i).iter().any(|l| l.bond() == Bond::Dating) as usize;
            related += world.links(BONDS, i).iter().filter(|l| l.other > i && degree(world, i, l.other) > 0).count();
        }
        let mut sizes = std::collections::BTreeMap::new();
        for i in world.living() {
            let g = world.of(self.polycule, i) as usize;
            if g > 0 {
                *sizes.entry(g).or_insert(0usize) += 1;
            }
        }
        let age = |g: &usize| (world.day - self.formed[g - 1]) as f64 / 365.0;
        out.push(("several_partners_share".into(), several as f64 / alive.max(1) as f64));
        out.push(("dating_share".into(), dating as f64 / alive.max(1) as f64));
        out.push(("polycules".into(), sizes.len() as f64));
        out.push(("largest_polycule".into(), sizes.values().copied().max().unwrap_or(0) as f64));
        out.push(("polycule_years".into(), sizes.keys().map(age).sum::<f64>() / sizes.len().max(1) as f64));
        out.push(("related_couples".into(), related as f64));
        (self.births, self.deaths, self.childbirth, self.miscarriages) = (0, [0; 5], 0, 0);
    }

    fn explain(&self, world: &World) -> Option<&'static str> {
        if world.living().next().is_some() {
            return None;
        }
        let [age, exposure, hunger, thirst, _] = self.since_peak;
        Some(if thirst > age + exposure + hunger {
            "died_of_thirst"
        } else if hunger > age + exposure + thirst {
            "starved"
        } else if !world.people.iter().any(|p| p.parents.is_some() && p.born_in_run()) {
            "founders_had_no_children"
        } else {
            "not_replaced"
        })
    }
}

/// Gives the founders a past, before any module starts. Taken from the oldest: each has as
/// parents a founder couple of the right age, or (every other adult, and anyone for whom
/// there is no such couple) a couple who died before the run. Each such couple has two
/// children, so there are siblings, and they descend from three couples of grandparents, so
/// there are first cousins. Unrelated adults within ten years of each other are paired.
/// The shape is a guess, not a measured kinship structure.
pub fn found_families(world: &mut World, out: &mut Intents) {
    /// Years between a parent and the eldest child of a couple who died before the run.
    const GENERATION: f64 = 27.0;
    let mut order: Vec<usize> = world.living().collect();
    order.sort_by(|&a, &b| world.age(b).total_cmp(&world.age(a)));
    let mut grandparents: Vec<(usize, usize)> = Vec::new();
    let mut parents: Vec<((usize, usize), usize)> = Vec::new(); // and children so far
    let mut couples: Vec<((usize, usize), usize)> = Vec::new(); // woman, man, and children so far
    let mut single: Vec<usize> = Vec::new();
    let mut turn = 0;
    for p in order {
        let age = world.age(p);
        let grown = age >= 18.0;
        turn += grown as usize;
        let fits = |c: &((usize, usize), usize)| {
            let (mother, father) = (world.age(c.0 .0) - age, world.age(c.0 .1) - age);
            c.1 < 4 && (18.0..=42.0).contains(&mother) && father >= 18.0
        };
        let couple = (0..couples.len()).filter(|&k| fits(&couples[k]) && (!grown || turn % 2 == 0)).min_by_key(|&k| couples[k].1);
        let born_to = match couple {
            Some(k) => {
                couples[k].1 += 1;
                couples[k].0
            }
            None => {
                if parents.last().is_none_or(|c| c.1 >= 2) {
                    let line = parents.len() % 3;
                    if line >= grandparents.len() {
                        let mother = world.add_ancestor(Sex::Female, age + 2.0 * GENERATION, None);
                        let father = world.add_ancestor(Sex::Male, age + 2.0 * GENERATION, None);
                        grandparents.push((mother, father));
                    }
                    // One of the two is a child of the grandparents; the other married in.
                    let blood = if parents.len() % 2 == 0 { Sex::Female } else { Sex::Male };
                    let other = if blood == Sex::Female { Sex::Male } else { Sex::Female };
                    let child = world.add_ancestor(blood, age + GENERATION, Some(grandparents[line]));
                    let spouse = world.add_ancestor(other, age + GENERATION, None);
                    let pair = if blood == Sex::Female { (child, spouse) } else { (spouse, child) };
                    parents.push((pair, 0));
                }
                let last = parents.last_mut().expect("just made");
                last.1 += 1;
                last.0
            }
        };
        world.people[p].parents = Some(born_to);
        if !grown {
            continue;
        }
        let sex = world.people[p].sex;
        let partner = single.iter().position(|&q| world.people[q].sex != sex && (world.age(q) - age).abs() <= 10.0 && degree(world, p, q) == 0);
        match partner {
            Some(k) => {
                let q = single.remove(k);
                couples.push((if sex == Sex::Female { (p, q) } else { (q, p) }, 0));
                for (a, b) in [(p, q), (q, p)] {
                    out.set_links(BONDS, a, vec![Link { other: b, values: [Bond::Romantic as usize as f64, 0.0] }]);
                }
            }
            None => single.push(p),
        }
    }
}

/// Level 0: couples form, a couple may have a child, and each person may die. The risk of dying by
/// age is a fixed curve, and hunger raises it. One input.
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};
    use crate::domains::shared::kinship::kin;
    use crate::domains::vocabulary::BONDS;
    use crate::engine::{Link, Sex};
    const DEATH: u64 = 2;
    const CONCEIVE: u64 = 3;
    const SEX_OF_CHILD: u64 = 4;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        conceive_per_day: f64,
    }

    pub struct Level0 {
        set: Settings,
        hunger: usize,
        thirst: usize,
        unburied: usize,
        partner: usize,
        born_last: Vec<u32>,
        births: u32,
        deaths: u32,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, hunger: 0, thirst: 0, unburied: 0, partner: 0, born_last: Vec::new(), births: 0, deaths: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.hunger = world.reads("hunger");
            self.thirst = world.reads("thirst");
            self.unburied = world.reads("unburied");
            self.partner = world.writes("partner");
            world.writes_relation(BONDS);
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let day = world.day;
            self.born_last.resize(world.people.len(), 0);
            let adult = |i: usize| world.age(i) >= 18.0;
            let held = |i: usize| world.links(BONDS, i).first().map(|l| l.other).filter(|&o| world.people[o].alive());
            let mut pair: Vec<Option<usize>> = (0..world.people.len()).map(held).collect();
            let free: Vec<usize> = world.living().filter(|&i| adult(i) && pair[i].is_none()).collect();
            for &w in free.iter().filter(|&&i| world.people[i].sex == Sex::Female) {
                let found = free.iter().copied().find(|&m| world.people[m].sex == Sex::Male && pair[m].is_none() && !kin(world, w, m));
                if let Some(m) = found {
                    (pair[w], pair[m]) = (Some(m), Some(w));
                }
            }
            for i in world.living() {
                out.set_person(self.partner, i, pair[i].map_or(0.0, |p| (p + 1) as f64));
                out.set_links(BONDS, i, pair[i].map(|other| Link { other, values: [0.0, 0.0] }).into_iter().collect());
            }
            for w in world.living().filter(|&i| world.people[i].sex == Sex::Female) {
                let Some(m) = pair[w] else { continue };
                let rested = self.born_last[w] == 0 || day - self.born_last[w] >= 365;
                if rested && world.age(w) <= 45.0 && world.of(self.hunger, w) == 0.0 && world.of(self.thirst, w) == 0.0 && rng.draw(CONCEIVE, w, day) < self.set.conceive_per_day {
                    let sex = if rng.draw(SEX_OF_CHILD, w, day) < 0.5 { Sex::Female } else { Sex::Male };
                    out.join(sex, 0.0, Some((w, m)));
                    self.born_last[w] = day.max(1);
                    self.births += 1;
                }
            }
            for i in world.living() {
                let natural = (0.003 + 0.00005 * (0.09 * world.age(i)).exp()) / 365.0;
                let starving = if world.of(self.hunger, i) > 20.0 { 0.05 } else { 0.0 };
                let roll = rng.draw(DEATH, i, day);
                let dry = if world.of(self.thirst, i) > super::MOST_DRY_DAYS { super::THIRST_PER_DAY } else { 0.0 };
                let bodies = world.city(self.unburied) * super::RISK_PER_BODY_DAY;
                if roll < natural + starving + dry + bodies {
                    out.die(i, if roll < natural { "age or illness" } else if roll < natural + starving { "hunger" } else if roll < natural + starving + dry { "thirst" } else { "disease from the unburied" });
                    self.deaths += 1;
                }
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            let alive = world.living().count();
            out.push(("population".into(), alive as f64));
            out.push(("extinct".into(), (alive == 0) as u8 as f64));
            out.push(("births".into(), self.births as f64));
            out.push(("deaths".into(), self.deaths as f64));
            (self.births, self.deaths) = (0, 0);
        }
    }
}
