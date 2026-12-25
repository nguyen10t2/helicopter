use rust_xlsxwriter::{
    Chart, ChartType, Color, ConditionalFormat3ColorScale, Format, FormatAlign, FormatBorder,
    Workbook, Worksheet, XlsxError,
};

use crate::data::{Config, ConfigResult, Dataset, histogram};

const TITLE_ROW: usize = 0;
const SUMMARY_HEADER_ROW: usize = 3;
const SUMMARY_FIRST_ROW: usize = 4;
const SUMMARY_HEADERS: [&str; 15] = [
    "size", "wing", "paper", "clips", "height", "n", "mean", "sd", "min", "p05", "p25", "median",
    "p75", "p95", "max",
];

fn fmt_title() -> Format {
    Format::new()
        .set_bold()
        .set_font_size(14)
        .set_font_color(Color::RGB(0x1F4E78))
}

fn fmt_header() -> Format {
    Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x1F4E78))
        .set_align(FormatAlign::Center)
        .set_border(FormatBorder::Thin)
}

fn fmt_num4() -> Format {
    Format::new().set_num_format("0.0000")
}

fn fmt_int() -> Format {
    Format::new().set_num_format("0")
}

fn write_header(ws: &mut Worksheet, row: u32, col: u16, labels: &[&str]) -> Result<(), XlsxError> {
    let fmt = fmt_header();
    for (i, label) in labels.iter().enumerate() {
        ws.write_string_with_format(row, col + i as u16, *label, &fmt)?;
    }
    Ok(())
}

fn write_summary(ws: &mut Worksheet, data: &Dataset) -> Result<(), XlsxError> {
    ws.write_string_with_format(
        TITLE_ROW as u32,
        0,
        format!(
            "Helicopter sweep — {} configs × {} trials/config (seed {}, rng {})",
            data.configs.len(),
            data.trials_per_config,
            data.seed,
            data.rng
        ),
        &fmt_title(),
    )?;
    ws.write_string(
        1,
        0,
        format!(
            "schema_version={} | model_version={}",
            data.schema_version, data.model_version
        ),
    )?;
    write_header(ws, SUMMARY_HEADER_ROW as u32, 0, &SUMMARY_HEADERS)?;

    let num4 = fmt_num4();
    let int = fmt_int();
    let first = SUMMARY_FIRST_ROW;
    let last = first + data.configs.len() - 1;

    for (i, cr) in data.configs.iter().enumerate() {
        let row = (first + i) as u32;
        let c = &cr.config;
        let s = &cr.stats;
        ws.write_number(row, 0, c.size)?;
        ws.write_number(row, 1, c.wing)?;
        ws.write_number(row, 2, c.paper)?;
        ws.write_number(row, 3, c.clips)?;
        ws.write_number(row, 4, c.height)?;
        ws.write_number_with_format(row, 5, s.n as f64, &int)?;
        ws.write_number_with_format(row, 6, s.mean, &num4)?;
        if let Some(sd) = s.sd {
            ws.write_number_with_format(row, 7, sd, &num4)?;
        }
        ws.write_number_with_format(row, 8, s.min, &num4)?;
        ws.write_number_with_format(row, 9, s.p05, &num4)?;
        ws.write_number_with_format(row, 10, s.p25, &num4)?;
        ws.write_number_with_format(row, 11, s.median, &num4)?;
        ws.write_number_with_format(row, 12, s.p75, &num4)?;
        ws.write_number_with_format(row, 13, s.p95, &num4)?;
        ws.write_number_with_format(row, 14, s.max, &num4)?;
    }

    let widths = [
        7.0, 7.0, 8.0, 7.0, 8.0, 8.0, 11.0, 11.0, 11.0, 11.0, 11.0, 11.0, 11.0, 11.0, 11.0,
    ];
    for (col, width) in widths.iter().enumerate() {
        ws.set_column_width(col as u16, *width)?;
    }
    ws.set_freeze_panes((SUMMARY_HEADER_ROW + 1) as u32, 5)?;
    ws.autofilter(
        SUMMARY_HEADER_ROW as u32,
        0,
        last as u32,
        (SUMMARY_HEADERS.len() - 1) as u16,
    )?;

    let scale = ConditionalFormat3ColorScale::new()
        .set_minimum_color(Color::RGB(0x63BE7B))
        .set_midpoint_color(Color::RGB(0xFFEB84))
        .set_maximum_color(Color::RGB(0xF8696B));
    for col in [6u16, 7u16] {
        ws.add_conditional_format(first as u32, col, last as u32, col, &scale)?;
    }
    Ok(())
}

