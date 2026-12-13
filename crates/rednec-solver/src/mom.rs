//! Free-space thin-wire EFIE / MPIE Method of Moments (MoM) solver
//! using Galerkin triangular (rooftop / 1D-RWG) basis functions.

use std::f64::consts::PI;

use num_complex::Complex64;
use rayon::prelude::*;
use rednec_core::{Excitation, PortKind, PortMode, Project, SegmentSoA, Vec3, SPEED_OF_LIGHT};
use serde::{Deserialize, Serialize};

use crate::compute::{solve_linear_system, PrecisionMode, SolveOptions};
use crate::error::SolverError;
use crate::ground::{mirror_z, GroundContext};
use crate::linalg::{DenseMatrix, LuFactorization};
use crate::loads::{
    apply_loads_to_matrix, assemble_port_networks, compute_conductor_loads, compute_segment_loads,
};
use crate::nec4::{
    apply_stepped_radius_junction_correction, compute_sheath_impedances_with_materials,
    compute_slab_impedances,
};
use crate::symmetry::PlanarSymmetry;

/// Vacuum permittivity (F/m).
pub const EPS0: f64 = 8.854_187_812_8e-12;
/// Vacuum permeability (H/m).
pub const MU0: f64 = 4.0e-7 * PI;
/// Free-space intrinsic impedance (Ohms).
pub const ETA0: f64 = 376.730_313_668;

/// 4-point Gauss-Legendre nodes and weights on `[0, 1]`.
const GL4_NODES: [f64; 4] = [
    0.069_431_844_202_973_71,
    0.330_009_478_207_571_87,
    0.669_990_521_792_428_1,
    0.930_568_155_797_026_2,
];
const GL4_WEIGHTS: [f64; 4] = [
    0.173_927_422_568_726_93,
    0.326_072_577_431_273_1,
    0.326_072_577_431_273_1,
    0.173_927_422_568_726_93,
];

/// Feedpoint impedance, admittance, and power metrics for an excited segment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeedpointResult {
    pub segment_index: usize,
    pub tag: u32,
    pub seg_in_tag: usize,
    pub voltage: Complex64,
    pub current: Complex64,
    pub impedance: Complex64,
    pub admittance: Complex64,
    pub power_watts: f64,
}

/// Single-frequency MoM solution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolveResult {
    pub frequency_mhz: f64,
    pub wavelength_m: f64,
    pub segment_count: usize,
    pub currents: Vec<Complex64>,
    pub feedpoints: Vec<FeedpointResult>,
    pub input_power_watts: f64,
    pub linear_residual: f64,
    pub backend: String,
    pub precision: String,
}

/// A triangular (rooftop) basis function spanning two segments meeting at a junction,
/// or a half-rooftop basis for a wire segment terminating on a ground plane (`z = 0`).
///
/// Current flows along `seg_plus` (with orientation `sign_plus`, ramping 0 -> 1 into the junction)
/// and leaves along `seg_minus` (with orientation `sign_minus`, ramping 1 -> 0 away from the junction).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RooftopBasis {
    pub seg_plus: usize,
    /// +1.0 if basis flows from start->end of `seg_plus`, -1.0 if end->start.
    pub sign_plus: f64,
    /// Optional second segment (`None` for a half-rooftop grounded at `z = 0`).
    pub seg_minus: Option<usize>,
    /// +1.0 if basis flows from start->end of `seg_minus`, -1.0 if end->start.
    pub sign_minus: f64,
}

impl RooftopBasis {
    /// Returns the 1 or 2 segment halves `(seg_idx, flow_sign, div_sign, ramp_up_along_seg)`.
    #[inline]
    pub fn halves(self) -> [Option<(usize, f64, f64, bool)>; 2] {
        let h0 = Some((self.seg_plus, self.sign_plus, 1.0_f64, self.sign_plus > 0.0));
        let h1 = self
            .seg_minus
            .map(|sm| (sm, self.sign_minus, -1.0_f64, self.sign_minus < 0.0));
        [h0, h1]
    }
}

/// Builds a KCL-complete set of rooftop basis functions at all wire junctions (free space).
/// Free wire ends automatically satisfy `I = 0`.
pub fn build_rooftop_bases(soa: &SegmentSoA) -> Vec<RooftopBasis> {
    build_rooftop_bases_with_ground(soa, false)
}

/// Builds rooftop basis functions at all wire junctions, plus half-rooftop bases for
/// wire endpoints touching the `z = 0` ground plane when `has_ground` is true.
pub fn build_rooftop_bases_with_ground(soa: &SegmentSoA, has_ground: bool) -> Vec<RooftopBasis> {
    let n = soa.len();
    if n == 0 {
        return Vec::new();
    }

    let mut nodes: Vec<(Vec3, Vec<(usize, bool)>)> = Vec::new();

    for i in 0..n {
        let tol = (1e-4 * soa.length[i]).max(1e-7);
        for (pt, is_end) in [(soa.start(i), false), (soa.end(i), true)] {
            if let Some((_, members)) = nodes.iter_mut().find(|(pos, _)| pos.dist(pt) <= tol) {
                members.push((i, is_end));
            } else {
                nodes.push((pt, vec![(i, is_end)]));
            }
        }
    }

    let mut bases = Vec::new();
    for (pos, members) in nodes {
        let all_above = members
            .iter()
            .all(|&(s, _)| soa.z1[s] >= -1e-5 && soa.z2[s] >= -1e-5);
        let grounded = has_ground && pos.z.abs() <= 1e-5 && all_above;
        if grounded {
            // Every segment touching z = 0 gets a half-rooftop basis into ground
            for &(sk, is_endk) in &members {
                let sign_plus = if is_endk { 1.0 } else { -1.0 };
                bases.push(RooftopBasis {
                    seg_plus: sk,
                    sign_plus,
                    seg_minus: None,
                    sign_minus: 1.0,
                });
            }
            continue;
        }
        if members.len() < 2 {
            continue;
        }
        let (s0, is_end0) = members[0];
        let sign_plus = if is_end0 { 1.0 } else { -1.0 };

        for &(sk, is_endk) in &members[1..] {
            let sign_minus = if is_endk { -1.0 } else { 1.0 };
            bases.push(RooftopBasis {
                seg_plus: s0,
                sign_plus,
                seg_minus: Some(sk),
                sign_minus,
            });
        }
    }

    bases
}

