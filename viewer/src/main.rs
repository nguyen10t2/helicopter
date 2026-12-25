mod data;
mod export;

use std::process::exit;

use data::{ConfigResult, Dataset, histogram};
use eframe::egui;
use egui_plot::{
    Bar, BarChart, BoxElem, BoxPlot, BoxSpread, Corner, Legend, Line, Plot, VLine,
};

fn main() {
    let cli = match parse_args() {
        Ok(cli) => cli,
        Err(e) => {
            eprintln!("error: {e}");
            exit(2);
        }
    };
    let dataset = match data::load(&cli.input) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {e}");
            exit(1);
        }
    };
    if let Some(path) = cli.export_xlsx {
        let selected = cli.config.unwrap_or(0).min(dataset.configs.len() - 1);
        match export::write_xlsx(&dataset, selected, &path) {
            Ok(()) => {
                println!("Wrote {path}");
                return;
            }
            Err(e) => {
                eprintln!("error: {e}");
                exit(1);
            }
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 900.0]),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "Helicopter Viewer",
        options,
        Box::new(move |_cc| Ok(Box::new(App::new(dataset)))),
    ) {
        eprintln!("error: {e}");
        exit(1);
    }
}

struct Cli {
    input: String,
    export_xlsx: Option<String>,
    config: Option<usize>, // 0-based
}

fn parse_args() -> Result<Cli, String> {
    let mut input = None;
    let mut export_xlsx = None;
    let mut config = None;
    let mut help = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => help = true,
            "--export-xlsx" => {
                export_xlsx = Some(
                    args.next()
                        .ok_or("--export-xlsx requires a path".to_string())?,
                );
            }
            "--config" => {
                let v = args
                    .next()
                    .ok_or("--config requires a 1-based config number".to_string())?;
                let n: usize = v
                    .parse()
                    .map_err(|_| format!("invalid config number: {v}"))?;
                config = Some(n.checked_sub(1).ok_or("--config is 1-based")?);
            }
            _ if input.is_none() => input = Some(a),
            _ => return Err(format!("unexpected argument: {a}")),
        }
    }
    if help {
        println!(
            "Usage: helicopter-viewer [input.json] [--export-xlsx out.xlsx] [--config N]\n\
             \n\
             input.json defaults to output/fullall.json.\n\
             --export-xlsx writes the workbook without opening the UI.\n\
             --config selects the 1-based config number for the Selected/Compare sheets (default 1)."
        );
        exit(0);
    }
    Ok(Cli {
        input: input.unwrap_or_else(|| "output/fullall.json".into()),
        export_xlsx,
        config,
    })
}

fn unique_f64(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(|a, b| a.total_cmp(b));
    v.dedup();
    v
}

fn find_config(
    configs: &[ConfigResult],
    size: f64,
    wing: f64,
    paper: f64,
    clips: u32,
    height: f64,
) -> Option<usize> {
    configs.iter().position(|cr| {
        let c = cr.config;
        c.size == size
            && c.wing == wing
            && c.paper == paper
            && c.clips == clips
            && c.height == height
    })
}

fn combo_f64(ui: &mut egui::Ui, id: &str, current: &mut f64, values: &[f64]) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(current.to_string())
        .show_ui(ui, |ui| {
            for &v in values {
                changed |= ui.selectable_value(current, v, v.to_string()).changed();
            }
        });
    changed
}

fn combo_u32(ui: &mut egui::Ui, id: &str, current: &mut u32, values: &[u32]) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(current.to_string())
        .show_ui(ui, |ui| {
            for &v in values {
                changed |= ui.selectable_value(current, v, v.to_string()).changed();
            }
        });
    changed
}

struct App {
    data: Dataset,
    sizes: Vec<f64>,
    wings: Vec<f64>,
    papers: Vec<f64>,
    clips: Vec<u32>,
    heights: Vec<f64>,
    selected: usize,
    bins: usize,
    xlsx_path: String,
    status: String,
}

