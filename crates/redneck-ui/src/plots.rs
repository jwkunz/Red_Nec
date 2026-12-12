//! 3D radiation pattern mesh builder, 2D polar plots, interactive Smith chart, and sweep plots.

use std::f64::consts::PI;

use redneck_core::SweepExportRow;
use serde::{Deserialize, Serialize};

use crate::theme::DARK_THEME;
use crate::viewport::Vertex3D;

/// Colormap presets for radiation patterns, currents, and near-field slices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Colormap {
    #[default]
    CrimsonGold,
    Thermal,
    Viridis,
}

impl Colormap {
    /// Evaluates RGBA color for normalized value `t in [0, 1]`.
    pub fn sample(&self, t: f32, alpha: f32) -> [f32; 4] {
        let u = t.clamp(0.0, 1.0);
        match self {
            Self::CrimsonGold => {
                // Dark obsidian-umber -> deep crimson -> bright red -> warm gold/parchment
                if u < 0.35 {
                    let s = u / 0.35;
                    [0.14 + 0.56 * s, 0.06 + 0.02 * s, 0.06, alpha]
                } else if u < 0.72 {
                    let s = (u - 0.35) / 0.37;
                    [0.70 + 0.22 * s, 0.08 + 0.42 * s, 0.06 + 0.08 * s, alpha]
                } else {
                    let s = (u - 0.72) / 0.28;
                    [0.92 + 0.06 * s, 0.50 + 0.40 * s, 0.14 + 0.62 * s, alpha]
                }
            }
            Self::Thermal => {
                if u < 0.5 {
                    let s = u * 2.0;
                    [0.1 + 0.8 * s, 0.05 + 0.2 * s, 0.45 * (1.0 - s), alpha]
                } else {
                    let s = (u - 0.5) * 2.0;
                    [0.9 + 0.1 * s, 0.25 + 0.75 * s, 0.7 * s, alpha]
                }
            }
            Self::Viridis => [
                (0.267 + 0.726 * u * u).clamp(0.0, 1.0),
                (0.005 + 0.90 * u).clamp(0.0, 1.0),
                (0.329 + 0.25 * (1.0 - (2.0 * u - 1.0).abs()) - 0.2 * u).clamp(0.0, 1.0),
                alpha,
            ],
        }
    }
}

/// Polarization component selector for far-field views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PolarizationView {
    #[default]
    Total,
    Theta,
    Phi,
    Rhcp,
    Lhcp,
    AxialRatio,
}

/// Radial scaling mode for 3D and 2D radiation patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PatternScale {
    #[default]
    Db,
    Linear,
}

/// Configuration for rendering a 3D far-field radiation pattern overlay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatternRenderConfig {
    pub opacity: f32,
    pub colormap: Colormap,
    pub scale: PatternScale,
    pub dynamic_range_db: f64,
    pub polarization: PolarizationView,
    pub radius_scale: f32,
}

impl Default for PatternRenderConfig {
    fn default() -> Self {
        Self {
            opacity: 0.78,
            colormap: Colormap::CrimsonGold,
            scale: PatternScale::Db,
            dynamic_range_db: 30.0,
            polarization: PolarizationView::Total,
            radius_scale: 0.85,
        }
    }
}

/// Indexed triangle mesh for `wgpu` 3D radiation pattern rendering.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PatternMesh {
    pub vertices: Vec<Vertex3D>,
    pub indices: Vec<u32>,
}