fn write_selected(ws: &mut Worksheet, cr: &ConfigResult, index: usize) -> Result<(), XlsxError> {
    let c = &cr.config;
    let s = &cr.stats;
    let config_header_row = 2u32;
    let config_value_row = 3u32;
    let stats_header_row = 5u32;
    let stats_value_row = 6u32;
    let hist_header_row = 8u32;
    let hist_first_row = 9u32;

    ws.write_string_with_format(
        TITLE_ROW as u32,
        0,
        format!("Config #{} — selected", index + 1),
        &fmt_title(),
    )?;

    write_header(
        ws,
        config_header_row,
        0,
        &[
            "size (in)",
            "wing (1/8)",
            "paper (g/m2)",
            "clips",
            "height (m)",
        ],
    )?;
    ws.write_number(config_value_row, 0, c.size)?;
    ws.write_number(config_value_row, 1, c.wing)?;
    ws.write_number(config_value_row, 2, c.paper)?;
    ws.write_number(config_value_row, 3, c.clips)?;
    ws.write_number(config_value_row, 4, c.height)?;

    write_header(
        ws,
        stats_header_row,
        0,
        &[
            "n", "mean", "sd", "min", "p05", "p25", "median", "p75", "p95", "max",
        ],
    )?;
    let num4 = fmt_num4();
    let int = fmt_int();
    ws.write_number_with_format(stats_value_row, 0, s.n as f64, &int)?;
    ws.write_number_with_format(stats_value_row, 1, s.mean, &num4)?;
    if let Some(sd) = s.sd {
        ws.write_number_with_format(stats_value_row, 2, sd, &num4)?;
    }
    let rest = [s.min, s.p05, s.p25, s.median, s.p75, s.p95, s.max];
    for (i, v) in rest.iter().enumerate() {
        ws.write_number_with_format(stats_value_row, (3 + i) as u16, *v, &num4)?;
    }

    let h = histogram(&cr.samples, 20);
    write_header(
        ws,
        hist_header_row,
        0,
        &["bin center (s)", "count", "bin low (s)", "bin high (s)"],
    )?;
    let num5 = Format::new().set_num_format("0.00000");
    for (i, bin) in h.bins.iter().enumerate() {
        let row = hist_first_row + i as u32;
        ws.write_number_with_format(row, 0, (bin.lo + bin.hi) / 2.0, &num5)?;
        ws.write_number_with_format(row, 1, bin.count as f64, &int)?;
        ws.write_number_with_format(row, 2, bin.lo, &num5)?;
        ws.write_number_with_format(row, 3, bin.hi, &num5)?;
    }

    for col in 0..4u16 {
        ws.set_column_width(col, 14.0)?;
    }

    if !h.bins.is_empty() {
        let last = hist_first_row + h.bins.len() as u32 - 1;
        let mut chart = Chart::new(ChartType::Column);
        chart
            .add_series()
            .set_name(("Selected", hist_header_row, 1, hist_header_row, 1))
            .set_values(("Selected", hist_first_row, 1, last, 1))
            .set_categories(("Selected", hist_first_row, 0, last, 0))
            .set_gap(0);
        let title = format!("Descent time distribution — config #{}", index + 1);
        chart.title().set_name(title.as_str());
        chart.x_axis().set_name("descent time (s)");
        chart.y_axis().set_name("trials");
        chart.set_width(760);
        chart.set_height(380);
        ws.insert_chart(hist_header_row, 6, &chart)?;
    }
    Ok(())
}

fn write_samples(ws: &mut Worksheet, cr: &ConfigResult, index: usize) -> Result<(), XlsxError> {
    ws.write_string_with_format(
        TITLE_ROW as u32,
        0,
        format!("Samples — config #{}", index + 1),
        &fmt_title(),
    )?;
    write_header(ws, 2, 0, &["trial", "descent time (s)"])?;
    let num7 = Format::new().set_num_format("0.0000000");
    let int = fmt_int();
    for (i, &t) in cr.samples.iter().enumerate() {
        let row = 3 + i as u32;
        ws.write_number_with_format(row, 0, (i + 1) as f64, &int)?;
        ws.write_number_with_format(row, 1, t, &num7)?;
    }
    ws.set_column_width(0, 9.0)?;
    ws.set_column_width(1, 16.0)?;
    ws.set_freeze_panes(3, 0)?;
    Ok(())
}

fn unique_f64(mut out: Vec<f64>) -> Vec<f64> {
    out.sort_by(|a, b| a.total_cmp(b));
    out.dedup();
    out
}