impl App {
    fn new(data: Dataset) -> Self {
        let sizes = unique_f64(data.configs.iter().map(|c| c.config.size).collect());
        let wings = unique_f64(data.configs.iter().map(|c| c.config.wing).collect());
        let papers = unique_f64(data.configs.iter().map(|c| c.config.paper).collect());
        let heights = unique_f64(data.configs.iter().map(|c| c.config.height).collect());
        let mut clips: Vec<u32> = data.configs.iter().map(|c| c.config.clips).collect();
        clips.sort_unstable();
        clips.dedup();
        Self {
            data,
            sizes,
            wings,
            papers,
            clips,
            heights,
            selected: 0,
            bins: 30,
            xlsx_path: "output/report.xlsx".into(),
            status: String::new(),
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Helicopter sweep");
        ui.label(format!(
            "{} configs · {} trials/config",
            self.data.configs.len(),
            self.data.trials_per_config
        ));
        ui.label(format!(
            "seed {} · rng {} · schema v{}",
            self.data.seed, self.data.rng, self.data.schema_version
        ));
        ui.separator();

        let mut cur = self.data.configs[self.selected].config;
        let mut changed = false;
        egui::Grid::new("selectors")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label("size");
                changed |= combo_f64(ui, "size", &mut cur.size, &self.sizes);
                ui.end_row();
                ui.label("wing");
                changed |= combo_f64(ui, "wing", &mut cur.wing, &self.wings);
                ui.end_row();
                ui.label("paper");
                changed |= combo_f64(ui, "paper", &mut cur.paper, &self.papers);
                ui.end_row();
                ui.label("clips");
                changed |= combo_u32(ui, "clips", &mut cur.clips, &self.clips);
                ui.end_row();
                ui.label("height");
                changed |= combo_f64(ui, "height", &mut cur.height, &self.heights);
                ui.end_row();
            });
        if changed {
            if let Some(i) = find_config(
                &self.data.configs,
                cur.size,
                cur.wing,
                cur.paper,
                cur.clips,
                cur.height,
            ) {
                self.selected = i;
            }
        }

        ui.separator();
        let cr = &self.data.configs[self.selected];
        let s = &cr.stats;
        ui.strong(format!("Config #{}", self.selected + 1));
        egui::Grid::new("stats")
            .num_columns(2)
            .spacing([16.0, 4.0])
            .striped(true)
            .show(ui, |ui| {
                let sd = s.sd.map(|v| format!("{v:.4}")).unwrap_or_else(|| "—".into());
                let rows = [
                    ("n", format!("{}", s.n)),
                    ("mean", format!("{:.4}", s.mean)),
                    ("sd", sd),
                    ("min", format!("{:.4}", s.min)),
                    ("p05", format!("{:.4}", s.p05)),
                    ("p25", format!("{:.4}", s.p25)),
                    ("median", format!("{:.4}", s.median)),
                    ("p75", format!("{:.4}", s.p75)),
                    ("p95", format!("{:.4}", s.p95)),
                    ("max", format!("{:.4}", s.max)),
                ];
                for (k, v) in rows {
                    ui.label(k);
                    ui.monospace(v);
                    ui.end_row();
                }
            });

        ui.separator();
        ui.add(egui::Slider::new(&mut self.bins, 10..=100).text("histogram bins"));

        ui.separator();
        ui.label("Excel output");
        ui.add(egui::TextEdit::singleline(&mut self.xlsx_path).desired_width(f32::INFINITY));
        if ui.button("Export Excel").clicked() {
            self.status = match export::write_xlsx(&self.data, self.selected, &self.xlsx_path) {
                Ok(()) => format!("Wrote {}", self.xlsx_path),
                Err(e) => format!("Export failed: {e}"),
            };
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }

