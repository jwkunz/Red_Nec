//! Field Monitor & Probe evaluation: Near-Field slices & 3D boxes with FCC/ICNIRP exposure
//! contours, Far-Field cuts & full spheres, RCS monitors, Point probes, Current monitors,
//! and CSV export.

use std::f64::consts::PI;

use num_complex::Complex64;
use rednec_core::{
    export_currents_csv, export_far_field_csv, export_near_field_csv, Excitation, FieldMonitor,
    Project, SegmentSoA, SPEED_OF_LIGHT,
};
use serde::{Deserialize, Serialize};

use crate::error::SolverError;
use crate::fields::{
    compute_far_field, compute_near_field, compute_polar_cut_metrics, eval_far_field_direction,
    FarFieldGrid, NearFieldPoint, PolarCutMetrics,
};
use crate::ground::GroundContext;
use crate::mom::{solve, SolveResult};

/// Single segment current sample returned by a [`FieldMonitor::CurrentMonitor`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrentMonitorSample {
    pub segment_index: usize,
    pub tag: u32,
    pub seg_in_tag: usize,
    pub position: [f64; 3],
    pub current: Complex64,
    pub magnitude_amps: f64,
    pub phase_deg: f64,
}

/// Structured evaluation output for any [`FieldMonitor`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MonitorOutput {
    NearFieldSlice {
        name: String,
        plane: String,
        offset_m: f64,
        exposure_limit_w_per_m2: f64,
        points: Vec<NearFieldPoint>,
        max_e_v_per_m: f64,
        max_h_a_per_m: f64,
        max_power_density_w_per_m2: f64,
        exceeding_exposure_count: usize,
    },
    NearFieldBox {
        name: String,
        center: [f64; 3],
        size: [f64; 3],
        resolution: [usize; 3],
        exposure_limit_w_per_m2: f64,
        points: Vec<NearFieldPoint>,
        max_e_v_per_m: f64,
        max_h_a_per_m: f64,
        max_power_density_w_per_m2: f64,
        exceeding_exposure_count: usize,
    },
    NearFieldPoint {
        name: String,
        position: [f64; 3],
        frequency_mhz: f64,
        point: NearFieldPoint,
    },
    FarFieldCut {
        name: String,
        cut_plane: String,
        fixed_angle_deg: f64,
        grid: FarFieldGrid,
        metrics: PolarCutMetrics,
    },
    FarFieldSphere {
        name: String,
        grid: FarFieldGrid,
    },
    Rcs {
        name: String,
        cut_plane: String,
        fixed_angle_deg: f64,
        incident_theta_deg: f64,
        incident_phi_deg: f64,
        angles_deg: Vec<f64>,
        rcs_m2: Vec<f64>,
        rcs_dbsm: Vec<f64>,
        peak_rcs_dbsm: f64,
    },
    Current {
        name: String,
        tag: u32,
        segments: Vec<CurrentMonitorSample>,
        max_current_amps: f64,
    },
}

/// Evaluates all [`FieldMonitor`] entries configured on `project` at `freq_mhz`.
pub fn evaluate_all_monitors(
    project: &Project,
    freq_mhz: f64,
) -> Result<Vec<MonitorOutput>, SolverError> {
    let soa = project.compile_segments(freq_mhz)?;
    if soa.is_empty() {
        return Err(SolverError::EmptyModel);
    }
    let needs_driven = project
        .field_monitors
        .iter()
        .any(|m| !matches!(m, FieldMonitor::RcsMonitor { .. }));
    let driven_res = if needs_driven {
        Some(solve(project, freq_mhz)?)
    } else {
        None
    };

    let mut outputs = Vec::with_capacity(project.field_monitors.len());
    for mon in &project.field_monitors {
        outputs.push(evaluate_monitor(
            project,
            &soa,
            driven_res.as_ref(),
            mon,
            freq_mhz,
        )?);
    }
    Ok(outputs)
}

