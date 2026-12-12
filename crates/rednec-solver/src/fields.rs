//! Far-field radiation patterns, polar cut metrics, near-field E/H grids, and frequency sweeps.

use std::f64::consts::PI;

use num_complex::Complex64;
use rayon::prelude::*;
use rednec_core::{
    reflection_coeff, return_loss_db, swr_from_gamma, Project, SegmentSoA, SweepExportRow, Vec3,
    SPEED_OF_LIGHT,
};
use serde::{Deserialize, Serialize};

use crate::error::SolverError;
use crate::ground::{mirror_z, GroundContext};
use crate::loads::compute_segment_loads;
use crate::mom::{solve, SolveResult, ETA0};

/// Far-field sample at a single `(theta_deg, phi_deg)` direction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FarFieldPoint {
    pub theta_deg: f64,
    pub phi_deg: f64,
    pub e_theta: Complex64,
    pub e_phi: Complex64,
    pub gain_total_dbi: f64,
    pub gain_theta_dbi: f64,
    pub gain_phi_dbi: f64,
    pub gain_rhcp_dbi: f64,
    pub gain_lhcp_dbi: f64,
    pub axial_ratio_db: f64,
}

/// 2D angular far-field grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FarFieldGrid {
    pub frequency_mhz: f64,
    pub theta_deg: Vec<f64>,
    pub phi_deg: Vec<f64>,
    /// Row-major `[theta_idx * phi_deg.len() + phi_idx]`.
    pub points: Vec<FarFieldPoint>,
    pub peak_gain_dbi: f64,
    pub peak_theta_deg: f64,
    pub peak_phi_deg: f64,
    pub radiated_power_watts: f64,
    pub radiation_efficiency: f64,
}

/// Standard antenna metrics computed along a 1D polar cut.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolarCutMetrics {
    pub peak_gain_dbi: f64,
    pub peak_angle_deg: f64,
    pub hpbw_deg: Option<f64>,
    pub front_to_back_db: Option<f64>,
    pub front_to_rear_db: Option<f64>,
    pub sidelobe_level_db: Option<f64>,
}

/// Near-field E and H complex vectors at a single 3D point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NearFieldPoint {
    pub position: [f64; 3],
    pub e_field: [Complex64; 3],
    pub h_field: [Complex64; 3],
    pub e_mag_v_per_m: f64,
    pub h_mag_a_per_m: f64,
    pub power_density_w_per_m2: f64,
}

/// Single-frequency point inside a frequency sweep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepPoint {
    pub frequency_mhz: f64,
    pub feedpoint_impedance: Complex64,
    pub gamma: Complex64,
    pub swr: f64,
    pub return_loss_db: f64,
    pub radiation_efficiency: f64,
    pub peak_gain_dbi: f64,
    pub linear_residual: f64,
}

/// Multi-frequency sweep result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepResult {
    pub z0_ohm: f64,
    pub points: Vec<SweepPoint>,
}

/// Single sample point inside an unlocked-parameter sweep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParameterSweepPoint {
    pub param_value: f64,
    pub frequency_mhz: f64,
    pub feedpoint_impedance: Complex64,
    pub gamma: Complex64,
    pub swr: f64,
    pub return_loss_db: f64,
    pub radiation_efficiency: f64,
    pub peak_gain_dbi: f64,
    pub linear_residual: f64,
}

/// Result of sweeping an unlocked `Parameter` variable over `[start, end]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParameterSweepResult {
    pub param_name: String,
    pub frequency_mhz: f64,
    pub z0_ohm: f64,
    pub points: Vec<ParameterSweepPoint>,
}

impl SweepResult {
    pub fn to_export_rows(&self) -> Vec<SweepExportRow> {
        self.points
            .iter()
            .map(|p| SweepExportRow {
                frequency_mhz: p.frequency_mhz,
                r_ohm: p.feedpoint_impedance.re,
                x_ohm: p.feedpoint_impedance.im,
                swr: p.swr,
                return_loss_db: p.return_loss_db,
                s11_re: p.gamma.re,
                s11_im: p.gamma.im,
                efficiency: p.radiation_efficiency,
                peak_gain_dbi: p.peak_gain_dbi,
            })
            .collect()
    }
}