    fn plots(&self, ui: &mut egui::Ui) {
        let cr = &self.data.configs[self.selected];
        let c = cr.config;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading(format!("Config #{} — distribution", self.selected + 1));
                let h = histogram(&cr.samples, self.bins);
                let bars: Vec<Bar> = h
                    .bins
                    .iter()
                    .map(|b| Bar::new((b.lo + b.hi) / 2.0, b.count as f64))
                    .collect();
                let bar_width = h
                    .bins
                    .first()
                    .map(|b| (b.hi - b.lo) * 0.9)
                    .unwrap_or(1.0);
                Plot::new("histogram")
                    .height(260.0)
                    .legend(Legend::default().position(Corner::RightTop))
                    .x_axis_label("descent time (s)")
                    .y_axis_label("trials")
                    .show(ui, |plot_ui| {
                        plot_ui.bar_chart(
                            BarChart::new("count", bars)
                                .width(bar_width)
                                .color(egui::Color32::from_rgb(0x4C, 0x8B, 0xD9)),
                        );
                        plot_ui.vline(
                            VLine::new("mean", cr.stats.mean)
                                .color(egui::Color32::from_rgb(0xE0, 0x6C, 0x1F)),
                        );
                        plot_ui.vline(
                            VLine::new("median", cr.stats.median)
                                .color(egui::Color32::from_rgb(0x2E, 0x8B, 0x57)),
                        );
                    });

                ui.add_space(12.0);
                ui.heading(format!(
                    "Distribution by height (size {}, wing {}, paper {}, clips {})",
                    c.size, c.wing, c.paper, c.clips
                ));
                let boxes: Vec<BoxElem> = self
                    .heights
                    .iter()
                    .filter_map(|&height| {
                        find_config(
                            &self.data.configs,
                            c.size,
                            c.wing,
                            c.paper,
                            c.clips,
                            height,
                        )
                        .map(|i| {
                            let s = &self.data.configs[i].stats;
                            BoxElem::new(
                                height,
                                BoxSpread::new(s.min, s.p25, s.median, s.p75, s.max),
                            )
                            .box_width(0.3)
                            .whisker_width(0.2)
                        })
                    })
                    .collect();
                Plot::new("by_height")
                    .height(250.0)
                    .legend(Legend::default().position(Corner::RightTop))
                    .x_axis_label("height (m)")
                    .y_axis_label("descent time (s)")
                    .show(ui, |plot_ui| {
                        plot_ui.box_plot(
                            BoxPlot::new("min/p25/median/p75/max", boxes)
                                .color(egui::Color32::from_rgb(0x4C, 0x8B, 0xD9)),
                        );
                    });

                ui.add_space(12.0);
                ui.heading(format!(
                    "Mean descent time vs height (size {}, wing {}, paper {})",
                    c.size, c.wing, c.paper
                ));
                let series: Vec<(u32, Vec<[f64; 2]>)> = self
                    .clips
                    .iter()
                    .filter_map(|&clip| {
                        let pts: Vec<[f64; 2]> = self
                            .heights
                            .iter()
                            .filter_map(|&height| {
                                find_config(
                                    &self.data.configs,
                                    c.size,
                                    c.wing,
                                    c.paper,
                                    clip,
                                    height,
                                )
                                .map(|i| [height, self.data.configs[i].stats.mean])
                            })
                            .collect();
                        (!pts.is_empty()).then_some((clip, pts))
                    })
                    .collect();
                Plot::new("mean_by_height")
                    .height(250.0)
                    .legend(Legend::default().position(Corner::RightTop))
                    .x_axis_label("height (m)")
                    .y_axis_label("mean descent time (s)")
                    .show(ui, |plot_ui| {
                        for (clip, pts) in series {
                            plot_ui.line(Line::new(format!("clips = {clip}"), pts).width(2.0));
                        }
                    });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("controls")
            .resizable(true)
            .default_size(300.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
            });
        egui::CentralPanel::default().show(ui, |ui| self.plots(ui));
    }
}
