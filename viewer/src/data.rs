use std::{fs::File, io::BufReader};

use serde::Deserialize;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Config {
    pub size: f64,
    pub wing: f64,
    pub paper: f64,
    pub clips: u32,
    pub height: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Stats {
    pub n: usize,
    pub mean: f64,
    pub sd: Option<f64>,
    pub min: f64,
    pub p05: f64,
    pub p25: f64,
    pub median: f64,
    pub p75: f64,
    pub p95: f64,
    pub max: f64,
}

#[derive(Debug, Deserialize)]
pub struct ConfigResult {
    pub config: Config,
    pub stats: Stats,
    pub samples: Vec<f64>,
}

#[derive(Debug, Deserialize)]
pub struct Dataset {
    pub schema_version: u32,
    pub model_version: u32,
    pub seed: u64,
    pub trials_per_config: u32,
    pub rng: String,
    pub configs: Vec<ConfigResult>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistBin {
    pub lo: f64,
    pub hi: f64,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    pub bins: Vec<HistBin>,
    pub min: f64,
    pub max: f64,
}

/// Histogram chia đều từ min..max; giá trị max rơi vào bin cuối.
pub fn histogram(samples: &[f64], n_bins: usize) -> Histogram {
    if samples.is_empty() || n_bins == 0 {
        return Histogram {
            bins: Vec::new(),
            min: 0.0,
            max: 0.0,
        };
    }
    let min = samples.iter().copied().fold(f64::INFINITY, f64::min);
    let max = samples.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if min == max {
        return Histogram {
            bins: vec![HistBin {
                lo: min,
                hi: max,
                count: samples.len() as u32,
            }],
            min,
            max,
        };
    }
    let width = (max - min) / n_bins as f64;
    let mut counts = vec![0u32; n_bins];
    for &x in samples {
        let i = (((x - min) / width).floor() as usize).min(n_bins - 1);
        counts[i] += 1;
    }
    let bins = counts
        .into_iter()
        .enumerate()
        .map(|(i, count)| {
            let lo = min + i as f64 * width;
            let hi = if i + 1 == n_bins { max } else { lo + width };
            HistBin { lo, hi, count }
        })
        .collect();
    Histogram { bins, min, max }
}

fn check(data: Dataset) -> Result<Dataset, String> {
    if data.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema_version {} (expected {SCHEMA_VERSION})",
            data.schema_version
        ));
    }
    if data.configs.is_empty() {
        return Err("no configs in dataset".into());
    }
    Ok(data)
}

pub fn load(path: &str) -> Result<Dataset, String> {
    let file = File::open(path).map_err(|e| format!("open {path}: {e}"))?;
    let data: Dataset =
        serde_json::from_reader(BufReader::new(file)).map_err(|e| format!("parse {path}: {e}"))?;
    check(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(schema: u32) -> String {
        format!(
            r#"{{
              "schema_version": {schema},
              "model_version": 1,
              "seed": 0,
              "trials_per_config": 4,
              "rng": "chacha12",
              "model": {{"g": 9.81}},
              "configs": [{{
                "config": {{"size": 2.0, "wing": 3.0, "paper": 60.0, "clips": 0, "height": 1.0}},
                "stats": {{"n": 4, "mean": 1.0, "sd": 0.1, "min": 0.9, "p05": 0.94,
                           "p25": 0.95, "median": 1.0, "p75": 1.05, "p95": 1.06, "max": 1.1}},
                "samples": [0.9, 0.95, 1.05, 1.1]
              }}]
            }}"#
        )
    }

    #[test]
    fn parses_fixture_and_rejects_bad_schema() {
        let ok: Dataset = serde_json::from_str(&fixture(1)).unwrap();
        let d = check(ok).unwrap();
        assert_eq!(d.configs.len(), 1);
        assert_eq!(d.configs[0].config.clips, 0);
        assert_eq!(d.configs[0].stats.sd, Some(0.1));
        assert_eq!(d.configs[0].samples.len(), 4);

        let bad: Dataset = serde_json::from_str(&fixture(2)).unwrap();
        assert!(check(bad).is_err());
    }

    #[test]
    fn histogram_counts_all_samples() {
        let xs = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];
        let h = histogram(&xs, 5);
        assert_eq!(h.bins.len(), 5);
        assert_eq!(h.bins.iter().map(|b| b.count).sum::<u32>(), xs.len() as u32);
        assert_eq!(h.bins[4].hi, 1.0);
        assert_eq!(h.bins[4].count, 3); // 0.8, 0.9, 1.0 (max vào bin cuối)
    }

    #[test]
    fn histogram_edge_cases() {
        assert!(histogram(&[], 10).bins.is_empty());
        let h = histogram(&[2.0, 2.0, 2.0], 10);
        assert_eq!(h.bins.len(), 1);
        assert_eq!(h.bins[0].count, 3);
    }
}