/// Builds an indexed 3D spherical triangle mesh from a `(theta_deg x phi_deg)` gain grid (dBi).
pub fn build_radiation_pattern_mesh(
    theta_deg: &[f64],
    phi_deg: &[f64],
    gains_dbi: &[f64],
    cfg: &PatternRenderConfig,
) -> PatternMesh {
    let nt = theta_deg.len();
    let np = phi_deg.len();
    if nt < 2 || np < 2 || gains_dbi.len() < nt * np {
        return PatternMesh::default();
    }

    let max_db = gains_dbi
        .iter()
        .copied()
        .filter(|g| g.is_finite())
        .fold(f64::NEG_INFINITY, f64::max);
    if !max_db.is_finite() {
        return PatternMesh::default();
    }
    let dr = cfg.dynamic_range_db.max(5.0);
    let min_db = max_db - dr;

    let mut vertices = Vec::with_capacity(nt * np);
    for (it, &t_deg) in theta_deg.iter().enumerate() {
        let t = t_deg.to_radians();
        let (st, ct) = t.sin_cos();
        for (ip, &p_deg) in phi_deg.iter().enumerate() {
            let p = p_deg.to_radians();
            let (sp, cp) = p.sin_cos();
            let g = gains_dbi[it * np + ip];
            let norm = match cfg.scale {
                PatternScale::Db => ((g - min_db) / dr).clamp(0.0, 1.0),
                PatternScale::Linear => 10.0_f64.powf((g - max_db) / 10.0).clamp(0.0, 1.0),
            };
            let r = (norm as f32) * cfg.radius_scale;
            let pos = [r * (st * cp) as f32, r * (st * sp) as f32, r * ct as f32];
            let color = cfg.colormap.sample(norm as f32, cfg.opacity);
            vertices.push(Vertex3D {
                position: pos,
                color,
            });
        }
    }

    let mut indices = Vec::with_capacity((nt - 1) * (np - 1) * 6);
    for it in 0..(nt - 1) {
        for ip in 0..(np - 1) {
            let a = (it * np + ip) as u32;
            let b = (it * np + ip + 1) as u32;
            let c = ((it + 1) * np + ip) as u32;
            let d = ((it + 1) * np + ip + 1) as u32;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    PatternMesh { vertices, indices }
}

/// Named 1D polar cut trace for multi-trace comparison overlays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolarTrace {
    pub label: String,
    pub color: String,
    /// Pairs of `(angle_deg, gain_dbi)`.
    pub samples: Vec<(f64, f64)>,
}

/// Renders a dark-themed 2D polar radiation pattern plot as SVG.
pub fn render_polar_cut_svg(traces: &[PolarTrace], dynamic_range_db: f64, size_px: f64) -> String {
    let cx = size_px * 0.5;
    let cy = size_px * 0.5;
    let radius = size_px * 0.40;
    let dr = dynamic_range_db.max(10.0);

    let max_db = traces
        .iter()
        .flat_map(|t| t.samples.iter().map(|s| s.1))
        .filter(|g| g.is_finite())
        .fold(f64::NEG_INFINITY, f64::max);
    let top_db = if max_db.is_finite() { max_db } else { 0.0 };
    let min_db = top_db - dr;

    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{size_px}' height='{size_px}' viewBox='0 0 {size_px} {size_px}' style='background:{bg}'>",
        bg = DARK_THEME.bg_primary
    );

    // Concentric dB rings
    for k in 1..=4 {
        let frac = (k as f64) / 4.0;
        let r = radius * frac;
        svg.push_str(&format!(
            "<circle cx='{cx:.1}' cy='{cy:.1}' r='{r:.1}' fill='none' stroke='{st}' stroke-width='1'/>",
            st = DARK_THEME.border_umber
        ));
    }
    // Radial spokes every 30 deg
    for deg in (0..360).step_by(30) {
        let rad = (deg as f64).to_radians();
        let x2 = cx + radius * rad.sin();
        let y2 = cy - radius * rad.cos();
        svg.push_str(&format!(
            "<line x1='{cx:.1}' y1='{cy:.1}' x2='{x2:.1}' y2='{y2:.1}' stroke='{st}' stroke-width='0.8'/>",
            st = DARK_THEME.border_umber
        ));
    }

    for trace in traces {
        if trace.samples.len() < 2 {
            continue;
        }
        let mut pts = String::new();
        for &(ang_deg, g_db) in &trace.samples {
            let frac = ((g_db - min_db) / dr).clamp(0.0, 1.0);
            let r = radius * frac;
            let rad = ang_deg.to_radians();
            let x = cx + r * rad.sin();
            let y = cy - r * rad.cos();
            pts.push_str(&format!("{x:.1},{y:.1} "));
        }
        svg.push_str(&format!(
            "<polyline fill='none' stroke='{}' stroke-width='2' points='{}'/>",
            trace.color,
            pts.trim()
        ));
    }

    svg.push_str("</svg>");
    svg
}

