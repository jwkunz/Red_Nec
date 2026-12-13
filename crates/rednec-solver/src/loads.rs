//! Lumped/distributed wire loads (`LD`), transmission lines (`TL`), and 2-port networks (`NT`).

use std::collections::HashMap;
use std::f64::consts::PI;

use num_complex::Complex64;
use rednec_core::{
    resolve_conductor_material, ConductorAssignment, ConductorMaterial, Load, SegmentSoA,
    TransmissionLine, TwoPortNetwork, SPEED_OF_LIGHT,
};

use crate::error::SolverError;
use crate::linalg::DenseMatrix;
use crate::mom::{RooftopBasis, MU0};

/// Computes per-segment series load impedances (Ohms) from all `LD` cards at `freq_mhz`.
pub fn compute_segment_loads(soa: &SegmentSoA, loads: &[Load], freq_mhz: f64) -> Vec<Complex64> {
    let n = soa.len();
    let mut z_load = vec![Complex64::new(0.0, 0.0); n];
    let omega = 2.0 * PI * freq_mhz * 1e6;

    for load in loads {
        let (tag, seg_start, seg_end) = match load {
            Load::SeriesRlc {
                tag,
                seg_start,
                seg_end,
                ..
            }
            | Load::ParallelRlc {
                tag,
                seg_start,
                seg_end,
                ..
            }
            | Load::FixedImpedance {
                tag,
                seg_start,
                seg_end,
                ..
            }
            | Load::Conductivity {
                tag,
                seg_start,
                seg_end,
                ..
            } => (*tag, *seg_start, *seg_end),
        };

        for (idx, zl) in z_load.iter_mut().enumerate() {
            if !segment_matches_load(soa, idx, tag, seg_start, seg_end) {
                continue;
            }
            let z = match load {
                Load::SeriesRlc {
                    r_ohm,
                    l_henry,
                    c_farad,
                    ..
                } => {
                    let mut x = omega * l_henry;
                    if *c_farad > 0.0 {
                        x -= 1.0 / (omega * c_farad);
                    }
                    Complex64::new(*r_ohm, x)
                }
                Load::ParallelRlc {
                    r_ohm,
                    l_henry,
                    c_farad,
                    ..
                } => {
                    let g = if *r_ohm > 0.0 { 1.0 / r_ohm } else { 0.0 };
                    let b_l = if *l_henry > 0.0 {
                        -1.0 / (omega * l_henry)
                    } else {
                        0.0
                    };
                    let b_c = omega * c_farad;
                    let y = Complex64::new(g, b_l + b_c);
                    if y.norm_sqr() > 1e-30 {
                        Complex64::new(1.0, 0.0) / y
                    } else {
                        Complex64::new(0.0, 0.0)
                    }
                }
                Load::FixedImpedance { z_ohm, .. } => *z_ohm,
                Load::Conductivity { sigma_s_per_m, .. } => {
                    skin_effect_impedance(soa.length[idx], soa.radius[idx], omega, *sigma_s_per_m)
                }
            };
            *zl += z;
        }
    }

    z_load
}

/// Computes per-segment series impedances from named [`ConductorAssignment`] entries
/// (standard metal presets, roughness, plating, Litz strands, and sheet resistance).
pub fn compute_conductor_loads(
    soa: &SegmentSoA,
    assignments: &[ConductorAssignment],
    custom_conductors: &[ConductorMaterial],
    freq_mhz: f64,
) -> Vec<Complex64> {
    let n = soa.len();
    let mut z_cond = vec![Complex64::new(0.0, 0.0); n];
    if assignments.is_empty() {
        return z_cond;
    }
    for asn in assignments {
        let Some(mat) = resolve_conductor_material(&asn.material_name, custom_conductors) else {
            continue;
        };
        for (idx, zc) in z_cond.iter_mut().enumerate() {
            if !segment_matches_load(soa, idx, asn.tag, asn.seg_start, asn.seg_end) {
                continue;
            }
            *zc += mat.wire_segment_impedance(soa.length[idx], soa.radius[idx], freq_mhz);
        }
    }
    z_cond
}

/// Computes finite-conductivity wire segment surface impedance using skin-depth transition.
pub fn skin_effect_impedance(length: f64, radius: f64, omega: f64, sigma: f64) -> Complex64 {
    if sigma <= 0.0 || radius <= 0.0 || length <= 0.0 {
        return Complex64::new(0.0, 0.0);
    }
    let r_dc = length / (PI * radius * radius * sigma);
    let rs_ac = (omega * MU0 / (2.0 * sigma)).sqrt();
    let r_ac = length * rs_ac / (2.0 * PI * radius);
    // Smooth transition between DC (radius << delta) and high-frequency skin effect (radius >> delta)
    let r_eff = (r_dc * r_dc + r_ac * r_ac).sqrt();
    let x_eff = r_ac;
    Complex64::new(r_eff, x_eff)
}

fn segment_matches_load(
    soa: &SegmentSoA,
    idx: usize,
    tag: u32,
    seg_start: usize,
    seg_end: usize,
) -> bool {
    if tag == 0 {
        if seg_start == 0 && seg_end == 0 {
            return true;
        }
        let abs_idx = idx + 1;
        let end = if seg_end == 0 { seg_start } else { seg_end };
        abs_idx >= seg_start && abs_idx <= end
    } else {
        if soa.tag[idx] != tag {
            return false;
        }
        if seg_start == 0 && seg_end == 0 {
            return true;
        }
        let s = soa.seg_in_tag[idx];
        let end = if seg_end == 0 { seg_start } else { seg_end };
        s >= seg_start && s <= end
    }
}