/// Evaluates far-field `(E_theta, E_phi)` (at 1 m reference `r * E(r) * exp(j*k*r)`) in direction `(theta, phi)`.
pub fn eval_far_field_direction(
    soa: &SegmentSoA,
    currents: &[Complex64],
    k: f64,
    ground: &GroundContext,
    theta_rad: f64,
    phi_rad: f64,
) -> (Complex64, Complex64) {
    if !ground.is_free_space() && theta_rad > 0.5 * PI + 1e-6 {
        return (Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0));
    }

    let (st, ct) = theta_rad.sin_cos();
    let (sp, cp) = phi_rad.sin_cos();
    let r_hat = Vec3::new(st * cp, st * sp, ct);
    let theta_hat = Vec3::new(ct * cp, ct * sp, -st);
    let phi_hat = Vec3::new(-sp, cp, 0.0);

    let mut n_theta = Complex64::new(0.0, 0.0);
    let mut n_phi = Complex64::new(0.0, 0.0);

    // Far-field reflection coefficients if ground is present
    let has_ground = !ground.is_free_space();
    let (rv_far, rh_far) = if has_ground {
        let obs_far = r_hat.scale(1e4);
        ground.image_reflection(obs_far, Vec3::new(0.0, 0.0, 1.0))
    } else {
        (Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0))
    };

    for (i, &cur) in currents.iter().enumerate() {
        let c_i = soa.center(i);
        let u_i = soa.dir(i);
        let dl_i = soa.length[i];
        let il = cur * dl_i;

        let phase = k * r_hat.dot(c_i);
        let (s, c) = phase.sin_cos();
        let exp_p = Complex64::new(c, s);
        n_theta += il * u_i.dot(theta_hat) * exp_p;
        n_phi += il * u_i.dot(phi_hat) * exp_p;

        if has_ground {
            let c_img = mirror_z(c_i);
            let phase_img = k * r_hat.dot(c_img);
            let (si, ci) = phase_img.sin_cos();
            let exp_img = Complex64::new(ci, si);
            // Image current vector: horizontal components scaled by R_h, vertical by R_v
            let u_xy_theta = u_i.x * theta_hat.x + u_i.y * theta_hat.y;
            let u_z_theta = u_i.z * theta_hat.z;
            let u_xy_phi = u_i.x * phi_hat.x + u_i.y * phi_hat.y;
            n_theta += il * (rh_far * u_xy_theta + rv_far * u_z_theta) * exp_img;
            n_phi += il * (rh_far * u_xy_phi) * exp_img;
        }
    }

    let coeff = Complex64::new(0.0, -k * ETA0 / (4.0 * PI));
    (coeff * n_theta, coeff * n_phi)
}