/// Evaluates the thin-wire averaged scalar Green's function:
/// `psi = (1 / (4 * pi * L)) * integral_0^L exp(-j * k * R(s)) / R(s) ds`
/// using singularity subtraction (exact static integral + 4-pt Gauss-Legendre dynamic remainder).
#[inline]
pub fn averaged_greens_function(
    obs: Vec3,
    src_start: Vec3,
    src_end: Vec3,
    radius: f64,
    k: f64,
    extended_kernel: bool,
) -> Complex64 {
    let seg = src_end - src_start;
    let len = seg.norm();
    if len <= 0.0 {
        return Complex64::new(0.0, 0.0);
    }
    let u = seg.scale(1.0 / len);
    let rel = obs - src_start;
    let s0 = rel.dot(u);
    let perp = rel - u.scale(s0);
    let d_perp_sq = perp.dot(perp);
    let a_sq = radius * radius;
    let rho_sq = d_perp_sq + a_sq;
    let rho = rho_sq.sqrt();

    // Far-field fast path when observation is well separated from the source segment
    if d_perp_sq > 25.0 * len * len {
        let mid = (src_start + src_end).scale(0.5);
        let r = (obs - mid).norm();
        let kr = k * r;
        let (s, c) = kr.sin_cos();
        return Complex64::new(c, -s) / (4.0 * PI * r);
    }

    // Exact static integral: integral_0^L ds / sqrt((s - s0)^2 + rho^2)
    let static_int = ((len - s0) / rho).asinh() - (-s0 / rho).asinh();

    // Smooth dynamic remainder: integral_0^L (exp(-j*k*R) - 1) / R ds
    let mut dyn_re = 0.0;
    let mut dyn_im = 0.0;
    for (&node, &weight) in GL4_NODES.iter().zip(GL4_WEIGHTS.iter()) {
        let s = node * len;
        let ds = s - s0;
        let r = (ds * ds + rho_sq).sqrt();
        let kr = k * r;
        let (sin_kr, cos_kr) = kr.sin_cos();
        let re_term = if kr < 1e-4 {
            -0.5 * k * kr
        } else {
            (cos_kr - 1.0) / r
        };
        let im_term = if kr < 1e-4 {
            -k * (1.0 - kr * kr / 6.0)
        } else {
            -sin_kr / r
        };
        dyn_re += weight * re_term;
        dyn_im += weight * im_term;
    }

    let mut re = (static_int / len + dyn_re) / (4.0 * PI);
    let im = dyn_im / (4.0 * PI);

    // Extended thin-wire kernel correction for thick segments (O((a/R)^2))
    if extended_kernel && d_perp_sq < a_sq {
        let t1 = len - s0;
        let t0 = -s0;
        let r1 = (t1 * t1 + rho_sq).sqrt();
        let r0 = (t0 * t0 + rho_sq).sqrt();
        let corr = -0.25 * a_sq * ((t1 / (r1 * r1 * r1)) - (t0 / (r0 * r0 * r0))) / len;
        re += corr / (4.0 * PI);
    }

    Complex64::new(re, im)
}

/// Evaluates the weighted inner integral `(1/L) * int_0^L w(s/L) * exp(-j*k*R) / (4*pi*R) ds`
/// where `w(u) = u` if `ramp_up` else `1 - u`.
#[inline]
fn weighted_greens_function(
    obs: Vec3,
    src_start: Vec3,
    src_end: Vec3,
    radius: f64,
    k: f64,
    ramp_up: bool,
    extended_kernel: bool,
) -> Complex64 {
    let seg = src_end - src_start;
    let len = seg.norm();
    if len <= 0.0 {
        return Complex64::new(0.0, 0.0);
    }
    let u = seg.scale(1.0 / len);
    let rel = obs - src_start;
    let s0 = rel.dot(u);
    let perp = rel - u.scale(s0);
    let d_perp_sq = perp.dot(perp);
    let a_sq = radius * radius;
    let rho_sq = d_perp_sq + a_sq;
    let rho = rho_sq.sqrt();

    // Static integral: int_0^L ((s/L) or (1 - s/L)) / sqrt((s-s0)^2 + rho^2) ds / L
    let i0 = ((len - s0) / rho).asinh() - (-s0 / rho).asinh();
    let r_end = ((len - s0) * (len - s0) + rho_sq).sqrt();
    let r_start = (s0 * s0 + rho_sq).sqrt();
    // int_0^L (s - s0) / R ds = r_end - r_start
    let i1_over_l = ((r_end - r_start) + s0 * i0) / len;
    let static_weighted = if ramp_up {
        i1_over_l / len
    } else {
        (i0 - i1_over_l) / len
    };

    let mut dyn_re = 0.0;
    let mut dyn_im = 0.0;
    for (&node, &weight) in GL4_NODES.iter().zip(GL4_WEIGHTS.iter()) {
        let w_basis = if ramp_up { node } else { 1.0 - node };
        let s = node * len;
        let ds = s - s0;
        let r = (ds * ds + rho_sq).sqrt();
        let kr = k * r;
        let (sin_kr, cos_kr) = kr.sin_cos();
        let re_term = if kr < 1e-4 {
            -0.5 * k * kr
        } else {
            (cos_kr - 1.0) / r
        };
        let im_term = if kr < 1e-4 {
            -k * (1.0 - kr * kr / 6.0)
        } else {
            -sin_kr / r
        };
        dyn_re += weight * w_basis * re_term;
        dyn_im += weight * w_basis * im_term;
    }

    let mut re = (static_weighted + dyn_re) / (4.0 * PI);
    let im = dyn_im / (4.0 * PI);

    if extended_kernel && d_perp_sq < a_sq {
        let t1 = len - s0;
        let t0 = -s0;
        let r1 = (t1 * t1 + rho_sq).sqrt();
        let r0 = (t0 * t0 + rho_sq).sqrt();
        let corr = -0.125 * a_sq * ((t1 / (r1 * r1 * r1)) - (t0 / (r0 * r0 * r0))) / len;
        re += corr / (4.0 * PI);
    }

    Complex64::new(re, im)
}