/// Evaluates a single [`FieldMonitor`] against `soa` and (for non-RCS monitors) `solve_res`.
pub fn evaluate_monitor(
    project: &Project,
    soa: &SegmentSoA,
    solve_res: Option<&SolveResult>,
    monitor: &FieldMonitor,
    freq_mhz: f64,
) -> Result<MonitorOutput, SolverError> {
    match monitor {
        FieldMonitor::NearFieldSlice {
            name,
            plane,
            offset_m,
            span_m,
            resolution,
            exposure_limit_w_per_m2,
        } => {
            let res = solve_res.ok_or_else(|| {
                SolverError::InvalidConfig("missing driven solution for near-field slice".into())
            })?;
            let n = (*resolution).clamp(2, 61);
            let half = 0.5 * span_m.abs().max(0.05);
            let plane_lc = plane.to_ascii_lowercase();
            let mut coords = Vec::with_capacity(n * n);
            for iv in 0..n {
                let v = -half + (2.0 * half) * (iv as f64) / ((n - 1) as f64);
                for iu in 0..n {
                    let u = -half + (2.0 * half) * (iu as f64) / ((n - 1) as f64);
                    let pt = match plane_lc.as_str() {
                        "xy" => [u, v, *offset_m],
                        "yz" => [*offset_m, u, v],
                        _ => [u, *offset_m, v],
                    };
                    coords.push(pt);
                }
            }
            let points = compute_near_field(soa, res, project, &coords);
            let (max_e, max_h, max_p, exceed) =
                summarize_near_field(&points, *exposure_limit_w_per_m2);
            Ok(MonitorOutput::NearFieldSlice {
                name: name.clone(),
                plane: plane_lc,
                offset_m: *offset_m,
                exposure_limit_w_per_m2: *exposure_limit_w_per_m2,
                points,
                max_e_v_per_m: max_e,
                max_h_a_per_m: max_h,
                max_power_density_w_per_m2: max_p,
                exceeding_exposure_count: exceed,
            })
        }
        FieldMonitor::NearFieldBox {
            name,
            center,
            size,
            resolution,
            exposure_limit_w_per_m2,
        } => {
            let res = solve_res.ok_or_else(|| {
                SolverError::InvalidConfig("missing driven solution for near-field box".into())
            })?;
            let nx = resolution[0].clamp(2, 17);
            let ny = resolution[1].clamp(2, 17);
            let nz = resolution[2].clamp(2, 17);
            let mut coords = Vec::with_capacity(nx * ny * nz);
            for iz in 0..nz {
                let fz = (iz as f64) / ((nz - 1) as f64) - 0.5;
                let z = center[2] + size[2].abs() * fz;
                for iy in 0..ny {
                    let fy = (iy as f64) / ((ny - 1) as f64) - 0.5;
                    let y = center[1] + size[1].abs() * fy;
                    for ix in 0..nx {
                        let fx = (ix as f64) / ((nx - 1) as f64) - 0.5;
                        let x = center[0] + size[0].abs() * fx;
                        coords.push([x, y, z]);
                    }
                }
            }
            let points = compute_near_field(soa, res, project, &coords);
            let (max_e, max_h, max_p, exceed) =
                summarize_near_field(&points, *exposure_limit_w_per_m2);
            Ok(MonitorOutput::NearFieldBox {
                name: name.clone(),
                center: *center,
                size: *size,
                resolution: [nx, ny, nz],
                exposure_limit_w_per_m2: *exposure_limit_w_per_m2,
                points,
                max_e_v_per_m: max_e,
                max_h_a_per_m: max_h,
                max_power_density_w_per_m2: max_p,
                exceeding_exposure_count: exceed,
            })
        }
        FieldMonitor::NearFieldPoint { name, position } => {
            let res = solve_res.ok_or_else(|| {
                SolverError::InvalidConfig("missing driven solution for point probe".into())
            })?;
            let pts = compute_near_field(soa, res, project, &[*position]);
            Ok(MonitorOutput::NearFieldPoint {
                name: name.clone(),
                position: *position,
                frequency_mhz: freq_mhz,
                point: pts.into_iter().next().unwrap(),
            })
        }
        FieldMonitor::FarFieldCut {
            name,
            cut_plane,
            fixed_angle_deg,
            step_deg,
        } => {
            let res = solve_res.ok_or_else(|| {
                SolverError::InvalidConfig("missing driven solution for far-field cut".into())
            })?;
            let step = step_deg.abs().clamp(1.0, 45.0);
            let is_az =
                cut_plane.eq_ignore_ascii_case("az") || cut_plane.eq_ignore_ascii_case("azimuth");
            let (theta, phi) = if is_az {
                let n = (360.0 / step).round() as usize;
                let p: Vec<f64> = (0..n).map(|i| (i as f64) * step).collect();
                (vec![*fixed_angle_deg], p)
            } else {
                let n = (180.0 / step).round() as usize;
                let t: Vec<f64> = (0..=n).map(|i| ((i as f64) * step).min(180.0)).collect();
                (t, vec![*fixed_angle_deg])
            };
            let grid = compute_far_field(soa, res, project, &theta, &phi);
            let samples: Vec<(f64, f64)> = grid
                .points
                .iter()
                .map(|p| {
                    let ang = if is_az { p.phi_deg } else { p.theta_deg };
                    (ang, p.gain_total_dbi)
                })
                .collect();
            let metrics = compute_polar_cut_metrics(&samples);
            Ok(MonitorOutput::FarFieldCut {
                name: name.clone(),
                cut_plane: if is_az { "az".into() } else { "el".into() },
                fixed_angle_deg: *fixed_angle_deg,
                grid,
                metrics,
            })
        }
        FieldMonitor::FarFieldSphere {
            name,
            theta_step_deg,
            phi_step_deg,
        } => {
            let res = solve_res.ok_or_else(|| {
                SolverError::InvalidConfig("missing driven solution for far-field sphere".into())
            })?;
            let ts = theta_step_deg.abs().clamp(2.0, 45.0);
            let ps = phi_step_deg.abs().clamp(2.0, 45.0);
            let nt = (180.0 / ts).round() as usize;
            let np = (360.0 / ps).round() as usize;
            let theta: Vec<f64> = (0..=nt).map(|i| ((i as f64) * ts).min(180.0)).collect();
            let phi: Vec<f64> = (0..np).map(|i| (i as f64) * ps).collect();
            let grid = compute_far_field(soa, res, project, &theta, &phi);
            Ok(MonitorOutput::FarFieldSphere {
                name: name.clone(),
                grid,
            })
        }
        FieldMonitor::RcsMonitor {
            name,
            cut_plane,
            fixed_angle_deg,
            step_deg,
            incident_theta_deg,
            incident_phi_deg,
        } => {
            // Build plane-wave scattering copy of project (replace active sources with unit E0=1 V/m plane wave)
            let mut scat_proj = project.clone();
            scat_proj.ports.clear();
            scat_proj.excitations = vec![Excitation::PlaneWave {
                theta_deg: *incident_theta_deg,
                phi_deg: *incident_phi_deg,
                eta_deg: 0.0,
                axial_ratio: 0.0,
            }];
            let scat_res = solve(&scat_proj, freq_mhz)?;
            let k = 2.0 * PI * freq_mhz * 1e6 / SPEED_OF_LIGHT;
            let ground = GroundContext::new(&project.ground, freq_mhz);
            let step = step_deg.abs().clamp(1.0, 45.0);
            let is_az =
                cut_plane.eq_ignore_ascii_case("az") || cut_plane.eq_ignore_ascii_case("azimuth");

            let angles_deg: Vec<f64> = if is_az {
                let n = (360.0 / step).round() as usize;
                (0..n).map(|i| (i as f64) * step).collect()
            } else {
                let n = (180.0 / step).round() as usize;
                (0..=n).map(|i| ((i as f64) * step).min(180.0)).collect()
            };

            let mut rcs_m2 = Vec::with_capacity(angles_deg.len());
            let mut rcs_dbsm = Vec::with_capacity(angles_deg.len());
            let mut peak_rcs_dbsm = f64::NEG_INFINITY;
            for &ang in &angles_deg {
                let (th, ph) = if is_az {
                    (*fixed_angle_deg, ang)
                } else {
                    (ang, *fixed_angle_deg)
                };
                let (e_th, e_ph) = eval_far_field_direction(
                    soa,
                    &scat_res.currents,
                    k,
                    &ground,
                    th.to_radians(),
                    ph.to_radians(),
                );
                // Bistatic RCS for unit incident plane wave (|E_inc| = 1 V/m): sigma = 4 * pi * |r * E_scat|^2
                let sigma = 4.0 * PI * (e_th.norm_sqr() + e_ph.norm_sqr());
                let dbsm = 10.0 * sigma.max(1e-12).log10();
                if dbsm > peak_rcs_dbsm {
                    peak_rcs_dbsm = dbsm;
                }
                rcs_m2.push(sigma);
                rcs_dbsm.push(dbsm);
            }

            Ok(MonitorOutput::Rcs {
                name: name.clone(),
                cut_plane: if is_az { "az".into() } else { "el".into() },
                fixed_angle_deg: *fixed_angle_deg,
                incident_theta_deg: *incident_theta_deg,
                incident_phi_deg: *incident_phi_deg,
                angles_deg,
                rcs_m2,
                rcs_dbsm,
                peak_rcs_dbsm,
            })
        }
        FieldMonitor::CurrentMonitor {
            name,
            tag,
            seg_start,
            seg_end,
        } => {
            let res = solve_res.ok_or_else(|| {
                SolverError::InvalidConfig("missing driven solution for current monitor".into())
            })?;
            let mut segments = Vec::new();
            let mut max_i = 0.0_f64;
            for (idx, &cur) in res.currents.iter().enumerate() {
                if *tag != 0 && soa.tag[idx] != *tag {
                    continue;
                }
                let s = soa.seg_in_tag[idx];
                if *seg_start > 0 {
                    let end = if *seg_end == 0 { *seg_start } else { *seg_end };
                    if s < *seg_start || s > end {
                        continue;
                    }
                }
                let mag = cur.norm();
                if mag > max_i {
                    max_i = mag;
                }
                segments.push(CurrentMonitorSample {
                    segment_index: idx,
                    tag: soa.tag[idx],
                    seg_in_tag: s,
                    position: [soa.xc[idx], soa.yc[idx], soa.zc[idx]],
                    current: cur,
                    magnitude_amps: mag,
                    phase_deg: cur.arg().to_degrees(),
                });
            }
            Ok(MonitorOutput::Current {
                name: name.clone(),
                tag: *tag,
                segments,
                max_current_amps: max_i,
            })
        }
    }
}