/// Renders a dark-themed interactive Smith chart as SVG with constant-R/X grids and SWR=2 circle.
pub fn render_smith_chart_svg(points: &[SweepExportRow], size_px: f64) -> String {
    let cx = size_px * 0.5;
    let cy = size_px * 0.5;
    let radius = size_px * 0.44;

    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{size_px}' height='{size_px}' viewBox='0 0 {size_px} {size_px}' style='background:{bg}'>",
        bg = DARK_THEME.bg_primary
    );

    // Outer unit circle |Gamma| = 1
    svg.push_str(&format!(
        "<circle cx='{cx:.1}' cy='{cy:.1}' r='{radius:.1}' fill='none' stroke='{st}' stroke-width='1.5'/>",
        st = DARK_THEME.border_bronze
    ));
    // Real axis
    svg.push_str(&format!(
        "<line x1='{:.1}' y1='{cy:.1}' x2='{:.1}' y2='{cy:.1}' stroke='{st}' stroke-width='1'/>",
        cx - radius,
        cx + radius,
        st = DARK_THEME.border_umber
    ));
    // Constant-resistance circles: r_norm in [0.5, 1.0, 2.0]
    for r_norm in [0.5_f64, 1.0, 2.0] {
        let rc = radius / (1.0 + r_norm);
        let rcx = cx + radius * (r_norm / (1.0 + r_norm));
        svg.push_str(&format!(
            "<circle cx='{rcx:.1}' cy='{cy:.1}' r='{rc:.1}' fill='none' stroke='{st}' stroke-width='0.9'/>",
            st = DARK_THEME.border_umber
        ));
    }
    // Constant SWR = 2.0 circle (|Gamma| = 1/3)
    let r_swr2 = radius / 3.0;
    svg.push_str(&format!(
        "<circle cx='{cx:.1}' cy='{cy:.1}' r='{r_swr2:.1}' fill='none' stroke='{st}' stroke-dasharray='4,3' stroke-width='1'/>",
        st = DARK_THEME.accent_crimson
    ));

    // Plot S11 trajectory
    if !points.is_empty() {
        let mut pts = String::new();
        for p in points {
            let x = cx + radius * p.s11_re.clamp(-1.0, 1.0);
            let y = cy - radius * p.s11_im.clamp(-1.0, 1.0);
            pts.push_str(&format!("{x:.1},{y:.1} "));
        }
        svg.push_str(&format!(
            "<polyline fill='none' stroke='{col}' stroke-width='2' points='{pts}'/>",
            col = DARK_THEME.text_primary,
            pts = pts.trim()
        ));
        for p in points {
            let x = cx + radius * p.s11_re.clamp(-1.0, 1.0);
            let y = cy - radius * p.s11_im.clamp(-1.0, 1.0);
            svg.push_str(&format!(
                "<circle cx='{x:.1}' cy='{y:.1}' r='3' fill='{col}'/>",
                col = DARK_THEME.accent_crimson_hover
            ));
        }
    }

    svg.push_str("</svg>");
    let _ = PI;
    svg
}

/// Metric plotted against frequency in rectangular sweep charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SweepMetric {
    Swr,
    ReturnLossDb,
    ImpedanceRx,
    Efficiency,
    PeakGainDbi,
}