/// Precomputes the `N x N` segment-to-segment Galerkin double-averaged Green's function matrix:
/// `psi[m, n] = (1 / (L_m * L_n)) * int_{seg_m} int_{seg_n} exp(-j*k*R) / (4*pi*R) ds' ds`.
pub fn assemble_segment_greens(soa: &SegmentSoA, k: f64, extended_kernel: bool) -> Vec<Complex64> {
    let n = soa.len();
    let mut psi = vec![Complex64::new(0.0, 0.0); n * n];
    psi.par_chunks_mut(n).enumerate().for_each(|(m, row)| {
        let p1_m = soa.start(m);
        let p2_m = soa.end(m);
        let c_m = soa.center(m);
        let dl_m = soa.length[m];
        let seg_m = p2_m - p1_m;
        for (col, entry) in row.iter_mut().enumerate() {
            let p1_n = soa.start(col);
            let p2_n = soa.end(col);
            let c_n = soa.center(col);
            let dl_n = soa.length[col];
            let rad_n = soa.radius[col];
            let dist_sq = (c_m - c_n).dot(c_m - c_n);
            let thresh = 3.5 * dl_m.max(dl_n);
            if dist_sq < thresh * thresh {
                let mut acc = Complex64::new(0.0, 0.0);
                for (&node, &weight) in GL4_NODES.iter().zip(GL4_WEIGHTS.iter()) {
                    let obs = p1_m + seg_m.scale(node);
                    acc += averaged_greens_function(obs, p1_n, p2_n, rad_n, k, extended_kernel)
                        * weight;
                }
                *entry = acc;
            } else {
                *entry = averaged_greens_function(c_m, p1_n, p2_n, rad_n, k, extended_kernel);
            }
        }
    });
    psi
}

/// Assembles the free-space `M x M` Galerkin rooftop MoM impedance matrix in parallel.
pub fn assemble_free_space_matrix(
    soa: &SegmentSoA,
    bases: &[RooftopBasis],
    freq_mhz: f64,
    extended_kernel: bool,
) -> DenseMatrix {
    assemble_matrix(
        soa,
        bases,
        freq_mhz,
        extended_kernel,
        &GroundContext::FreeSpace,
    )
}

/// Precomputes the `N x N` segment-to-image-segment averaged Green's function matrix.
fn assemble_image_greens(soa: &SegmentSoA, k: f64, extended_kernel: bool) -> Vec<Complex64> {
    let n = soa.len();
    let mut psi = vec![Complex64::new(0.0, 0.0); n * n];
    psi.par_chunks_mut(n).enumerate().for_each(|(m, row)| {
        let p1_m = soa.start(m);
        let p2_m = soa.end(m);
        let c_m = soa.center(m);
        let dl_m = soa.length[m];
        let seg_m = p2_m - p1_m;
        for (col, entry) in row.iter_mut().enumerate() {
            let p1_img = mirror_z(soa.start(col));
            let p2_img = mirror_z(soa.end(col));
            let c_img = mirror_z(soa.center(col));
            let dl_n = soa.length[col];
            let rad_n = soa.radius[col];
            let dist_sq = (c_m - c_img).dot(c_m - c_img);
            let thresh = 3.5 * dl_m.max(dl_n);
            if dist_sq < thresh * thresh {
                let mut acc = Complex64::new(0.0, 0.0);
                for (&node, &weight) in GL4_NODES.iter().zip(GL4_WEIGHTS.iter()) {
                    let obs = p1_m + seg_m.scale(node);
                    acc += averaged_greens_function(obs, p1_img, p2_img, rad_n, k, extended_kernel)
                        * weight;
                }
                *entry = acc;
            } else {
                *entry = averaged_greens_function(c_m, p1_img, p2_img, rad_n, k, extended_kernel);
            }
        }
    });
    psi
}