/// Exports any [`MonitorOutput`] to a standard CSV table.
pub fn export_monitor_csv(output: &MonitorOutput) -> String {
    match output {
        MonitorOutput::NearFieldSlice { points, .. }
        | MonitorOutput::NearFieldBox { points, .. } => {
            let rows: Vec<_> = points
                .iter()
                .map(|p| {
                    (
                        p.position[0],
                        p.position[1],
                        p.position[2],
                        p.e_mag_v_per_m,
                        p.h_mag_a_per_m,
                    )
                })
                .collect();
            export_near_field_csv(&rows)
        }
        MonitorOutput::NearFieldPoint { point, .. } => export_near_field_csv(&[(
            point.position[0],
            point.position[1],
            point.position[2],
            point.e_mag_v_per_m,
            point.h_mag_a_per_m,
        )]),
        MonitorOutput::FarFieldCut { grid, .. } | MonitorOutput::FarFieldSphere { grid, .. } => {
            let rows: Vec<_> = grid
                .points
                .iter()
                .map(|p| {
                    (
                        p.theta_deg,
                        p.phi_deg,
                        p.gain_total_dbi,
                        p.gain_theta_dbi,
                        p.gain_phi_dbi,
                    )
                })
                .collect();
            export_far_field_csv(&rows)
        }
        MonitorOutput::Rcs {
            angles_deg,
            rcs_m2,
            rcs_dbsm,
            ..
        } => {
            let mut out = String::from("angle_deg,rcs_m2,rcs_dbsm\n");
            for ((&a, &s), &db) in angles_deg.iter().zip(rcs_m2.iter()).zip(rcs_dbsm.iter()) {
                out.push_str(&format!("{a:.3},{s:.8e},{db:.4}\n"));
            }
            out
        }
        MonitorOutput::Current { segments, .. } => {
            let rows: Vec<_> = segments
                .iter()
                .map(|s| (s.segment_index, s.tag, s.seg_in_tag, s.current))
                .collect();
            export_currents_csv(&rows)
        }
    }
}