/// Renders a rectangular frequency-sweep plot as SVG.
pub fn render_sweep_svg(
    points: &[SweepExportRow],
    metric: SweepMetric,
    width: f64,
    height: f64,
) -> String {
    let pad = 28.0;
    let w = (width - 2.0 * pad).max(10.0);
    let h = (height - 2.0 * pad).max(10.0);
    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}' viewBox='0 0 {width} {height}' style='background:{bg}'>",
        bg = DARK_THEME.bg_primary
    );
    svg.push_str(&format!(
        "<rect x='{pad}' y='{pad}' width='{w}' height='{h}' fill='none' stroke='{st}' stroke-width='1'/>",
        st = DARK_THEME.border_umber
    ));

    if points.len() >= 2 {
        let f_min = points.first().unwrap().frequency_mhz;
        let f_max = points.last().unwrap().frequency_mhz;
        let f_span = (f_max - f_min).max(1e-6);

        let values: Vec<f64> = points
            .iter()
            .map(|p| match metric {
                SweepMetric::Swr => p.swr.min(10.0),
                SweepMetric::ReturnLossDb => p.return_loss_db,
                SweepMetric::ImpedanceRx => p.r_ohm,
                SweepMetric::Efficiency => p.efficiency * 100.0,
                SweepMetric::PeakGainDbi => p.peak_gain_dbi,
            })
            .collect();
        let y_min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let y_max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let y_span = (y_max - y_min).max(1e-3);

        let mut pts = String::new();
        for (p, &val) in points.iter().zip(values.iter()) {
            let x = pad + ((p.frequency_mhz - f_min) / f_span) * w;
            let y = pad + h - ((val - y_min) / y_span) * h;
            pts.push_str(&format!("{x:.1},{y:.1} "));
        }
        svg.push_str(&format!(
            "<polyline fill='none' stroke='{col}' stroke-width='2' points='{pts}'/>",
            col = DARK_THEME.accent_crimson_hover,
            pts = pts.trim()
        ));
    }

    svg.push_str("</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_3d_pattern_mesh_and_2d_svgs() {
        let theta = vec![0.0, 45.0, 90.0, 135.0, 180.0];
        let phi = vec![0.0, 90.0, 180.0, 270.0];
        let gains = vec![-20.0; theta.len() * phi.len()];
        let mut gains_mod = gains;
        for ip in 0..phi.len() {
            gains_mod[2 * phi.len() + ip] = 2.15;
        }
        let mesh =
            build_radiation_pattern_mesh(&theta, &phi, &gains_mod, &PatternRenderConfig::default());
        assert_eq!(mesh.vertices.len(), 20);
        assert_eq!(mesh.indices.len(), 4 * 3 * 6);

        let trace = PolarTrace {
            label: "300 MHz".into(),
            color: DARK_THEME.accent_crimson.into(),
            samples: vec![(0.0, -20.0), (90.0, 2.15), (180.0, -20.0)],
        };
        let polar_svg = render_polar_cut_svg(&[trace], 30.0, 240.0);
        assert!(polar_svg.contains("<polyline"));

        let sweep_rows = vec![
            SweepExportRow {
                frequency_mhz: 290.0,
                r_ohm: 65.0,
                x_ohm: -20.0,
                swr: 1.5,
                return_loss_db: 14.0,
                s11_re: 0.15,
                s11_im: -0.18,
                efficiency: 0.99,
                peak_gain_dbi: 2.1,
            },
            SweepExportRow {
                frequency_mhz: 300.0,
                r_ohm: 73.0,
                x_ohm: 0.0,
                swr: 1.46,
                return_loss_db: 14.5,
                s11_re: 0.187,
                s11_im: 0.0,
                efficiency: 0.99,
                peak_gain_dbi: 2.15,
            },
        ];
        let smith = render_smith_chart_svg(&sweep_rows, 240.0);
        assert!(smith.contains("stroke-dasharray"));
        let swr_svg = render_sweep_svg(&sweep_rows, SweepMetric::Swr, 300.0, 160.0);
        assert!(swr_svg.contains("<polyline"));
    }
}
