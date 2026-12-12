//! Engineering data exports: Touchstone (`.s1p`/`.s2p`/`.sNp`), CSV tables, and JSON bundles.

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

/// Computes reflection coefficient `Gamma = (Z - Z0) / (Z + Z0)`.
#[inline]
pub fn reflection_coeff(z: Complex64, z0: f64) -> Complex64 {
    let z0c = Complex64::new(z0, 0.0);
    let denom = z + z0c;
    if denom.norm_sqr() < 1e-30 {
        Complex64::new(1.0, 0.0)
    } else {
        (z - z0c) / denom
    }
}

/// Computes Voltage Standing Wave Ratio (VSWR) from `Gamma`.
#[inline]
pub fn swr_from_gamma(gamma: Complex64) -> f64 {
    let mag = gamma.norm().min(0.999_999);
    (1.0 + mag) / (1.0 - mag)
}

/// Computes Return Loss in dB (`-20 * log10(|Gamma|)`).
#[inline]
pub fn return_loss_db(gamma: Complex64) -> f64 {
    let mag = gamma.norm().max(1e-12);
    -20.0 * mag.log10()
}

/// Row for Touchstone `.s1p` and sweep CSV export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepExportRow {
    pub frequency_mhz: f64,
    pub r_ohm: f64,
    pub x_ohm: f64,
    pub swr: f64,
    pub return_loss_db: f64,
    pub s11_re: f64,
    pub s11_im: f64,
    pub efficiency: f64,
    pub peak_gain_dbi: f64,
}

/// Exports a 1-port frequency sweep to Touchstone v1.1 `.s1p` format (RI format, MHz).
pub fn export_touchstone_s1p(rows: &[SweepExportRow], z0_ohm: f64, comment: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("! Red_Neck Touchstone S1P Export: {comment}\n"));
    out.push_str(&format!("# MHZ S RI R {z0_ohm:.3}\n"));
    for r in rows {
        out.push_str(&format!(
            "{:.6} {:.8e} {:.8e}\n",
            r.frequency_mhz, r.s11_re, r.s11_im
        ));
    }
    out
}

/// Exports an N-port S-parameter matrix series `(freq_mhz, row_major_s_matrix)` to Touchstone `.sNp`.
pub fn export_touchstone_snp(
    n_ports: usize,
    data: &[(f64, Vec<Complex64>)],
    z0_ohm: f64,
    comment: &str,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "! Red_Neck Touchstone S{n_ports}P Export: {comment}\n"
    ));
    out.push_str(&format!("# MHZ S RI R {z0_ohm:.3}\n"));
    for (freq_mhz, s_mat) in data {
        out.push_str(&format!("{freq_mhz:.6}"));
        for val in s_mat.iter().take(n_ports * n_ports) {
            out.push_str(&format!(" {:.8e} {:.8e}", val.re, val.im));
        }
        out.push('\n');
    }
    out
}

/// Exports frequency sweep summary rows to CSV.
pub fn export_sweep_csv(rows: &[SweepExportRow]) -> String {
    let mut out = String::from(
        "frequency_mhz,r_ohm,x_ohm,swr,return_loss_db,s11_re,s11_im,efficiency,peak_gain_dbi\n",
    );
    for r in rows {
        out.push_str(&format!(
            "{:.6},{:.6},{:.6},{:.6},{:.6},{:.8},{:.8},{:.6},{:.6}\n",
            r.frequency_mhz,
            r.r_ohm,
            r.x_ohm,
            r.swr,
            r.return_loss_db,
            r.s11_re,
            r.s11_im,
            r.efficiency,
            r.peak_gain_dbi
        ));
    }
    out
}

/// Exports segment currents `(seg_idx, tag, seg_in_tag, current)` to CSV.
pub fn export_currents_csv(rows: &[(usize, u32, usize, Complex64)]) -> String {
    let mut out = String::from("segment,tag,seg_in_tag,i_re,i_im,i_mag,i_phase_deg\n");
    for &(idx, tag, seg_in_tag, cur) in rows {
        out.push_str(&format!(
            "{idx},{tag},{seg_in_tag},{:.8e},{:.8e},{:.8e},{:.4}\n",
            cur.re,
            cur.im,
            cur.norm(),
            cur.arg().to_degrees()
        ));
    }
    out
}

/// Exports far-field pattern points `(theta_deg, phi_deg, gain_total_dbi, gain_theta_dbi, gain_phi_dbi)` to CSV.
pub fn export_far_field_csv(rows: &[(f64, f64, f64, f64, f64)]) -> String {
    let mut out = String::from("theta_deg,phi_deg,gain_total_dbi,gain_theta_dbi,gain_phi_dbi\n");
    for &(theta, phi, gt, gth, gph) in rows {
        out.push_str(&format!("{theta:.3},{phi:.3},{gt:.4},{gth:.4},{gph:.4}\n"));
    }
    out
}

/// Exports near-field points `(x, y, z, e_mag_v_per_m, h_mag_a_per_m)` to CSV.
pub fn export_near_field_csv(rows: &[(f64, f64, f64, f64, f64)]) -> String {
    let mut out = String::from("x_m,y_m,z_m,e_mag_v_per_m,h_mag_a_per_m\n");
    for &(x, y, z, emag, hmag) in rows {
        out.push_str(&format!("{x:.6},{y:.6},{z:.6},{emag:.8e},{hmag:.8e}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touchstone_and_csv_exports_are_well_formed() {
        let z = Complex64::new(73.0, 0.0);
        let g = reflection_coeff(z, 50.0);
        let swr = swr_from_gamma(g);
        assert!((swr - 1.46).abs() < 0.01);
        let rl = return_loss_db(g);
        assert!(rl > 14.0 && rl < 15.0);

        let rows = vec![SweepExportRow {
            frequency_mhz: 146.0,
            r_ohm: 73.0,
            x_ohm: 0.0,
            swr,
            return_loss_db: rl,
            s11_re: g.re,
            s11_im: g.im,
            efficiency: 0.99,
            peak_gain_dbi: 2.15,
        }];
        let s1p = export_touchstone_s1p(&rows, 50.0, "Dipole");
        assert!(s1p.contains("# MHZ S RI R 50.000"));
        assert!(s1p.contains("146.000000"));

        let csv = export_sweep_csv(&rows);
        assert!(csv.starts_with("frequency_mhz,r_ohm"));
        assert_eq!(csv.lines().count(), 2);
    }
}
