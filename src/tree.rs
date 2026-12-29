//! Prints the family tree kept in a run file, following mothers down.

use serde_json::Value;
use std::collections::BTreeMap;

struct Tree<'a> {
    people: &'a [Value],
    born_to: BTreeMap<u64, Vec<usize>>, // by mother
}

impl Tree<'_> {
    fn line(&self, i: usize) -> String {
        let p = &self.people[i];
        let year = |day: i64| format!("{:.1}", day as f64 / 365.0);
        let mut text = format!("#{i} {} born year {}", if p["sex"] == "female" { "F" } else { "M" }, year(p["born"].as_i64().unwrap_or(0)));
        for (key, word) in [("died", "died"), ("left", "left")] {
            if let Some(day) = p[key].as_i64() {
                text += &format!(", {word} year {}", year(day));
            }
        }
        if let Some(father) = p["parents"][1].as_u64() {
            text += &format!(" (father #{father})");
        }
        text
    }

    fn print(&self, i: usize, depth: usize) {
        println!("{}{}", "  ".repeat(depth), self.line(i));
        for &child in self.born_to.get(&(i as u64)).into_iter().flatten() {
            self.print(child, depth + 1);
        }
    }
}

pub fn show(path: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let run: Value = serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
    let people = run["people"].as_array().ok_or_else(|| format!("{path}: no family tree in this file"))?;
    let mut tree = Tree { people, born_to: BTreeMap::new() };
    let mut fathers = Vec::new();
    for (i, p) in people.iter().enumerate() {
        if let Some(mother) = p["parents"][0].as_u64() {
            tree.born_to.entry(mother).or_default().push(i);
            fathers.extend(p["parents"][1].as_u64());
        }
    }
    let mut childless = 0;
    for (i, p) in people.iter().enumerate().filter(|(_, p)| p["parents"].is_null()) {
        if tree.born_to.contains_key(&(i as u64)) {
            tree.print(i, 0);
        } else if p["sex"] == "female" || !fathers.contains(&(i as u64)) {
            childless += 1;
        }
    }
    println!("{childless} other founders and newcomers had no children.");
    Ok(())
}