/// Computes a full 2D far-field radiation pattern grid in parallel using `rayon`.
pub fn compute_far_field(
    soa: &SegmentSoA,
    solve_res: &SolveResult,
    project: &Project,
    theta_deg: &[f64],
    phi_deg: &[f64],
) -> FarFieldGrid {
    let freq_mhz = solve_res.frequency_mhz;
    let k = 2.0 * PI * freq_mhz * 1e6 / SPEED_OF_LIGHT;
    let ground = GroundContext::new(&project.ground, freq_mhz);

    // Compute ohmic loss power from LD cards
    let seg_loads = compute_segment_loads(soa, &project.loads, freq_mhz);
    let mut loss_power = 0.0;
    for (i, (&cur, &zl)) in solve_res.currents.iter().zip(seg_loads.iter()).enumerate() {
        let _ = i;
        loss_power += 0.5 * cur.norm_sqr() * zl.re.max(0.0);
    }

    let p_in = solve_res.input_power_watts.max(1e-18);
    let p_rad = (p_in - loss_power).max(1e-18);
    let efficiency = (p_rad / p_in).clamp(0.0, 1.0);

    let n_phi = phi_deg.len();
    let coords: Vec<(f64, f64)> = theta_deg
        .iter()
        .flat_map(|&t| phi_deg.iter().map(move |&p| (t, p)))
        .collect();

    let inv_sqrt2 = std::f64::consts::FRAC_1_SQRT_2;
    let j = Complex64::new(0.0, 1.0);

    let points: Vec<FarFieldPoint> = coords
        .par_iter()
        .map(|&(t_deg, p_deg)| {
            let (e_th, e_ph) = eval_far_field_direction(
                soa,
                &solve_res.currents,
                k,
                &ground,
                t_deg.to_radians(),
                p_deg.to_radians(),
            );
            let u_th = e_th.norm_sqr() / (2.0 * ETA0);
            let u_ph = e_ph.norm_sqr() / (2.0 * ETA0);
            let u_tot = u_th + u_ph;

            let e_rhcp = (e_th + j * e_ph) * inv_sqrt2;
            let e_lhcp = (e_th - j * e_ph) * inv_sqrt2;
            let u_rhcp = e_rhcp.norm_sqr() / (2.0 * ETA0);
            let u_lhcp = e_lhcp.norm_sqr() / (2.0 * ETA0);

            let to_dbi = |u: f64| -> f64 {
                let g = (4.0 * PI * u / p_in).max(1e-12);
                10.0 * g.log10()
            };

            let r_mag = e_rhcp.norm();
            let l_mag = e_lhcp.norm();
            let ar = if (r_mag - l_mag).abs() < 1e-15 {
                1e6
            } else {
                ((r_mag + l_mag) / (r_mag - l_mag).abs()).clamp(1.0, 1e6)
            };

            FarFieldPoint {
                theta_deg: t_deg,
                phi_deg: p_deg,
                e_theta: e_th,
                e_phi: e_ph,
                gain_total_dbi: to_dbi(u_tot),
                gain_theta_dbi: to_dbi(u_th),
                gain_phi_dbi: to_dbi(u_ph),
                gain_rhcp_dbi: to_dbi(u_rhcp),
                gain_lhcp_dbi: to_dbi(u_lhcp),
                axial_ratio_db: 20.0 * ar.log10(),
            }
        })
        .collect();

    let mut peak_gain_dbi = f64::NEG_INFINITY;
    let mut peak_theta_deg = 0.0;
    let mut peak_phi_deg = 0.0;
    for pt in &points {
        if pt.gain_total_dbi > peak_gain_dbi {
            peak_gain_dbi = pt.gain_total_dbi;
            peak_theta_deg = pt.theta_deg;
            peak_phi_deg = pt.phi_deg;
        }
    }
    let _ = n_phi;

    FarFieldGrid {
        frequency_mhz: freq_mhz,
        theta_deg: theta_deg.to_vec(),
        phi_deg: phi_deg.to_vec(),
        points,
        peak_gain_dbi,
        peak_theta_deg,
        peak_phi_deg,
        radiated_power_watts: p_rad,
        radiation_efficiency: efficiency,
    }
}