/// Assembles the `M x M` Galerkin rooftop MoM impedance matrix including ground reflections.
pub fn assemble_matrix(
    soa: &SegmentSoA,
    bases: &[RooftopBasis],
    freq_mhz: f64,
    extended_kernel: bool,
    ground: &GroundContext,
) -> DenseMatrix {
    let n_seg = soa.len();
    let m_dim = bases.len();
    let freq_hz = freq_mhz * 1e6;
    let omega = 2.0 * PI * freq_hz;
    let k = omega / SPEED_OF_LIGHT;

    let psi = assemble_segment_greens(soa, k, extended_kernel);
    let psi_img = if ground.is_free_space() {
        None
    } else {
        Some(assemble_image_greens(soa, k, extended_kernel))
    };
    let j_omega_mu = Complex64::new(0.0, omega * MU0);
    let inv_j_omega_eps = Complex64::new(0.0, -1.0 / (omega * EPS0));
    let eps_ground = match ground {
        GroundContext::FreeSpace => Complex64::new(1.0, 0.0),
        GroundContext::Perfect => Complex64::new(1.0, -1e9),
        GroundContext::ReflectionCoefficient { eps_tilde }
        | GroundContext::RadialScreen { eps_tilde, .. } => *eps_tilde,
        GroundContext::SommerfeldNorton { table } => table.eps_tilde,
        GroundContext::TwoMediumCliff { eps_tilde_1, .. } => *eps_tilde_1,
    };
    let sqrt_eps = {
        let r = eps_ground.sqrt();
        if r.im > 0.0 {
            -r
        } else {
            r
        }
    };
    let alpha_g = (-k * sqrt_eps.im).max(0.0);
    let trans_coeff = Complex64::new(2.0, 0.0) / (Complex64::new(1.0, 0.0) + sqrt_eps);

    let mut data = vec![Complex64::new(0.0, 0.0); m_dim * m_dim];
    data.par_chunks_mut(m_dim).enumerate().for_each(|(p, row)| {
        let p_halves = bases[p].halves();
        for (q, entry) in row.iter_mut().enumerate() {
            let q_halves = bases[q].halves();
            let mut sum = Complex64::new(0.0, 0.0);
            for &(sp, sgn_p, tau_p, ramp_p) in p_halves.iter().flatten() {
                let up = soa.dir(sp);
                let dl_p = soa.length[sp];
                let p1_p = soa.start(sp);
                let seg_p = soa.end(sp) - p1_p;
                let cp = soa.center(sp);
                let p_buried = !ground.is_free_space() && cp.z < -1e-9;
                for &(sq, sgn_q, tau_q, ramp_q) in q_halves.iter().flatten() {
                    let uq = soa.dir(sq);
                    let dl_q = soa.length[sq];
                    let cq = soa.center(sq);
                    let q_buried = !ground.is_free_space() && cq.z < -1e-9;

                    let g_scalar = psi[sp * n_seg + sq];
                    let scalar_eps_scale = if p_buried && q_buried {
                        Complex64::new(1.0, 0.0) / eps_ground
                    } else if p_buried != q_buried {
                        trans_coeff
                    } else {
                        Complex64::new(1.0, 0.0)
                    };
                    let damp = if p_buried && q_buried {
                        (-alpha_g * cp.dist(cq)).exp()
                    } else if p_buried != q_buried {
                        let depth = cp.z.abs().min(cq.z.abs()) + 0.5 * (cp.z - cq.z).abs();
                        (-alpha_g * depth * 0.5).exp()
                    } else {
                        1.0
                    };

                    let scalar_term =
                        inv_j_omega_eps * scalar_eps_scale * (tau_p * tau_q) * g_scalar * damp;

                    let dot_u = up.dot(uq);
                    let vec_term = if dot_u.abs() > 1e-12 {
                        let g_vec = if sp == sq {
                            let mut acc = Complex64::new(0.0, 0.0);
                            let p1_q = soa.start(sq);
                            let p2_q = soa.end(sq);
                            let rad_q = soa.radius[sq];
                            for (&node, &weight) in GL4_NODES.iter().zip(GL4_WEIGHTS.iter()) {
                                let w_p = if ramp_p { node } else { 1.0 - node };
                                let obs = p1_p + seg_p.scale(node);
                                acc += weighted_greens_function(
                                    obs,
                                    p1_q,
                                    p2_q,
                                    rad_q,
                                    k,
                                    ramp_q,
                                    extended_kernel,
                                ) * (weight * w_p);
                            }
                            acc
                        } else {
                            g_scalar * 0.25
                        };
                        let vec_scale = if p_buried != q_buried {
                            trans_coeff * damp
                        } else {
                            Complex64::new(damp, 0.0)
                        };
                        j_omega_mu * (dl_p * dl_q * (sgn_p * sgn_q) * dot_u) * g_vec * vec_scale
                    } else {
                        Complex64::new(0.0, 0.0)
                    };

                    sum += vec_term + scalar_term;

                    // Ground image contribution (only when both segments are on the same side of z = 0)
                    if let Some(ref img_table) = psi_img {
                        if p_buried == q_buried {
                            let (rv_raw, rh_raw) = ground.image_reflection(cp, cq);
                            let (rv, rh) = if p_buried {
                                (-rv_raw, -rh_raw)
                            } else {
                                (rv_raw, rh_raw)
                            };
                            let g_img = img_table[sp * n_seg + sq] * damp;
                            let dot_xy = up.x * uq.x + up.y * uq.y;
                            let dot_z = up.z * uq.z;
                            let img_vec_dot = rh * dot_xy + rv * dot_z;
                            let img_vec = j_omega_mu
                                * (0.25 * dl_p * dl_q * (sgn_p * sgn_q))
                                * img_vec_dot
                                * g_img;
                            let vz2 = uq.z * uq.z;
                            let r_charge = -rv * vz2 + rh * (1.0 - vz2);
                            let img_scalar = inv_j_omega_eps
                                * scalar_eps_scale
                                * (tau_p * tau_q)
                                * r_charge
                                * g_img;
                            sum += img_vec + img_scalar;
                        }
                    }
                }
            }
            *entry = sum;
        }
    });

    DenseMatrix { n: m_dim, data }
}

/// Assembled excitation right-hand-side vector and tracked voltage sources.
#[derive(Debug, Clone)]
pub struct AssembledRhs {
    pub rhs: Vec<Complex64>,
    pub voltage_sources: Vec<(usize, Complex64)>,
}