fn summarize_near_field(points: &[NearFieldPoint], limit_w_per_m2: f64) -> (f64, f64, f64, usize) {
    let mut max_e = 0.0_f64;
    let mut max_h = 0.0_f64;
    let mut max_p = 0.0_f64;
    let mut exceed = 0usize;
    for p in points {
        if p.e_mag_v_per_m > max_e {
            max_e = p.e_mag_v_per_m;
        }
        if p.h_mag_a_per_m > max_h {
            max_h = p.h_mag_a_per_m;
        }
        if p.power_density_w_per_m2 > max_p {
            max_p = p.power_density_w_per_m2;
        }
        if p.power_density_w_per_m2 >= limit_w_per_m2 {
            exceed += 1;
        }
    }
    (max_e, max_h, max_p, exceed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rednec_core::{build_template, AntennaTemplate};

    #[test]
    fn evaluates_all_seven_field_monitor_types_and_exports_csv() {
        let mut proj = build_template(AntennaTemplate::HalfWaveDipole, 300.0);
        proj.field_monitors = vec![
            FieldMonitor::NearFieldSlice {
                name: "XZ Slice".into(),
                plane: "xz".into(),
                offset_m: 0.0,
                span_m: 1.0,
                resolution: 5,
                exposure_limit_w_per_m2: 10.0,
            },
            FieldMonitor::NearFieldBox {
                name: "3D Box".into(),
                center: [0.0, 0.0, 0.0],
                size: [0.6, 0.6, 0.6],
                resolution: [3, 3, 3],
                exposure_limit_w_per_m2: 10.0,
            },
            FieldMonitor::NearFieldPoint {
                name: "Probe 1m".into(),
                position: [1.0, 0.0, 0.0],
            },
            FieldMonitor::FarFieldCut {
                name: "Elev Cut".into(),
                cut_plane: "el".into(),
                fixed_angle_deg: 0.0,
                step_deg: 10.0,
            },
            FieldMonitor::FarFieldSphere {
                name: "3D Sphere".into(),
                theta_step_deg: 30.0,
                phi_step_deg: 60.0,
            },
            FieldMonitor::RcsMonitor {
                name: "Bistatic RCS".into(),
                cut_plane: "el".into(),
                fixed_angle_deg: 0.0,
                step_deg: 15.0,
                incident_theta_deg: 90.0,
                incident_phi_deg: 0.0,
            },
            FieldMonitor::CurrentMonitor {
                name: "Dipole Current".into(),
                tag: 1,
                seg_start: 0,
                seg_end: 0,
            },
        ];

        let outputs = evaluate_all_monitors(&proj, 300.0).unwrap();
        assert_eq!(outputs.len(), 7);
        for out in &outputs {
            let csv = export_monitor_csv(out);
            assert!(csv.lines().count() >= 2);
        }
        if let MonitorOutput::Rcs { peak_rcs_dbsm, .. } = &outputs[5] {
            assert!(peak_rcs_dbsm.is_finite());
        } else {
            panic!("expected RCS output");
        }
        if let MonitorOutput::Current {
            segments,
            max_current_amps,
            ..
        } = &outputs[6]
        {
            assert_eq!(segments.len(), 21);
            assert!(*max_current_amps > 0.0);
        } else {
            panic!("expected Current output");
        }
    }
}
