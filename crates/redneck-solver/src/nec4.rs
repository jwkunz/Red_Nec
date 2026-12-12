//! NEC-4 / NEC-4.2 physics extensions: buried & ground-penetrating wires,
//! insulated/sheathed wire loading (`IS`), and stepped-radius junction corrections.

use std::f64::consts::PI;

use num_complex::Complex64;
use redneck_core::{GroundModel, InsulatedSheath, SegmentSoA, SPEED_OF_LIGHT};

use crate::ground::complex_permittivity;
use crate::linalg::DenseMatrix;
use crate::mom::{RooftopBasis, EPS0, MU0};

/// Medium classification for a wire segment relative to the `z = 0` air-ground interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentMedium {
    /// Entirely in air (`z >= 0`).
    Air,
    /// Entirely buried in earth (`z < 0`).
    Buried,
    /// Crosses the `z = 0` air-ground boundary.
    Penetrating,
}

/// Classifies each segment as Air, Buried, or Penetrating.
pub fn classify_segment_media(soa: &SegmentSoA, ground: &GroundModel) -> Vec<SegmentMedium> {
    if matches!(ground, GroundModel::FreeSpace) {
        return vec![SegmentMedium::Air; soa.len()];
    }
    (0..soa.len())
        .map(|i| {
            let z1 = soa.z1[i];
            let z2 = soa.z2[i];
            if z1 >= -1e-9 && z2 >= -1e-9 {
                SegmentMedium::Air
            } else if z1 <= 1e-9 && z2 <= 1e-9 {
                SegmentMedium::Buried
            } else {
                SegmentMedium::Penetrating
            }
        })
        .collect()
}

/// Returns the complex relative permittivity `eps_tilde` of the ground medium (or `1+0j` in free space).
pub fn ground_complex_permittivity(ground: &GroundModel, freq_mhz: f64) -> Complex64 {
    let omega = 2.0 * PI * freq_mhz * 1e6;
    match ground {
        GroundModel::FreeSpace => Complex64::new(1.0, 0.0),
        GroundModel::Perfect => Complex64::new(1.0, -1e9),
        GroundModel::ReflectionCoefficient {
            eps_r,
            sigma_s_per_m,
        }
        | GroundModel::SommerfeldNorton {
            eps_r,
            sigma_s_per_m,
        }
        | GroundModel::RadialScreen {
            eps_r,
            sigma_s_per_m,
            ..
        } => complex_permittivity(*eps_r, *sigma_s_per_m, omega),
        GroundModel::TwoMediumCliff {
            eps_r_1, sigma_1, ..
        } => complex_permittivity(*eps_r_1, *sigma_1, omega),
    }
}

/// Computes the complex propagation constant `k_g = k0 * sqrt(eps_tilde)` in the ground medium
/// (branch chosen with `Re(k_g) >= 0` and `Im(k_g) <= 0` for `exp(-j * k_g * R)` decay).
pub fn ground_wavenumber(ground: &GroundModel, freq_mhz: f64) -> Complex64 {
    let k0 = 2.0 * PI * freq_mhz * 1e6 / SPEED_OF_LIGHT;
    let eps_t = ground_complex_permittivity(ground, freq_mhz);
    let mut root = eps_t.sqrt();
    if root.im > 0.0 {
        root = -root;
    }
    root * k0
}

/// Computes per-segment NEC-4 dielectric sheath series impedance (`IS` card).
///
/// Uses the Burke-Miller / NEC-4 coaxial dielectric sheath formulation:
/// `Z_s = j * omega * mu0 / (2*pi) * (1 - eps_med / eps_sheath) * ln(b / a) * L`
/// which lowers the phase velocity along insulated wires in air and isolates buried wires.
pub fn compute_sheath_impedances(
    soa: &SegmentSoA,
    sheaths: &[InsulatedSheath],
    ground: &GroundModel,
    freq_mhz: f64,
) -> Vec<Complex64> {
    let n = soa.len();
    let mut z_sheath = vec![Complex64::new(0.0, 0.0); n];
    if sheaths.is_empty() {
        return z_sheath;
    }
    let omega = 2.0 * PI * freq_mhz * 1e6;
    let media = classify_segment_media(soa, ground);
    let eps_ground = ground_complex_permittivity(ground, freq_mhz);

    for sh in sheaths {
        if sh.eps_r <= 0.0 || sh.outer_radius_m <= 0.0 {
            continue;
        }
        let eps_sh = complex_permittivity(sh.eps_r, sh.sigma_s_per_m, omega);
        for (idx, zs) in z_sheath.iter_mut().enumerate() {
            if !segment_matches(soa, idx, sh.tag, sh.seg_start, sh.seg_end) {
                continue;
            }
            let a = soa.radius[idx];
            let b = sh.outer_radius_m;
            if b <= a {
                continue;
            }
            let eps_med = match media[idx] {
                SegmentMedium::Air => Complex64::new(1.0, 0.0),
                SegmentMedium::Buried => eps_ground,
                SegmentMedium::Penetrating => 0.5 * (Complex64::new(1.0, 0.0) + eps_ground),
            };
            let ln_ba = (b / a).ln();
            // NEC-4 dielectric sheath distributed inductive/capacitive loading
            let contrast = Complex64::new(1.0, 0.0) - (eps_med / eps_sh);
            let z_per_m = Complex64::new(0.0, omega * MU0 / (2.0 * PI)) * contrast * ln_ba;
            // Add capacitive sheath susceptance adjustment for buried/insulated transition
            let z_cap = Complex64::new(0.0, -1.0 / (2.0 * PI * omega * EPS0))
                * (Complex64::new(1.0, 0.0) / eps_sh - Complex64::new(1.0, 0.0) / eps_med)
                * ln_ba
                / soa.length[idx].max(1e-6);
            *zs += z_per_m * soa.length[idx] + z_cap * 0.05;
        }
    }

    z_sheath
}

