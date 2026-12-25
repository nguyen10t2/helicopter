use serde::Serialize;

pub const G: f64 = 9.81;
pub const RHO: f64 = 1.225;
pub const DT: f64 = 0.005;
pub const CD_BASE: f64 = 1.35;
pub const CD_JITTER_MIN: f64 = 0.94;
pub const CD_JITTER_SPAN: f64 = 0.12;
pub const LAG_BASE: f64 = 0.13;
pub const LAG_JITTER_SPAN: f64 = 0.05;
pub const CLIP_MASS_G: f64 = 0.45;
pub const SPIN_DRAG_FLOOR: f64 = 0.35;
const MAX_STEPS: u32 = 1_000_000;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Config {
    pub size: f64,  // inch: width = size*2.54 cm, sheet = width x 2*width (UI dùng 2, 4, 8)
    pub wing: f64,  // phần tám chiều dài làm cánh, (0, 8]
    pub paper: f64, // g/m²
    pub clips: u32,
    pub height: f64, // m
}

#[derive(Debug, Clone, Copy)]
pub struct Noise {
    pub cd: f64,
    pub lag: f64, // s
}

impl Noise {
    /// u_cd, u_lag ∈ [0, 1), cùng công thức với JS.
    pub fn from_unit(u_cd: f64, u_lag: f64) -> Self {
        debug_assert!((0.0..1.0).contains(&u_cd));
        debug_assert!((0.0..1.0).contains(&u_lag));
        Self {
            cd: CD_BASE * (CD_JITTER_MIN + CD_JITTER_SPAN * u_cd),
            lag: LAG_BASE + LAG_JITTER_SPAN * u_lag,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Model {
    height: f64,
    mass: f64,       // kg
    blade_area: f64, // m²
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModelError {
    InvalidConfig(&'static str),
    InvalidNoise(&'static str),
    Diverged,
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelError::InvalidConfig(msg) => write!(f, "Invalid config: {}", msg),
            ModelError::InvalidNoise(msg) => write!(f, "Invalid noise: {}", msg),
            ModelError::Diverged => write!(f, "Diverged"),
        }
    }
}
impl std::error::Error for ModelError {}

impl Model {
    pub fn new(c: &Config) -> Result<Self, ModelError> {
        fn positive(x: f64) -> bool {
            x.is_finite() && x > 0.0
        }
        if !positive(c.size) {
            return Err(ModelError::InvalidConfig("size must be finite and > 0"));
        }
        if !c.wing.is_finite() || c.wing <= 0.0 || c.wing > 8.0 {
            return Err(ModelError::InvalidConfig(
                "wing must be finite and in (0, 8]",
            ));
        }
        if !positive(c.paper) {
            return Err(ModelError::InvalidConfig("paper must be finite and > 0"));
        }
        if !positive(c.height) {
            return Err(ModelError::InvalidConfig("height must be finite and > 0"));
        }

        let width_m = c.size * 0.0254;
        let area = 2.0 * width_m * width_m;
        let mass = (area * c.paper + CLIP_MASS_G * c.clips as f64) / 1000.0;
        let blade_area = area * c.wing / 8.0;
        if !positive(mass) || !positive(blade_area) {
            return Err(ModelError::InvalidConfig(
                "mass and blade area must be finite and > 0",
            ));
        }
        Ok(Self {
            height: c.height,
            mass,
            blade_area,
        })
    }

    pub fn simulate(&self, n: &Noise) -> Result<f64, ModelError> {
        if !n.cd.is_finite() || n.cd < 0.0 {
            return Err(ModelError::InvalidNoise("cd must be finite and >= 0"));
        }
        if !n.lag.is_finite() || n.lag <= 0.0 {
            return Err(ModelError::InvalidNoise("lag must be finite and > 0"));
        }

        let drag_k = 0.5 * RHO * n.cd * self.blade_area / self.mass;
        let decay = (-DT / n.lag).exp();
        // spin_decay = exp(-t / lag); với bước đầy DT thì nhân dồn decay
        let mut spin_decay = 1.0;

        let mut t = 0.0;
        let mut v = 0.0;
        let mut d = 0.0;
        let mut steps = 0u32;

        while d < self.height {
            steps += 1;
            if steps > MAX_STEPS {
                return Err(ModelError::Diverged);
            }

            let spin = 1.0 - spin_decay;
            let drag_over_mass =
                drag_k * v * v * (SPIN_DRAG_FLOOR + (1.0 - SPIN_DRAG_FLOOR) * spin);
            let dv = (G - drag_over_mass) * DT;
            let distance = (v + 0.5 * dv) * DT;
            if distance <= 0.0 {
                return Err(ModelError::Diverged);
            }

            let f = ((self.height - d) / distance).min(1.0);
            t += DT * f;
            v += dv * f;
            if f == 1.0 {
                d += distance;
                spin_decay *= decay;
            } else {
                d = self.height;
            }
        }
        Ok(t)
    }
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
    fn model(c: Config) -> Model {
        Model::new(&c).unwrap()
    }
    fn u(x: f64) -> Noise {
        Noise::from_unit(x, x)
    }

    #[test]
    fn js_golden_parity() {
        let cases = [
            ((4.0, 4.0, 80.0, 1, 3.0), 0.5, 2.0127979787032477),
            ((4.0, 4.0, 80.0, 1, 3.0), 0.0, 1.9647684155558005),
            ((2.0, 3.0, 60.0, 0, 1.0), 0.5, 0.7941312848101012),
            ((8.0, 5.0, 140.0, 3, 6.0), 0.5, 3.5791340343155182),
        ];
        for ((s, w, p, c, h), noise_u, expected) in cases {
            let got = model(cfg(s, w, p, c, h)).simulate(&u(noise_u)).unwrap();
            assert!((got - expected).abs() < 1e-9, "{got} != {expected}");
        }
    }

    #[test]
    fn free_fall_without_drag() {
        let t = model(cfg(4.0, 4.0, 80.0, 1, 1.0))
            .simulate(&Noise { cd: 0.0, lag: 0.13 })
            .unwrap();
        let exact = (2.0 / 9.81f64).sqrt();
        assert!((t - exact).abs() < 1e-3, "{t} vs {exact}");
    }

    #[test]
    fn physical_monotonicity() {
        let t = |c| model(c).simulate(&u(0.5)).unwrap();
        let base = cfg(4.0, 4.0, 80.0, 1, 3.0);
        assert!(t(cfg(4.0, 5.0, 80.0, 1, 3.0)) > t(base)); // cánh dài hơn -> lâu hơn
        assert!(t(cfg(4.0, 4.0, 100.0, 1, 3.0)) < t(base)); // giấy dày hơn -> nhanh hơn
        assert!(t(cfg(4.0, 4.0, 80.0, 2, 3.0)) < t(base)); // thêm kẹp -> nhanh hơn
        assert!(t(cfg(4.0, 4.0, 80.0, 1, 1.0)) < t(base)); // thả thấp hơn -> nhanh hơn
    }

    #[test]
    fn rejects_invalid_config() {
        for c in [
            cfg(0.0, 4.0, 80.0, 1, 3.0),
            cfg(f64::NAN, 4.0, 80.0, 1, 3.0),
            cfg(4.0, 0.0, 80.0, 1, 3.0),
            cfg(4.0, 9.0, 80.0, 1, 3.0),
            cfg(4.0, 4.0, 0.0, 1, 3.0),
            cfg(4.0, 4.0, 80.0, 1, 0.0),
        ] {
            assert!(matches!(Model::new(&c), Err(ModelError::InvalidConfig(_))));
        }
    }

    #[test]
    fn rejects_invalid_noise() {
        let m = model(cfg(4.0, 4.0, 80.0, 1, 3.0));
        for n in [
            Noise {
                cd: -0.1,
                lag: 0.15,
            },
            Noise {
                cd: f64::NAN,
                lag: 0.15,
            },
            Noise { cd: 1.35, lag: 0.0 },
            Noise {
                cd: 1.35,
                lag: -0.1,
            },
            Noise {
                cd: 1.35,
                lag: f64::NAN,
            },
        ] {
            assert!(matches!(m.simulate(&n), Err(ModelError::InvalidNoise(_))));
        }
    }
}
