use rand_chacha::ChaCha12Rng;
use rand_core::{Rng, SeedableRng};
use rayon::prelude::*;

use crate::{
    model::{Config, Model, ModelError, Noise},
    stats::{Summary, summarize},
};

const UNIT_SCALE: f64 = 1.0 / 9_007_199_254_740_992.0; // 2^-53

struct TrialRng(ChaCha12Rng);

impl TrialRng {
    fn new(seed: u64, config_index: usize) -> Self {
        let s = seed ^ (config_index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Self(ChaCha12Rng::seed_from_u64(s))
    }
    fn next_unit(&mut self) -> f64 {
        (self.0.next_u64() >> 11) as f64 * UNIT_SCALE
    }
}

#[derive(Debug)]
pub struct ConfigResult {
    pub config: Config,
    pub summary: Summary,
    pub samples: Vec<f64>,
}

#[derive(Debug)]
pub struct SweepResult {
    pub seed: u64,
    pub trials: u32,
    pub results: Vec<ConfigResult>,
}

#[derive(Debug)]
pub enum SweepError {
    Model(ModelError),
    ZeroTrials,
    NonFiniteSample,
}

impl From<ModelError> for SweepError {
    fn from(e: ModelError) -> Self {
        Self::Model(e)
    }
}

impl std::fmt::Display for SweepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Model(e) => write!(f, "{e}"),
            Self::ZeroTrials => write!(f, "trials must be > 0"),
            Self::NonFiniteSample => write!(f, "simulation produced non-finite sample"),
        }
    }
}

impl std::error::Error for SweepError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Model(e) => Some(e),
            _ => None,
        }
    }
}

fn run_config(
    seed: u64,
    config_index: usize,
    config: &Config,
    model: &Model,
    trials: u32,
) -> Result<ConfigResult, SweepError> {
    let mut rng = TrialRng::new(seed, config_index);
    let mut samples = Vec::with_capacity(trials as usize);
    for _ in 0..trials {
        let noise = Noise::from_unit(rng.next_unit(), rng.next_unit());
        samples.push(model.simulate(&noise)?);
    }
    let summary = summarize(&samples).ok_or(SweepError::NonFiniteSample)?;
    Ok(ConfigResult {
        config: *config,
        summary,
        samples,
    })
}

pub fn run(seed: u64, trials: u32, configs: &[Config]) -> Result<SweepResult, SweepError> {
    if trials == 0 {
        return Err(SweepError::ZeroTrials);
    }

    // Validate + quy đổi toàn bộ config trước khi mô phỏng.
    let models = configs
        .iter()
        .map(Model::new)
        .collect::<Result<Vec<_>, _>>()?;

    let raw = configs
        .par_iter()
        .zip(models.par_iter())
        .enumerate()
        .map(|(i, (config, model))| run_config(seed, i, config, model, trials))
        .collect::<Vec<_>>();

    let mut results = Vec::with_capacity(raw.len());
    for r in raw {
        results.push(r?);
    }

    Ok(SweepResult {
        seed,
        trials,
        results,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(size: f64, wing: f64, paper: f64, clips: u32, height: f64) -> Config {
        Config {
            size,
            wing,
            paper,
            clips,
            height,
        }
    }

    #[test]
    fn trial_rng_deterministic() {
        let mut a = TrialRng::new(42, 0);
        let mut b = TrialRng::new(42, 0);
        let mut c = TrialRng::new(42, 1);
        for _ in 0..16 {
            let x = a.next_unit();
            assert!((0.0..1.0).contains(&x));
            assert_eq!(x.to_bits(), b.next_unit().to_bits());
        }
        assert_ne!(a.next_unit().to_bits(), c.next_unit().to_bits());
    }

    #[test]
    fn sweep_is_reproducible() {
        let configs = [cfg(4.0, 4.0, 80.0, 1, 3.0), cfg(2.0, 3.0, 60.0, 0, 1.0)];
        let a = run(42, 10, &configs).unwrap();
        let b = run(42, 10, &configs).unwrap();
        for (x, y) in a.results.iter().zip(&b.results) {
            assert_eq!(x.samples, y.samples);
            assert_eq!(x.summary, y.summary);
        }
        let c = run(43, 10, &configs).unwrap();
        assert_ne!(a.results[0].samples, c.results[0].samples);
    }

    #[test]
    fn samples_vary_across_trials() {
        let res = run(7, 100, &[cfg(4.0, 4.0, 80.0, 1, 3.0)]).unwrap();
        let r = &res.results[0];
        assert_eq!(r.summary.n, 100);
        assert!(r.summary.sd.unwrap() > 0.0);
        assert!(r.samples.iter().all(|t| t.is_finite() && *t > 0.0));
    }

    #[test]
    fn fails_fast() {
        let bad = [cfg(4.0, 4.0, 80.0, 1, 3.0), cfg(4.0, 0.0, 80.0, 1, 3.0)];
        assert!(matches!(
            run(1, 3, &bad),
            Err(SweepError::Model(ModelError::InvalidConfig(_)))
        ));
        assert!(matches!(
            run(1, 0, &[cfg(4.0, 4.0, 80.0, 1, 3.0)]),
            Err(SweepError::ZeroTrials)
        ));
    }
    #[test]
    fn preserves_config_order() {
        let configs = [
            cfg(2.0, 3.0, 60.0, 0, 1.0),
            cfg(8.0, 5.0, 140.0, 3, 6.0),
            cfg(4.0, 4.0, 80.0, 1, 3.0),
        ];
        let res = run(9, 4, &configs).unwrap();
        for (r, c) in res.results.iter().zip(&configs) {
            assert_eq!(r.config.size, c.size);
            assert_eq!(r.config.wing, c.wing);
            assert_eq!(r.config.height, c.height);
        }
    }
}
