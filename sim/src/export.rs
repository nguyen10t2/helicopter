use crate::{
    model::{
        CD_BASE, CD_JITTER_MIN, CD_JITTER_SPAN, CLIP_MASS_G, Config, DT, G, LAG_BASE,
        LAG_JITTER_SPAN, RHO, SPIN_DRAG_FLOOR,
    },
    stats::Summary,
    sweep::SweepResult,
};

use serde::Serialize;

pub const SCHEMA_VERSION: u32 = 1;
pub const MODEL_VERSION: u32 = 1;

#[derive(Serialize)]
pub struct ModelMeta {
    pub g: f64,
    pub rho: f64,
    pub dt: f64,
    pub cd_base: f64,
    pub cd_jitter_min: f64,
    pub cd_jitter_span: f64,
    pub lag_base: f64,
    pub lag_jitter_span: f64,
    pub clip_mass_g: f64,
    pub spin_drag_floor: f64,
}

impl ModelMeta {
    fn current() -> Self {
        Self {
            g: G,
            rho: RHO,
            dt: DT,
            cd_base: CD_BASE,
            cd_jitter_min: CD_JITTER_MIN,
            cd_jitter_span: CD_JITTER_SPAN,
            lag_base: LAG_BASE,
            lag_jitter_span: LAG_JITTER_SPAN,
            clip_mass_g: CLIP_MASS_G,
            spin_drag_floor: SPIN_DRAG_FLOOR,
        }
    }
}

#[derive(Serialize)]
struct ConfigOut<'a> {
    config: &'a Config,
    stats: &'a Summary,
    samples: &'a [f64],
}

#[derive(Serialize)]
struct Export<'a> {
    schema_version: u32,
    model_version: u32,
    seed: u64,
    trials_per_config: u32,
    rng: &'static str,
    model: ModelMeta,
    configs: Vec<ConfigOut<'a>>,
}

pub fn export_json(result: &SweepResult) -> Result<String, serde_json::Error> {
    let export = Export {
        schema_version: SCHEMA_VERSION,
        model_version: MODEL_VERSION,
        seed: result.seed,
        trials_per_config: result.trials,
        rng: "chacha12",
        model: ModelMeta::current(),
        configs: result
            .results
            .iter()
            .map(|r| ConfigOut {
                config: &r.config,
                stats: &r.summary,
                samples: &r.samples,
            })
            .collect(),
    };
    serde_json::to_string_pretty(&export)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sweep::run;

    fn cfg() -> Config {
        Config {
            size: 4.0,
            wing: 4.0,
            paper: 80.0,
            clips: 1,
            height: 3.0,
        }
    }

    #[test]
    fn export_has_expected_shape() {
        let res = run(42, 5, &[cfg()]).unwrap();
        let text = export_json(&res).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["schema_version"].as_u64(), Some(1));
        assert_eq!(v["model_version"].as_u64(), Some(1));
        assert_eq!(v["seed"].as_u64(), Some(42));
        assert_eq!(v["trials_per_config"].as_u64(), Some(5));
        assert_eq!(v["rng"], "chacha12");
        assert_eq!(v["configs"][0]["stats"]["n"].as_u64(), Some(5));
        assert_eq!(v["configs"][0]["samples"].as_array().unwrap().len(), 5);
        assert_eq!(v["configs"][0]["config"]["size"].as_f64(), Some(4.0));
        assert!(v["configs"][0]["stats"]["sd"].is_number());
        assert!(v["model"]["g"].is_number());
    }

    #[test]
    fn export_is_deterministic() {
        let a = export_json(&run(42, 5, &[cfg()]).unwrap()).unwrap();
        let b = export_json(&run(42, 5, &[cfg()]).unwrap()).unwrap();
        assert_eq!(a, b);
    }
}