fn write_compare(ws: &mut Worksheet, data: &Dataset, selected: &Config) -> Result<(), XlsxError> {
    let filter = |c: &Config| {
        c.size == selected.size && c.wing == selected.wing && c.paper == selected.paper
    };
    let heights = unique_f64(
        data.configs
            .iter()
            .filter(|cr| filter(&cr.config))
            .map(|cr| cr.config.height)
            .collect(),
    );
    let mut clips: Vec<u32> = data
        .configs
        .iter()
        .filter(|cr| filter(&cr.config))
        .map(|cr| cr.config.clips)
        .collect();
    clips.sort_unstable();
    clips.dedup();

    ws.write_string_with_format(
        TITLE_ROW as u32,
        0,
        format!(
            "Mean descent time vs height (size {}, wing {}, paper {})",
            selected.size, selected.wing, selected.paper
        ),
        &fmt_title(),
    )?;

    let header_row = 3u32;
    ws.write_string_with_format(header_row, 0, "height (m)", &fmt_header())?;
    let mut labels: Vec<String> = Vec::new();
    for (i, clip) in clips.iter().enumerate() {
        labels.push(format!("clips = {clip}"));
        ws.write_string_with_format(header_row, (1 + i) as u16, &labels[i], &fmt_header())?;
    }

    let first = 4u32;
    let num4 = fmt_num4();
    for (ri, &h) in heights.iter().enumerate() {
        let row = first + ri as u32;
        ws.write_number(row, 0, h)?;
        for (ci, &clip) in clips.iter().enumerate() {
            if let Some(cr) = data
                .configs
                .iter()
                .find(|cr| filter(&cr.config) && cr.config.height == h && cr.config.clips == clip)
            {
                ws.write_number_with_format(row, (1 + ci) as u16, cr.stats.mean, &num4)?;
            }
        }
    }
    ws.set_column_width(0, 11.0)?;
    for i in 0..clips.len() {
        ws.set_column_width((1 + i) as u16, 12.0)?;
    }

    if !heights.is_empty() && !clips.is_empty() {
        let last = first + heights.len() as u32 - 1;
        let mut chart = Chart::new(ChartType::Line);
        for (ci, _) in clips.iter().enumerate() {
            let col = (1 + ci) as u16;
            chart
                .add_series()
                .set_name(("Compare", header_row, col, header_row, col))
                .set_values(("Compare", first, col, last, col))
                .set_categories(("Compare", first, 0, last, 0));
        }
        chart.title().set_name("Mean descent time vs height");
        chart.x_axis().set_name("height (m)");
        chart.y_axis().set_name("mean descent time (s)");
        chart.set_width(760);
        chart.set_height(400);
        ws.insert_chart(header_row, (clips.len() + 2) as u16, &chart)?;
    }
    Ok(())
}

/// Ghi workbook gồm Summary (toàn bộ config), Selected + histogram chart,
/// Samples của config đang chọn, và Compare (mean theo height, mỗi clips 1 line).
pub fn write_xlsx(data: &Dataset, selected: usize, path: &str) -> Result<(), XlsxError> {
    let selected = selected.min(data.configs.len() - 1);
    let mut workbook = Workbook::new();

    {
        let ws = workbook.add_worksheet().set_name("Summary")?;
        write_summary(ws, data)?;
    }
    {
        let ws = workbook.add_worksheet().set_name("Selected")?;
        write_selected(ws, &data.configs[selected], selected)?;
    }
    {
        let ws = workbook.add_worksheet().set_name("Samples")?;
        write_samples(ws, &data.configs[selected], selected)?;
    }
    {
        let ws = workbook.add_worksheet().set_name("Compare")?;
        write_compare(ws, data, &data.configs[selected].config)?;
    }

    workbook.save(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset() -> Dataset {
        let json = r#"{
          "schema_version": 1, "model_version": 1, "seed": 0,
          "trials_per_config": 4, "rng": "chacha12",
          "configs": [
            {"config":{"size":2.0,"wing":3.0,"paper":60.0,"clips":0,"height":1.0},
             "stats":{"n":4,"mean":0.8,"sd":0.01,"min":0.78,"p05":0.785,"p25":0.79,"median":0.8,"p75":0.81,"p95":0.815,"max":0.82},
             "samples":[0.78,0.79,0.81,0.82]},
            {"config":{"size":2.0,"wing":3.0,"paper":60.0,"clips":0,"height":1.5},
             "stats":{"n":4,"mean":1.2,"sd":0.02,"min":1.17,"p05":1.18,"p25":1.19,"median":1.2,"p75":1.21,"p95":1.22,"max":1.23},
             "samples":[1.17,1.19,1.21,1.23]},
            {"config":{"size":2.0,"wing":3.0,"paper":60.0,"clips":1,"height":1.0},
             "stats":{"n":4,"mean":0.75,"sd":0.01,"min":0.73,"p05":0.735,"p25":0.74,"median":0.75,"p75":0.76,"p95":0.765,"max":0.77},
             "samples":[0.73,0.74,0.76,0.77]}
          ]
        }"#;
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn writes_non_empty_workbook() {
        let path = std::env::temp_dir().join("helicopter_viewer_test.xlsx");
        let path_str = path.to_string_lossy().to_string();
        write_xlsx(&dataset(), 0, &path_str).unwrap();
        let meta = std::fs::metadata(&path).unwrap();
        assert!(meta.len() > 5000, "xlsx too small: {} bytes", meta.len());
        let _ = std::fs::remove_file(&path);
    }
}