/// Computes Peak Gain, -3 dB HPBW, F/B, F/R, and SLL on a 1D polar cut `(angle_deg, gain_dbi)`.
pub fn compute_polar_cut_metrics(samples: &[(f64, f64)]) -> PolarCutMetrics {
    if samples.is_empty() {
        return PolarCutMetrics {
            peak_gain_dbi: f64::NEG_INFINITY,
            peak_angle_deg: 0.0,
            hpbw_deg: None,
            front_to_back_db: None,
            front_to_rear_db: None,
            sidelobe_level_db: None,
        };
    }
    let (peak_idx, &(peak_angle_deg, peak_gain_dbi)) = samples
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.1.total_cmp(&b.1))
        .unwrap();

    let threshold = peak_gain_dbi - 3.0;
    let n = samples.len();

    // Walk left and right from peak to find -3 dB crossings
    let mut left_deg = None;
    for step in 1..n {
        let idx = (peak_idx + n - step) % n;
        if samples[idx].1 <= threshold {
            let prev = (idx + 1) % n;
            let g0 = samples[prev].1;
            let g1 = samples[idx].1;
            let frac = if (g0 - g1).abs() > 1e-12 {
                ((g0 - threshold) / (g0 - g1)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let d_ang = angular_diff_deg(samples[idx].0, samples[prev].0).abs();
            left_deg = Some(angular_diff_deg(samples[prev].0, peak_angle_deg).abs() + frac * d_ang);
            break;
        }
    }
    let mut right_deg = None;
    for step in 1..n {
        let idx = (peak_idx + step) % n;
        if samples[idx].1 <= threshold {
            let prev = (idx + n - 1) % n;
            let g0 = samples[prev].1;
            let g1 = samples[idx].1;
            let frac = if (g0 - g1).abs() > 1e-12 {
                ((g0 - threshold) / (g0 - g1)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let d_ang = angular_diff_deg(samples[idx].0, samples[prev].0).abs();
            right_deg =
                Some(angular_diff_deg(samples[prev].0, peak_angle_deg).abs() + frac * d_ang);
            break;
        }
    }
    let hpbw_deg = match (left_deg, right_deg) {
        (Some(l), Some(r)) => Some(l + r),
        _ => None,
    };

    // Front-to-Back (180 deg opposite peak) and Front-to-Rear (rear 180 deg hemisphere)
    let back_target = (peak_angle_deg + 180.0).rem_euclid(360.0);
    let back_gain = samples
        .iter()
        .min_by(|a, b| {
            angular_diff_deg(a.0, back_target)
                .abs()
                .total_cmp(&angular_diff_deg(b.0, back_target).abs())
        })
        .map(|s| s.1);
    let front_to_back_db = back_gain.map(|bg| peak_gain_dbi - bg);

    let rear_max = samples
        .iter()
        .filter(|&&(ang, _)| angular_diff_deg(ang, peak_angle_deg).abs() >= 90.0)
        .map(|&(_, g)| g)
        .fold(f64::NEG_INFINITY, f64::max);
    let front_to_rear_db = if rear_max.is_finite() {
        Some(peak_gain_dbi - rear_max)
    } else {
        None
    };

    // Sidelobe level: highest local maximum outside main lobe (|ang - peak| > hpbw)
    let main_half = hpbw_deg.unwrap_or(60.0);
    let mut max_sll = f64::NEG_INFINITY;
    for i in 0..n {
        let prev = samples[(i + n - 1) % n].1;
        let cur = samples[i].1;
        let next = samples[(i + 1) % n].1;
        if cur >= prev
            && cur >= next
            && angular_diff_deg(samples[i].0, peak_angle_deg).abs() > main_half
            && cur > max_sll
        {
            max_sll = cur;
        }
    }
    let sidelobe_level_db = if max_sll.is_finite() {
        Some(peak_gain_dbi - max_sll)
    } else {
        None
    };

    PolarCutMetrics {
        peak_gain_dbi,
        peak_angle_deg,
        hpbw_deg,
        front_to_back_db,
        front_to_rear_db,
        sidelobe_level_db,
    }
}

#[inline]
fn angular_diff_deg(a: f64, b: f64) -> f64 {
    let mut d = (a - b) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d < -180.0 {
        d += 360.0;
    }
    d
}

/// Evaluates near-field E (V/m) and H (A/m) vectors at a list of 3D observation points in parallel.
pub fn compute_near_field(
    soa: &SegmentSoA,
    solve_res: &SolveResult,
    project: &Project,
    points: &[[f64; 3]],
) -> Vec<NearFieldPoint> {
    let freq_mhz = solve_res.frequency_mhz;
    let k = 2.0 * PI * freq_mhz * 1e6 / SPEED_OF_LIGHT;
    let ground = GroundContext::new(&project.ground, freq_mhz);
    let has_ground = !ground.is_free_space();
    let j = Complex64::new(0.0, 1.0);

    points
        .par_iter()
        .map(|&pos| {
            let obs = Vec3::new(pos[0], pos[1], pos[2]);
            let mut e_vec = [Complex64::new(0.0, 0.0); 3];
            let mut h_vec = [Complex64::new(0.0, 0.0); 3];

            for (i, &cur) in solve_res.currents.iter().enumerate() {
                let c_i = soa.center(i);
                let u_i = soa.dir(i);
                let dl_i = soa.length[i];
                let il = cur * dl_i;
                accumulate_dipole_near_field(obs, c_i, u_i, il, k, j, &mut e_vec, &mut h_vec);

                if has_ground {
                    let c_img = mirror_z(c_i);
                    let (rv, rh) = ground.image_reflection(obs, c_i);
                    let il_x = il * u_i.x * rh;
                    let il_y = il * u_i.y * rh;
                    let il_z = il * u_i.z * rv;
                    accumulate_dipole_near_field_components(
                        obs,
                        c_img,
                        [il_x, il_y, il_z],
                        k,
                        j,
                        &mut e_vec,
                        &mut h_vec,
                    );
                }
            }

            let e_mag = (e_vec[0].norm_sqr() + e_vec[1].norm_sqr() + e_vec[2].norm_sqr()).sqrt();
            let h_mag = (h_vec[0].norm_sqr() + h_vec[1].norm_sqr() + h_vec[2].norm_sqr()).sqrt();
            // Time-averaged Poynting vector magnitude |0.5 * Re(E x H*)|
            let sx = 0.5 * (e_vec[1] * h_vec[2].conj() - e_vec[2] * h_vec[1].conj()).re;
            let sy = 0.5 * (e_vec[2] * h_vec[0].conj() - e_vec[0] * h_vec[2].conj()).re;
            let sz = 0.5 * (e_vec[0] * h_vec[1].conj() - e_vec[1] * h_vec[0].conj()).re;
            let pwr_density = (sx * sx + sy * sy + sz * sz).sqrt();

            NearFieldPoint {
                position: pos,
                e_field: e_vec,
                h_field: h_vec,
                e_mag_v_per_m: e_mag,
                h_mag_a_per_m: h_mag,
                power_density_w_per_m2: pwr_density,
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn accumulate_dipole_near_field(
    obs: Vec3,
    src: Vec3,
    u: Vec3,
    il: Complex64,
    k: f64,
    j: Complex64,
    e_vec: &mut [Complex64; 3],
    h_vec: &mut [Complex64; 3],
) {
    accumulate_dipole_near_field_components(
        obs,
        src,
        [il * u.x, il * u.y, il * u.z],
        k,
        j,
        e_vec,
        h_vec,
    );
}

#[inline]
fn accumulate_dipole_near_field_components(
    obs: Vec3,
    src: Vec3,
    p: [Complex64; 3],
    k: f64,
    j: Complex64,
    e_vec: &mut [Complex64; 3],
    h_vec: &mut [Complex64; 3],
) {
    let r_vec = obs - src;
    let r = r_vec.norm().max(1e-4);
    let rh = r_vec.scale(1.0 / r);
    let kr = k * r;
    let (s, c) = kr.sin_cos();
    let exp_m = Complex64::new(c, -s);
    let inv_r = 1.0 / r;
    let inv_kr = 1.0 / kr;
    let inv_kr2 = inv_kr * inv_kr;
    let inv_kr3 = inv_kr2 * inv_kr;

    // H = (k^2 / (4*pi)) * (p x r_hat) * (j/(kr) + 1/(kr)^2) * exp(-j*kr)
    let h_factor = (k * k / (4.0 * PI)) * exp_m * (j * inv_kr + inv_kr2);
    let cx = p[1] * rh.z - p[2] * rh.y;
    let cy = p[2] * rh.x - p[0] * rh.z;
    let cz = p[0] * rh.y - p[1] * rh.x;
    h_vec[0] += h_factor * cx;
    h_vec[1] += h_factor * cy;
    h_vec[2] += h_factor * cz;

    // E = (-j * eta0 * k^2 / (4*pi)) * exp(-j*kr) * [(1/kr - j/kr^2 - 1/kr^3)*p + (-1/kr + 3j/kr^2 + 3/kr^3)*(p.r_hat)*r_hat]
    let p_dot_r = p[0] * rh.x + p[1] * rh.y + p[2] * rh.z;
    let e_coeff = -j * ETA0 * k * k / (4.0 * PI) * exp_m;
    let t1 = inv_kr - j * inv_kr2 - inv_kr3;
    let t2 = -inv_kr + 3.0 * j * inv_kr2 + 3.0 * inv_kr3;
    let _ = inv_r;
    e_vec[0] += e_coeff * (t1 * p[0] + t2 * p_dot_r * rh.x);
    e_vec[1] += e_coeff * (t1 * p[1] + t2 * p_dot_r * rh.y);
    e_vec[2] += e_coeff * (t1 * p[2] + t2 * p_dot_r * rh.z);
}

/// Runs a multi-frequency sweep across `project.frequency` in parallel using `rayon`.
pub fn run_frequency_sweep(project: &Project, z0_ohm: f64) -> Result<SweepResult, SolverError> {
    let freqs = project.frequency.frequencies_mhz();
    let theta_coarse: Vec<f64> = (0..=18).map(|i| (i * 10) as f64).collect();
    let phi_coarse: Vec<f64> = (0..18).map(|i| (i * 20) as f64).collect();

    let points: Result<Vec<SweepPoint>, SolverError> = freqs
        .par_iter()
        .map(|&freq_mhz| {
            let soa = project.compile_segments(freq_mhz)?;
            let res = solve(project, freq_mhz)?;
            let ff = compute_far_field(&soa, &res, project, &theta_coarse, &phi_coarse);
            let z_in = res
                .feedpoints
                .first()
                .map(|fp| fp.impedance)
                .unwrap_or_else(|| Complex64::new(0.0, 0.0));
            let gamma = reflection_coeff(z_in, z0_ohm);
            Ok(SweepPoint {
                frequency_mhz: freq_mhz,
                feedpoint_impedance: z_in,
                gamma,
                swr: swr_from_gamma(gamma),
                return_loss_db: return_loss_db(gamma),
                radiation_efficiency: ff.radiation_efficiency,
                peak_gain_dbi: ff.peak_gain_dbi,
                linear_residual: res.linear_residual,
            })
        })
        .collect();

    Ok(SweepResult {
        z0_ohm,
        points: points?,
    })
}

/// Sweeps an unlocked `Parameter` variable across `[start, end]` in parallel using `rayon`.
pub fn run_parameter_sweep(
    project: &Project,
    param_name: &str,
    start: f64,
    end: f64,
    count: usize,
    freq_mhz: f64,
    z0_ohm: f64,
) -> Result<ParameterSweepResult, SolverError> {
    let Some(var) = project.parameters.get(param_name) else {
        return Err(SolverError::InvalidConfig(format!(
            "unknown parameter '{param_name}'"
        )));
    };
    let Some((_, min_v, max_v)) = var.as_unlocked_parameter() else {
        return Err(SolverError::InvalidConfig(format!(
            "variable '{param_name}' is locked or not an adjustable parameter"
        )));
    };
    if freq_mhz <= 0.0 || !freq_mhz.is_finite() {
        return Err(SolverError::InvalidFrequency(freq_mhz));
    }
    let n = count.max(2);
    let s = start.clamp(min_v, max_v);
    let e = end.clamp(min_v, max_v);
    let values: Vec<f64> = (0..n)
        .map(|i| s + (e - s) * (i as f64) / ((n - 1) as f64))
        .collect();

    let theta_coarse: Vec<f64> = (0..=18).map(|i| (i * 10) as f64).collect();
    let phi_coarse: Vec<f64> = (0..18).map(|i| (i * 20) as f64).collect();

    let points: Result<Vec<ParameterSweepPoint>, SolverError> = values
        .par_iter()
        .map(|&val| {
            let mut proj = project.clone();
            if let Some(p) = proj.parameters.get_mut(param_name) {
                p.set_numeric_value(val);
            }
            let soa = proj.compile_segments(freq_mhz)?;
            let res = solve(&proj, freq_mhz)?;
            let ff = compute_far_field(&soa, &res, &proj, &theta_coarse, &phi_coarse);
            let z_in = res
                .feedpoints
                .first()
                .map(|fp| fp.impedance)
                .unwrap_or_else(|| Complex64::new(0.0, 0.0));
            let gamma = reflection_coeff(z_in, z0_ohm);
            Ok(ParameterSweepPoint {
                param_value: val,
                frequency_mhz: freq_mhz,
                feedpoint_impedance: z_in,
                gamma,
                swr: swr_from_gamma(gamma),
                return_loss_db: return_loss_db(gamma),
                radiation_efficiency: ff.radiation_efficiency,
                peak_gain_dbi: ff.peak_gain_dbi,
                linear_residual: res.linear_residual,
            })
        })
        .collect();

    Ok(ParameterSweepResult {
        param_name: param_name.to_string(),
        frequency_mhz: freq_mhz,
        z0_ohm,
        points: points?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rednec_core::{Excitation, ExprValue, ExprVec3, FrequencySpec, GeometryCommand};

    #[test]
    fn half_wave_dipole_far_field_gain_and_hpbw_match_theory() {
        let mut proj = Project {
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 5.0,
                count: 3,
                multiplicative: false,
            },
            ..Project::default()
        };
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 31,
            start: ExprVec3::new(0.0, 0.0, "-0.25 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 16,
            voltage: Complex64::new(1.0, 0.0),
        });

        let soa = proj.compile_segments(300.0).unwrap();
        let res = solve(&proj, 300.0).unwrap();
        let theta: Vec<f64> = (0..=180).step_by(2).map(|t| t as f64).collect();
        let phi = vec![0.0];
        let ff = compute_far_field(&soa, &res, &proj, &theta, &phi);

        // Textbook half-wave dipole peak gain is 2.15 dBi at theta = 90 deg
        assert!(
            (ff.peak_gain_dbi - 2.15).abs() < 0.25,
            "expected gain ~2.15 dBi, got {:.3} dBi",
            ff.peak_gain_dbi
        );
        assert!((ff.peak_theta_deg - 90.0).abs() <= 2.0);

        // Check elevation cut HPBW (~78 deg for half-wave dipole)
        let cut: Vec<(f64, f64)> = ff
            .points
            .iter()
            .map(|p| (p.theta_deg, p.gain_total_dbi))
            .collect();
        let metrics = compute_polar_cut_metrics(&cut);
        let hpbw = metrics.hpbw_deg.expect("hpbw should be computed");
        assert!(
            (hpbw - 78.0).abs() < 6.0,
            "expected HPBW ~78 deg, got {hpbw:.2} deg"
        );

        // Near-field 1/r falloff check
        let nf = compute_near_field(&soa, &res, &proj, &[[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
        assert!(nf[0].e_mag_v_per_m > nf[1].e_mag_v_per_m);
        assert!(nf[0].h_mag_a_per_m > nf[1].h_mag_a_per_m);

        // Frequency sweep check
        let sweep = run_frequency_sweep(&proj, 50.0).unwrap();
        assert_eq!(sweep.points.len(), 3);
        assert!(sweep.points[0].swr > 1.0 && sweep.points[0].swr < 4.0);
    }
}
