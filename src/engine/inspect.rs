//! The world as it is written out, for run files and the inspector.

use super::{Act, Person, Scope, Sex, Value, World};
use serde::Serialize;

/// One person in the family tree of a run.
#[derive(Serialize)]
pub struct Member {
    pub id: usize,
    pub sex: Sex,
    /// Mother and father; none for founders and newcomers.
    pub parents: Option<(usize, usize)>,
    /// Negative if born before the run.
    pub born: i64,
    pub died: Option<u32>,
    pub left: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<&'static str>,
    /// Died before the run.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ancestor: bool,
}

/// One day as it stood, for inspecting a run. The engine only names what was declared.
#[derive(Serialize)]
pub struct Snapshot {
    pub stocks: std::collections::BTreeMap<String, f64>,
    pub city: std::collections::BTreeMap<&'static str, f64>,
    pub names: Vec<&'static str>,
    pub got_names: Vec<String>,
    /// Id, the values named in `names`, and what was received of those in `got_names`.
    pub people: Vec<(usize, Vec<Option<f64>>, Vec<f64>)>,
    /// Who met: the two, whether it went well, and what they did.
    pub met: Vec<(usize, usize, bool, &'static str)>,
    /// Person, relation and what they hold about others; only on some days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<(usize, &'static str, Vec<(usize, f64, f64)>)>>,
}

impl World {
    /// Everyone there has been, for the family tree.
    pub fn register(&self) -> Vec<Member> {
        let member = |(id, p): (usize, &Person)| {
            let day = |moved: bool| p.gone.filter(|g| g.1 == moved).map(|g| g.0);
            Member { id, sex: p.sex, parents: p.parents, born: p.born, died: day(false), left: day(true), cause: p.cause, ancestor: p.ancestor }
        };
        self.people.iter().enumerate().map(member).collect()
    }

    /// What can be seen of the living (or of `only` those) today.
    pub fn snapshot(&self, only: &[usize], with_links: bool) -> Snapshot {
        // Three figures are enough to read, and keep the page small.
        let short = |x: f64| if x == 0.0 || !x.is_finite() { 0.0 } else { format!("{x:.3e}").parse().unwrap_or(x) };
        let shown: Vec<usize> = self.living().filter(|&i| only.is_empty() || only.contains(&i)).collect();
        let used = |v: &&Value| v.wired.writer.is_some();
        let person: Vec<&Value> = self.values.iter().filter(used).filter(|v| v.spec.scope == Scope::Person).collect();
        let at = |v: &Value, i: usize| v.data.get(i).copied().filter(|x| !x.is_nan()).map(short);
        let seen = |i: usize| only.is_empty() || only.contains(&i);
        Snapshot {
            stocks: self.quantities.iter().map(|q| (q.name.clone(), short(q.stock))).collect(),
            city: self.values.iter().filter(used).filter(|v| v.spec.scope == Scope::City).filter_map(|v| Some((v.spec.name, at(v, 0)?))).collect(),
            names: person.iter().map(|v| v.spec.name).collect(),
            got_names: self.quantities.iter().map(|q| q.name.clone()).collect(),
            people: shown.iter().map(|&i| (i, person.iter().map(|v| at(v, i)).collect(), self.quantities.iter().map(|q| short(q.received[i])).collect())).collect(),
            met: self
                .contacts
                .iter()
                .filter(|c| seen(c.a) || seen(c.b))
                .map(|c| {
                    let act = match c.act {
                        Act::Meet => "meet",
                        Act::Sex => "sex",
                        Act::Assault => "assault",
                        Act::SexualViolence => "sexual_violence",
                    };
                    (c.a, c.b, c.good, act)
                })
                .collect(),
            links: with_links.then(|| {
                let of = |i: usize| self.relations.iter().filter(move |r| !r.of[i].is_empty()).map(move |r| (i, r.spec.name, r.of[i].iter().map(|l| (l.other, short(l.values[0]), short(l.values[1]))).collect()));
                shown.iter().flat_map(|&i| of(i)).collect()
            }),
        }
    }
}