/// Builds the excitation voltage vector `V` (length `M` rooftop bases) and tracks voltage sources.
pub fn assemble_rhs(
    soa: &SegmentSoA,
    bases: &[RooftopBasis],
    excitations: &[Excitation],
    freq_mhz: f64,
) -> Result<AssembledRhs, SolverError> {
    let n_seg = soa.len();
    let m_dim = bases.len();
    let freq_hz = freq_mhz * 1e6;
    let k = 2.0 * PI * freq_hz / SPEED_OF_LIGHT;

    // Compute per-segment integrated tangential incident field E_inc . u_s * dl_s
    let mut seg_v = vec![Complex64::new(0.0, 0.0); n_seg];
    let mut voltage_sources = Vec::new();

    for ex in excitations {
        match ex {
            Excitation::VoltageSource {
                tag,
                segment,
                voltage,
            }
            | Excitation::CurrentSlopeSource {
                tag,
                segment,
                voltage,
            } => {
                let idx = soa.resolve_segment_index(*tag, *segment).ok_or(
                    SolverError::InvalidExcitationSegment {
                        tag: *tag,
                        segment: *segment,
                    },
                )?;
                seg_v[idx] += *voltage;
                voltage_sources.push((idx, *voltage));
            }
            Excitation::PlaneWave {
                theta_deg,
                phi_deg,
                eta_deg,
                axial_ratio,
            } => {
                let theta = theta_deg.to_radians();
                let phi = phi_deg.to_radians();
                let eta = eta_deg.to_radians();
                let (st, ct) = theta.sin_cos();
                let (sp, cp) = phi.sin_cos();
                let k_hat = Vec3::new(-st * cp, -st * sp, -ct);
                let theta_hat = Vec3::new(ct * cp, ct * sp, -st);
                let phi_hat = Vec3::new(-sp, cp, 0.0);

                let (se, ce) = eta.sin_cos();
                let e_major = theta_hat.scale(ce) + phi_hat.scale(se);
                let e_minor = theta_hat.scale(-se) + phi_hat.scale(ce);
                let ar = *axial_ratio;

                for (m, vm) in seg_v.iter_mut().enumerate() {
                    let c_m = soa.center(m);
                    let u_m = soa.dir(m);
                    let dl_m = soa.length[m];
                    let phase = -k * k_hat.dot(c_m);
                    let (sin_p, cos_p) = phase.sin_cos();
                    let exp_phase = Complex64::new(cos_p, sin_p);
                    let e_dot_u = Complex64::new(e_major.dot(u_m), ar * e_minor.dot(u_m));
                    *vm += e_dot_u * exp_phase * dl_m;
                }
            }
            Excitation::ElementaryCurrent {
                position,
                theta_deg,
                phi_deg,
                moment,
            } => {
                let src = Vec3::new(position[0], position[1], position[2]);
                let theta = theta_deg.to_radians();
                let phi = phi_deg.to_radians();
                let p_hat = Vec3::new(
                    theta.sin() * phi.cos(),
                    theta.sin() * phi.sin(),
                    theta.cos(),
                );
                let il = *moment;
                for (m, vm) in seg_v.iter_mut().enumerate() {
                    let c_m = soa.center(m);
                    let u_m = soa.dir(m);
                    let dl_m = soa.length[m];
                    let r_vec = c_m - src;
                    let r = r_vec.norm().max(1e-6);
                    let r_hat = r_vec.scale(1.0 / r);
                    let kr = k * r;
                    let (s, c) = kr.sin_cos();
                    let exp_m = Complex64::new(c, -s);
                    let j = Complex64::new(0.0, 1.0);
                    let inv_kr = 1.0 / kr;
                    let inv_kr2 = inv_kr * inv_kr;
                    let p_dot_r = p_hat.dot(r_hat);
                    let coeff = -j * ETA0 * k * k * il / (4.0 * PI) * exp_m;
                    let term_trans = (inv_kr - j * inv_kr2 - inv_kr2 * inv_kr) * (p_hat.dot(u_m));
                    let term_rad = (-inv_kr + 3.0 * j * inv_kr2 + 3.0 * inv_kr2 * inv_kr)
                        * p_dot_r
                        * r_hat.dot(u_m);
                    let e_t = coeff * (term_trans + term_rad);
                    *vm += e_t * dl_m;
                }
            }
        }
    }

    // Project segment voltages onto rooftop basis functions (integral of Lambda = 0.5 per half)
    let mut rhs = vec![Complex64::new(0.0, 0.0); m_dim];
    for (p, bp) in bases.iter().enumerate() {
        let mut val = 0.5 * bp.sign_plus * seg_v[bp.seg_plus];
        if let Some(sm) = bp.seg_minus {
            val += 0.5 * bp.sign_minus * seg_v[sm];
        }
        rhs[p] = val;
    }

    Ok(AssembledRhs {
        rhs,
        voltage_sources,
    })
}

/// Reconstructs per-segment midpoint currents from solved rooftop basis coefficients.
pub fn reconstruct_segment_currents(
    n_seg: usize,
    bases: &[RooftopBasis],
    basis_currents: &[Complex64],
) -> Vec<Complex64> {
    let mut seg_i = vec![Complex64::new(0.0, 0.0); n_seg];
    for (bp, &ib) in bases.iter().zip(basis_currents.iter()) {
        seg_i[bp.seg_plus] += 0.5 * bp.sign_plus * ib;
        if let Some(sm) = bp.seg_minus {
            seg_i[sm] += 0.5 * bp.sign_minus * ib;
        }
    }
    seg_i
}

/// Solves a [`Project`] in free space (convenience alias for [`solve`]).
pub fn solve_free_space(project: &Project, freq_mhz: f64) -> Result<SolveResult, SolverError> {
    solve(project, freq_mhz)
}