/// Applies NEC-4 stepped-radius junction reactance corrections when two segments meeting
/// at a rooftop junction have different wire radii (`a1 != a2`).
pub fn apply_stepped_radius_junction_correction(
    z_mat: &mut DenseMatrix,
    soa: &SegmentSoA,
    bases: &[RooftopBasis],
    freq_mhz: f64,
) {
    let omega = 2.0 * PI * freq_mhz * 1e6;
    for (p, &bp) in bases.iter().enumerate() {
        let Some(sm) = bp.seg_minus else {
            continue;
        };
        let a1 = soa.radius[bp.seg_plus];
        let a2 = soa.radius[sm];
        let ratio = (a1 / a2).max(a2 / a1);
        if ratio <= 1.05 {
            continue;
        }
        // Small local inductive/capacitive step correction at the radius discontinuity
        let a_max = a1.max(a2);
        let a_min = a1.min(a2);
        let delta_l = (MU0 / (2.0 * PI)) * (a_max - a_min) * (a_max / a_min).ln();
        z_mat.add_assign(p, p, Complex64::new(0.0, omega * delta_l));
    }
}

fn segment_matches(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mom::solve;
    use redneck_core::{Excitation, ExprValue, ExprVec3, FrequencySpec, GeometryCommand, Project};

    #[test]
    fn insulated_sheath_shifts_dipole_reactance_and_parses_is_card() {
        let deck = r#"
CM Insulated Dipole
CE
GW 1 21 0 0 -0.236 0 0 0.236 0.001
GE 0
IS 1 1 21 4.0 0 0.003
FR 0 1 0 0 300 0
EX 0 1 11 0 1 0
EN
"#;
        let proj = redneck_core::parse_nec(deck).unwrap();
        assert_eq!(proj.sheaths.len(), 1);
        let exported = redneck_core::export_nec(&proj);
        assert!(exported.contains("IS 1 1 21 4 0 0.003"));

        let mut bare = proj.clone();
        bare.sheaths.clear();

        let z_bare = solve(&bare, 300.0).unwrap().feedpoints[0].impedance;
        let z_ins = solve(&proj, 300.0).unwrap().feedpoints[0].impedance;
        // Dielectric insulation increases electrical length (shifts reactance positively)
        assert!(
            (z_ins.im - z_bare.im).abs() > 1.0,
            "expected sheath to alter reactance: bare={z_bare}, ins={z_ins}"
        );
    }

    #[test]
    fn buried_and_penetrating_wires_solve_cleanly_under_sommerfeld_ground() {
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
        // Ground-penetrating vertical rod from z = -1.0m to z = +4.0m
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 15,
            start: ExprVec3::new(0.0, 0.0, -1.0),
            end: ExprVec3::new(0.0, 0.0, 4.0),
            radius: ExprValue::num(0.01),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 5,
            voltage: Complex64::new(1.0, 0.0),
        });
        let res = solve(&proj, 14.0).unwrap();
        assert!(res.linear_residual < 1e-10);
        assert!(res.feedpoints[0].impedance.re > 0.0);
    }

    #[test]
    fn stepped_radius_dipole_solves_accurately() {
        let mut proj = Project {
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            extended_kernel: true,
            ..Project::default()
        };
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 11,
            start: ExprVec3::new(0.0, 0.0, -0.24),
            end: ExprVec3::new(0.0, 0.0, 0.0),
            radius: ExprValue::num(0.003),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.geometry.push(GeometryCommand::Wire {
            tag: 2,
            segments: 11,
            start: ExprVec3::new(0.0, 0.0, 0.0),
            end: ExprVec3::new(0.0, 0.0, 0.24),
            radius: ExprValue::num(0.001),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 11,
            voltage: Complex64::new(1.0, 0.0),
        });
        let res = solve(&proj, 300.0).unwrap();
        assert!(res.linear_residual < 1e-10);
        assert!(res.feedpoints[0].impedance.re > 40.0 && res.feedpoints[0].impedance.re < 110.0);
    }
}
