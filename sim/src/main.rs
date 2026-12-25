use helicopter::export::export_json;
use helicopter::model::Config;
use helicopter::sweep::run;

struct Args {
    trials: u32,
    seed: u64,
    out: String,
    sizes: Vec<f64>,
    wings: Vec<f64>,
    papers: Vec<f64>,
    clips: Vec<u32>,
    heights: Vec<f64>,
    help: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            trials: 1000,
            seed: 0,
            out: "rotorlab.json".into(),
            sizes: vec![2.0, 4.0, 8.0],
            wings: vec![3.0, 4.0, 5.0],
            papers: (60..=140).step_by(10).map(|n| n as f64).collect(),
            clips: vec![0, 1, 2, 3],
            heights: (2..=12).map(|i| i as f64 / 2.0).collect(),
            help: false,
        }
    }
}

impl Args {
    fn configs(&self) -> Vec<Config> {
        let mut out = Vec::new();
        for &size in &self.sizes {
            for &wing in &self.wings {
                for &paper in &self.papers {
                    for &clips in &self.clips {
                        for &height in &self.heights {
                            out.push(Config {
                                size,
                                wing,
                                paper,
                                clips,
                                height,
                            });
                        }
                    }
                }
            }
        }
        out
    }
}

fn next_value<I: Iterator<Item = String>>(it: &mut I, flag: &str) -> Result<String, String> {
    it.next().ok_or_else(|| format!("missing value for {flag}"))
}

fn parse_list<T>(s: &str) -> Result<Vec<T>, String>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    if s.trim().is_empty() {
        return Err("empty list".into());
    }
    s.split(',')
        .map(|p| p.trim().parse::<T>().map_err(|e| e.to_string()))
        .collect()
}

fn parse_args<I: Iterator<Item = String>>(mut it: I) -> Result<Args, String> {
    let mut a = Args::default();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-h" | "--help" => a.help = true,
            "--trials" => {
                let v = next_value(&mut it, &arg)?;
                a.trials = v.parse().map_err(|e| format!("{arg}: {e}"))?;
            }
            "--seed" => {
                let v = next_value(&mut it, &arg)?;
                a.seed = v.parse().map_err(|e| format!("{arg}: {e}"))?;
            }
            "--out" => a.out = next_value(&mut it, &arg)?,
            "--size" => {
                let v = next_value(&mut it, &arg)?;
                a.sizes = parse_list(&v).map_err(|e| format!("{arg}: {e}"))?;
            }
            "--wing" => {
                let v = next_value(&mut it, &arg)?;
                a.wings = parse_list(&v).map_err(|e| format!("{arg}: {e}"))?;
            }
            "--paper" => {
                let v = next_value(&mut it, &arg)?;
                a.papers = parse_list(&v).map_err(|e| format!("{arg}: {e}"))?;
            }
            "--clips" => {
                let v = next_value(&mut it, &arg)?;
                a.clips = parse_list(&v).map_err(|e| format!("{arg}: {e}"))?;
            }
            "--height" => {
                let v = next_value(&mut it, &arg)?;
                a.heights = parse_list(&v).map_err(|e| format!("{arg}: {e}"))?;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(a)
}

fn print_help() {
    println!(
        "\
        Usage: helicopter [OPTIONS]

        Options:
          --trials N        Số lần thử mỗi config (mặc định 1000)
          --seed N          Seed PRNG (mặc định 0)
          --out PATH        File JSON đích, dùng - để in ra stdout (mặc định rotorlab.json)
          --size LIST       Danh sách size, vd 2,4,8
          --wing LIST       Danh sách tỉ lệ cánh /8, vd 3,4,5
          --paper LIST      Danh sách định lượng g/m², vd 60,80,140
          --clips LIST      Danh sách số kẹp, vd 0,1,2,3
          --height LIST     Danh sách độ cao m, vd 1,3,6
          -h, --help        Hiện hướng dẫn"
    );
}

fn real_main() -> Result<(), String> {
    let args = parse_args(std::env::args().skip(1))?;
    if args.help {
        print_help();
        return Ok(());
    }
    let configs = args.configs();
    eprintln!(
        "Running {} configs x {} trials (seed {})...",
        configs.len(),
        args.trials,
        args.seed
    );
    let result = run(args.seed, args.trials, &configs).map_err(|e| e.to_string())?;
    let json = export_json(&result).map_err(|e| e.to_string())?;
    if args.out == "-" {
        println!("{json}");
    } else {
        std::fs::write(&args.out, json).map_err(|e| e.to_string())?;
        eprintln!("Wrote {}", args.out);
    }
    Ok(())
}

fn main() {
    if let Err(e) = real_main() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_overrides() {
        let args = parse_args(
            [
                "--trials", "5", "--seed", "9", "--size", "2,4", "--clips", "0,3",
            ]
            .into_iter()
            .map(String::from),
        )
        .unwrap();
        assert_eq!(args.trials, 5);
        assert_eq!(args.seed, 9);
        assert_eq!(args.sizes, vec![2.0, 4.0]);
        assert_eq!(args.clips, vec![0, 3]);
        assert_eq!(args.configs().len(), 2 * 3 * 9 * 2 * 11);
    }

    #[test]
    fn rejects_unknown_and_missing() {
        assert!(parse_args(["--nope".to_string()].into_iter()).is_err());
        assert!(parse_args(["--seed".to_string()].into_iter()).is_err());
    }
}