/// Solves a [`Project`] at `freq_mhz` with full ground models, loads, TL/NT, and symmetry.
pub fn solve(project: &Project, freq_mhz: f64) -> Result<SolveResult, SolverError> {
    solve_with_options(project, freq_mhz, &SolveOptions::default())
}

/// Solves a [`Project`] at `freq_mhz` with explicit [`SolveOptions`] (precision & backend).
pub fn solve_with_options(
    project: &Project,
    freq_mhz: f64,
    options: &SolveOptions,
) -> Result<SolveResult, SolverError> {
    if freq_mhz <= 0.0 || !freq_mhz.is_finite() {
        return Err(SolverError::InvalidFrequency(freq_mhz));
    }
    let soa = project.compile_segments(freq_mhz)?;
    if soa.is_empty() {
        return Err(SolverError::EmptyModel);
    }
    let ground = GroundContext::new(&project.ground, freq_mhz);
    let has_ground = !ground.is_free_space();
    let bases = build_rooftop_bases_with_ground(&soa, has_ground);
    if bases.is_empty() {
        return Err(SolverError::InvalidConfig(
            "model requires at least 2 connected segments or a grounded segment".to_string(),
        ));
    }

    let mut z_mat = assemble_matrix(&soa, &bases, freq_mhz, project.extended_kernel, &ground);
    let mut seg_loads = compute_segment_loads(&soa, &project.loads, freq_mhz);
    let cond_loads = compute_conductor_loads(
        &soa,
        &project.conductor_assignments,
        &project.conductor_materials,
        freq_mhz,
    );
    let sheath_loads = compute_sheath_impedances_with_materials(
        &soa,
        &project.sheaths,
        &project.custom_materials,
        &project.ground,
        freq_mhz,
    );
    let slab_loads = compute_slab_impedances(
        &soa,
        &project.dielectric_slabs,
        &project.custom_materials,
        freq_mhz,
    );
    for (((zl, zc), zs), zsl) in seg_loads
        .iter_mut()
        .zip(cond_loads.iter())
        .zip(sheath_loads.iter())
        .zip(slab_loads.iter())
    {
        *zl += *zc + *zs + *zsl;
    }

    // Apply network port terminations and collect driving port excitations
    let mut effective_excitations = project.excitations.clone();
    for port in &project.ports {
        if let Some(idx) = soa.resolve_segment_index(port.tag, port.segment) {
            let v_eff = port.effective_voltage();
            if port.mode == PortMode::Driving {
                match port.kind {
                    PortKind::CurrentSlope => {
                        effective_excitations.push(Excitation::CurrentSlopeSource {
                            tag: port.tag,
                            segment: port.segment,
                            voltage: v_eff,
                        });
                    }
                    PortKind::DifferentialPair => {
                        effective_excitations.push(Excitation::VoltageSource {
                            tag: port.tag,
                            segment: port.segment,
                            voltage: v_eff * 0.5,
                        });
                        if let (Some(nt), Some(ns)) = (port.neg_tag, port.neg_segment) {
                            effective_excitations.push(Excitation::VoltageSource {
                                tag: nt,
                                segment: ns,
                                voltage: -v_eff * 0.5,
                            });
                        }
                    }
                    PortKind::LumpedDeltaGap | PortKind::CoaxialFeed => {
                        effective_excitations.push(Excitation::VoltageSource {
                            tag: port.tag,
                            segment: port.segment,
                            voltage: v_eff,
                        });
                    }
                }
            } else if let Some(z_term) = port.termination_impedance(freq_mhz) {
                if port.kind == PortKind::DifferentialPair {
                    seg_loads[idx] += z_term * 0.5;
                    if let (Some(nt), Some(ns)) = (port.neg_tag, port.neg_segment) {
                        if let Some(neg_idx) = soa.resolve_segment_index(nt, ns) {
                            seg_loads[neg_idx] += z_term * 0.5;
                        }
                    }
                } else {
                    seg_loads[idx] += z_term;
                }
            }
        }
    }

    apply_loads_to_matrix(&mut z_mat, &bases, &seg_loads);
    apply_stepped_radius_junction_correction(&mut z_mat, &soa, &bases, freq_mhz);

    let AssembledRhs {
        rhs,
        voltage_sources,
    } = assemble_rhs(&soa, &bases, &effective_excitations, freq_mhz)?;

    let port_net = assemble_port_networks(
        &soa,
        &project.transmission_lines,
        &project.networks,
        freq_mhz,
    )?;

    let mut backend_name = "cpu-rayon-lu".to_string();
    let (basis_currents, linear_residual, port_net_currents) = if port_net.is_empty() {
        if options.precision == PrecisionMode::StrictF64 {
            if let Some(sym) = PlanarSymmetry::detect(&soa, &bases, !has_ground) {
                let sol = sym.solve_block_diagonal(&z_mat, &rhs)?;
                let res = z_mat.relative_residual(&sol, &rhs);
                backend_name = "cpu-rayon-sym-lu".to_string();
                (sol, res, Vec::new())
            } else {
                let (sol, res, bname) = solve_linear_system(&z_mat, &rhs, options)?;
                backend_name = bname;
                (sol, res, Vec::new())
            }
        } else {
            let (sol, res, bname) = solve_linear_system(&z_mat, &rhs, options)?;
            backend_name = bname;
            (sol, res, Vec::new())
        }
    } else {
        solve_with_port_networks(&z_mat, &bases, &rhs, &voltage_sources, &port_net)?
    };

    let currents = reconstruct_segment_currents(soa.len(), &bases, &basis_currents);

    let mut feedpoints = Vec::with_capacity(voltage_sources.len());
    let mut input_power_watts = 0.0;
    for (idx, voltage) in voltage_sources {
        let mut current = currents[idx];
        if let Some((_, i_net)) = port_net_currents.iter().find(|&&(seg, _)| seg == idx) {
            current += *i_net;
        }
        let impedance = if current.norm_sqr() > 1e-30 {
            voltage / current
        } else {
            Complex64::new(f64::INFINITY, 0.0)
        };
        let admittance = if voltage.norm_sqr() > 1e-30 {
            current / voltage
        } else {
            Complex64::new(0.0, 0.0)
        };
        let power_watts = 0.5 * (voltage * current.conj()).re;
        input_power_watts += power_watts;
        feedpoints.push(FeedpointResult {
            segment_index: idx,
            tag: soa.tag[idx],
            seg_in_tag: soa.seg_in_tag[idx],
            voltage,
            current,
            impedance,
            admittance,
            power_watts,
        });
    }

    Ok(SolveResult {
        frequency_mhz: freq_mhz,
        wavelength_m: SPEED_OF_LIGHT / (freq_mhz * 1e6),
        segment_count: soa.len(),
        currents,
        feedpoints,
        input_power_watts,
        linear_residual,
        backend: backend_name,
        precision: options.precision.label().to_string(),
    })
}

