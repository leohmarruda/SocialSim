//! A readable report of one experiment's results: a single HTML page, "report.html", in the
//! results folder, built from results.json alone. It opens in a browser, without a server.

use serde_json::Value;
use std::path::{Path, PathBuf};

const PAGE: &str = include_str!("report.html");

/// Writes the page for these results into their folder.
pub fn write(folder: &Path, results: &Value) -> Result<PathBuf, String> {
    let mut data = results.clone();
    // Keep the page small: the city and the spread are not shown, and four figures are enough.
    if let Some(all) = data.as_object_mut() {
        all.remove("city");
    }
    for condition in data["conditions"].as_array_mut().into_iter().flatten() {
        for series in condition["indicators"].as_object_mut().into_iter().flat_map(|i| i.values_mut()) {
            if let Some(s) = series.as_object_mut() {
                s.remove("sd");
            }
            rounded(series);
        }
    }
    // Nothing in the data may end the script element early.
    let text = data.to_string().replace('<', "\\u003c");
    let path = folder.join("report.html");
    std::fs::write(&path, PAGE.replacen("/*DATA*/", &text, 1)).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// The same for a results folder written earlier.
pub fn rebuild(folder: &str) -> Result<PathBuf, String> {
    let file = Path::new(folder).join("results.json");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let results = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    write(Path::new(folder), &results)
}

fn rounded(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(rounded),
        Value::Object(o) => o.values_mut().for_each(rounded),
        Value::Number(n) => {
            if let Some(x) = n.as_f64().filter(|x| n.is_f64() && *x != 0.0) {
                let unit = 10f64.powi(x.abs().log10().floor() as i32 - 3);
                if let Some(short) = serde_json::Number::from_f64(format!("{:.6e}", (x / unit).round() * unit).parse().unwrap_or(x)) {
                    *n = short;
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_page_holds_the_data_and_cannot_be_broken_by_it() {
        let folder = std::env::temp_dir().join(format!("lss-report-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let results = serde_json::json!({
            "city": {"big": 1}, "experiment": {"name": "x </script> y"},
            "conditions": [{"indicators": {"population": {"mean": [1234567.0, 0.123456789], "sd": [1.0]}}}],
        });
        let page = std::fs::read_to_string(super::write(&folder, &results).unwrap()).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(!page.contains("/*DATA*/") && !page.contains("x </script>"));
        assert!(page.contains("1235000.0") && page.contains("0.1235"), "figures are shortened");
        assert!(!page.contains("\"sd\"") && !page.contains("\"big\""));
    }
}