/// Stamps per-segment lumped/distributed load impedances into the Galerkin rooftop impedance matrix.
pub fn apply_loads_to_matrix(
    z_mat: &mut DenseMatrix,
    bases: &[RooftopBasis],
    seg_loads: &[Complex64],
) {
    if seg_loads.iter().all(|z| z.norm_sqr() == 0.0) {
        return;
    }
    for (p, &bp) in bases.iter().enumerate() {
        let p_halves = bp.halves();
        for (q, &bq) in bases.iter().enumerate() {
            let q_halves = bq.halves();
            let mut delta = Complex64::new(0.0, 0.0);
            for &(sp, sgn_p, _, _) in p_halves.iter().flatten() {
                let zl = seg_loads[sp];
                if zl.norm_sqr() == 0.0 {
                    continue;
                }
                for &(sq, sgn_q, _, _) in q_halves.iter().flatten() {
                    if sp == sq {
                        delta += zl * (0.25 * sgn_p * sgn_q);
                    }
                }
            }
            if delta.norm_sqr() > 0.0 {
                z_mat.add_assign(p, q, delta);
            }
        }
    }
}

/// Assembled multi-port admittance network over unique port segments.
#[derive(Debug, Clone, Default)]
pub struct PortNetworkSystem {
    /// Global 0-based segment index for each port `0..K`.
    pub port_segments: Vec<usize>,
    /// Row-major `K x K` admittance matrix `Y_net`.
    pub y_matrix: Vec<Complex64>,
}

impl PortNetworkSystem {
    pub fn is_empty(&self) -> bool {
        self.port_segments.is_empty()
    }

    pub fn port_count(&self) -> usize {
        self.port_segments.len()
    }

    pub fn y_get(&self, r: usize, c: usize) -> Complex64 {
        self.y_matrix[r * self.port_segments.len() + c]
    }
}

/// Builds the combined `K x K` admittance matrix for all `TL` and `NT` cards.
pub fn assemble_port_networks(
    soa: &SegmentSoA,
    tls: &[TransmissionLine],
    networks: &[TwoPortNetwork],
    freq_mhz: f64,
) -> Result<PortNetworkSystem, SolverError> {
    if tls.is_empty() && networks.is_empty() {
        return Ok(PortNetworkSystem::default());
    }

    let k_wave = 2.0 * PI * freq_mhz * 1e6 / SPEED_OF_LIGHT;
    let mut seg_to_port: HashMap<usize, usize> = HashMap::new();
    let mut port_segments: Vec<usize> = Vec::new();

    let mut get_or_add_port = |tag: u32, seg: usize| -> Result<(usize, usize), SolverError> {
        let idx = soa
            .resolve_segment_index(tag, seg)
            .ok_or(SolverError::InvalidExcitationSegment { tag, segment: seg })?;
        if let Some(&p) = seg_to_port.get(&idx) {
            Ok((p, idx))
        } else {
            let p = port_segments.len();
            port_segments.push(idx);
            seg_to_port.insert(idx, p);
            Ok((p, idx))
        }
    };

    // Collect (p1, p2, y11, y12, y22) stamps
    let mut stamps: Vec<(usize, usize, Complex64, Complex64, Complex64)> = Vec::new();

    for tl in tls {
        if tl.z0_ohm <= 0.0 || !tl.z0_ohm.is_finite() {
            return Err(SolverError::InvalidConfig(
                "transmission line Z0 must be positive and finite".to_string(),
            ));
        }
        let (p1, s1) = get_or_add_port(tl.tag1, tl.seg1)?;
        let (p2, s2) = get_or_add_port(tl.tag2, tl.seg2)?;
        let length = if tl.length_m > 0.0 {
            tl.length_m
        } else {
            soa.center(s1).dist(soa.center(s2))
        };
        let bl = k_wave * length;
        let y0 = 1.0 / tl.z0_ohm;
        let sin_bl = bl.sin();
        let cos_bl = bl.cos();
        let sin_safe = if sin_bl.abs() < 1e-12 {
            if sin_bl >= 0.0 {
                1e-12
            } else {
                -1e-12
            }
        } else {
            sin_bl
        };
        let cot_bl = cos_bl / sin_safe;
        let csc_bl = 1.0 / sin_safe;
        let cross_sign = if tl.crossed { -1.0 } else { 1.0 };

        let y11 = tl.y1_shunt + Complex64::new(0.0, -y0 * cot_bl);
        let y22 = tl.y2_shunt + Complex64::new(0.0, -y0 * cot_bl);
        let y12 = Complex64::new(0.0, cross_sign * y0 * csc_bl);
        stamps.push((p1, p2, y11, y12, y22));
    }

    for nt in networks {
        let (p1, _) = get_or_add_port(nt.tag1, nt.seg1)?;
        let (p2, _) = get_or_add_port(nt.tag2, nt.seg2)?;
        stamps.push((p1, p2, nt.y11, nt.y12, nt.y22));
    }

    let k = port_segments.len();
    let mut y_matrix = vec![Complex64::new(0.0, 0.0); k * k];
    for (p1, p2, y11, y12, y22) in stamps {
        y_matrix[p1 * k + p1] += y11;
        y_matrix[p2 * k + p2] += y22;
        y_matrix[p1 * k + p2] += y12;
        y_matrix[p2 * k + p1] += y12;
    }

    Ok(PortNetworkSystem {
        port_segments,
        y_matrix,
    })
}