/// Augmented-system solution result when `TL`/`NT` port networks are present.
type PortSolveOutput = (Vec<Complex64>, f64, Vec<(usize, Complex64)>);

/// Solves the coupled antenna + multi-port admittance network system.
fn solve_with_port_networks(
    z_mat: &DenseMatrix,
    bases: &[RooftopBasis],
    rhs: &[Complex64],
    voltage_sources: &[(usize, Complex64)],
    port_net: &crate::loads::PortNetworkSystem,
) -> Result<PortSolveOutput, SolverError> {
    let m = bases.len();
    let k = port_net.port_count();
    let dim = m + k;
    let mut aug = DenseMatrix::zeros(dim);
    let mut aug_rhs = vec![Complex64::new(0.0, 0.0); dim];

    for r in 0..m {
        aug_rhs[r] = rhs[r];
        for c in 0..m {
            aug.set(r, c, z_mat.get(r, c));
        }
    }

    let mut port_v_source: Vec<Option<Complex64>> = vec![None; k];
    for (p_idx, &seg) in port_net.port_segments.iter().enumerate() {
        let mut v_sum = Complex64::new(0.0, 0.0);
        let mut has_src = false;
        for &(s_idx, v) in voltage_sources {
            if s_idx == seg {
                v_sum += v;
                has_src = true;
            }
        }
        if has_src {
            port_v_source[p_idx] = Some(v_sum);
        }
    }

    for (p_idx, &seg) in port_net.port_segments.iter().enumerate() {
        for (b_idx, bp) in bases.iter().enumerate() {
            let mut c_val = 0.0;
            if bp.seg_plus == seg {
                c_val += 0.5 * bp.sign_plus;
            }
            if bp.seg_minus == Some(seg) {
                c_val += 0.5 * bp.sign_minus;
            }
            if c_val != 0.0 {
                aug.add_assign(b_idx, m + p_idx, Complex64::new(-c_val, 0.0));
                if let Some(v_src) = port_v_source[p_idx] {
                    aug_rhs[b_idx] -= Complex64::new(c_val, 0.0) * v_src;
                }
                if port_v_source[p_idx].is_none() {
                    aug.add_assign(m + p_idx, b_idx, Complex64::new(c_val, 0.0));
                }
            }
        }
    }

    for (p_idx, v_src_opt) in port_v_source.iter().enumerate() {
        if let Some(v_src) = v_src_opt {
            aug.set(m + p_idx, m + p_idx, Complex64::new(1.0, 0.0));
            aug_rhs[m + p_idx] = *v_src;
        } else {
            for q_idx in 0..k {
                aug.set(m + p_idx, m + q_idx, port_net.y_get(p_idx, q_idx));
            }
        }
    }

    let lu = LuFactorization::factorize(&aug)?;
    let sol = lu.solve(&aug_rhs);
    let residual = aug.relative_residual(&sol, &aug_rhs);

    let basis_currents = sol[..m].to_vec();
    let port_voltages = &sol[m..];

    let mut port_net_currents = Vec::with_capacity(k);
    for (p_idx, &seg) in port_net.port_segments.iter().enumerate() {
        let mut i_net = Complex64::new(0.0, 0.0);
        for (q_idx, &vq) in port_voltages.iter().enumerate() {
            i_net += port_net.y_get(p_idx, q_idx) * vq;
        }
        port_net_currents.push((seg, i_net));
    }

    Ok((basis_currents, residual, port_net_currents))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rednec_core::{ExprValue, ExprVec3, FrequencySpec, GeometryCommand};

    #[test]
    fn half_wave_dipole_impedance_matches_theory() {
        // Canonical 300 MHz half-wave dipole, L = 0.5*lambda, a = 0.001*lambda
        let mut proj = Project {
            name: "Half-Wave Dipole".into(),
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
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

        let res = solve_free_space(&proj, 300.0).unwrap();
        assert_eq!(res.segment_count, 31);
        assert!(
            res.linear_residual < 1e-12,
            "residual={} backend={}",
            res.linear_residual,
            res.backend
        );
        let z = res.feedpoints[0].impedance;
        // Finite-radius half-wave dipole (L = 0.5*lambda, a = 0.001*lambda): Z ~ 80..86 + j42..47 Ohms
        assert!(
            z.re > 72.0 && z.re < 88.0,
            "expected R near 73..85 Ohm, got Z = {z}"
        );
        assert!(
            z.im > 35.0 && z.im < 50.0,
            "expected X near +42.5 Ohm, got Z = {z}"
        );
        assert!(res.input_power_watts > 0.0);
    }

    #[test]
    fn resonant_dipole_has_near_zero_reactance() {
        // Resonant half-wave dipole (L ~ 0.472*lambda, a = 0.001*lambda)
        let mut proj = Project {
            name: "Resonant Dipole".into(),
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            ..Project::default()
        };
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 31,
            start: ExprVec3::new(0.0, 0.0, "-0.236 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.236 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 16,
            voltage: Complex64::new(1.0, 0.0),
        });

        let res = solve_free_space(&proj, 300.0).unwrap();
        let z = res.feedpoints[0].impedance;
        assert!(
            z.re > 64.0 && z.re < 78.0,
            "expected resonant R near 70-73 Ohm, got Z = {z}"
        );
        assert!(
            z.im.abs() < 15.0,
            "expected resonant |X| < 15 Ohm, got Z = {z}"
        );
    }

    #[test]
    fn series_load_adds_impedance_at_feedpoint() {
        use rednec_core::Load;
        let mut proj = Project {
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            ..Project::default()
        };
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 21,
            start: ExprVec3::new(0.0, 0.0, "-0.25 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 11,
            voltage: Complex64::new(1.0, 0.0),
        });
        let z_unloaded = solve_free_space(&proj, 300.0).unwrap().feedpoints[0].impedance;

        proj.loads.push(Load::SeriesRlc {
            tag: 1,
            seg_start: 11,
            seg_end: 11,
            r_ohm: 50.0,
            l_henry: 0.0,
            c_farad: 0.0,
        });
        let z_loaded = solve_free_space(&proj, 300.0).unwrap().feedpoints[0].impedance;
        let delta_r = z_loaded.re - z_unloaded.re;
        assert!(
            (delta_r - 50.0).abs() < 6.0,
            "expected ~+50 Ohm shift, got delta_r={delta_r} (unloaded={z_unloaded}, loaded={z_loaded})"
        );
    }

    #[test]
    fn transmission_line_and_two_port_network_couple_ports() {
        use rednec_core::{TransmissionLine, TwoPortNetwork};
        let mut proj = Project {
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            ..Project::default()
        };
        // Two parallel dipoles connected by a quarter-wave 50-Ohm transmission line
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 11,
            start: ExprVec3::new(0.0, 0.0, "-0.24 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.24 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.geometry.push(GeometryCommand::Wire {
            tag: 2,
            segments: 11,
            start: ExprVec3::new(0.5, 0.0, "-0.24 * lambda"),
            end: ExprVec3::new(0.5, 0.0, "0.24 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 6,
            voltage: Complex64::new(1.0, 0.0),
        });
        proj.transmission_lines.push(TransmissionLine {
            tag1: 1,
            seg1: 6,
            tag2: 2,
            seg2: 6,
            z0_ohm: 50.0,
            length_m: 0.25,
            y1_shunt: Complex64::new(0.0, 0.0),
            y2_shunt: Complex64::new(0.0, 0.0),
            crossed: false,
        });
        proj.networks.push(TwoPortNetwork {
            tag1: 1,
            seg1: 6,
            tag2: 2,
            seg2: 6,
            y11: Complex64::new(0.002, 0.0),
            y12: Complex64::new(0.0, 0.0),
            y22: Complex64::new(0.002, 0.0),
        });

        let res = solve_free_space(&proj, 300.0).unwrap();
        assert!(res.linear_residual < 1e-11);
        assert!(res.feedpoints[0].impedance.re > 0.0);
        // Second dipole center segment must carry significant induced+fed current
        assert!(res.currents[11 + 5].norm() > 1e-3);
    }

    #[test]
    fn quarter_wave_monopole_over_pec_ground_has_half_dipole_impedance() {
        use rednec_core::GroundModel;
        let mut proj = Project {
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            ground: GroundModel::Perfect,
            ..Project::default()
        };
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 15,
            start: ExprVec3::new(0.0, 0.0, 0.0),
            end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 1,
            voltage: Complex64::new(1.0, 0.0),
        });

        let res = solve(&proj, 300.0).unwrap();
        assert!(res.linear_residual < 1e-11);
        let z = res.feedpoints[0].impedance;
        // Quarter-wave monopole over PEC ground: Z ~ 36..48 + j15..30 Ohms
        assert!(z.re > 25.0 && z.re < 55.0, "unexpected monopole Z = {z}");
    }

    #[test]
    fn sommerfeld_norton_and_symmetry_solver_work() {
        use rednec_core::GroundModel;
        let mut proj = Project {
            frequency: FrequencySpec {
                start_mhz: 14.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            ground: GroundModel::SommerfeldNorton {
                eps_r: 13.0,
                sigma_s_per_m: 0.005,
            },
            ..Project::default()
        };
        // Horizontal dipole at h = 0.25 lambda above real earth (symmetric in X and Y)
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 15,
            start: ExprVec3::new("-0.24 * lambda", 0.0, "0.25 * lambda"),
            end: ExprVec3::new("0.24 * lambda", 0.0, "0.25 * lambda"),
            radius: ExprValue::num(0.002),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 8,
            voltage: Complex64::new(1.0, 0.0),
        });

        let res = solve(&proj, 14.0).unwrap();
        assert!(
            res.linear_residual < 1e-11,
            "residual={} backend={}",
            res.linear_residual,
            res.backend
        );
        assert_eq!(res.backend, "cpu-rayon-sym-lu");
        let z = res.feedpoints[0].impedance;
        assert!(z.re > 30.0 && z.re < 120.0, "unexpected Z over earth = {z}");
    }
}
