//! Automated physics verification suite comparing Red_Neck against analytical solutions
//! and canonical NEC-2 benchmarks.

use num_complex::Complex64;
use redneck_core::{
    parse_nec, Excitation, ExprValue, ExprVec3, FrequencySpec, GeometryCommand, GroundModel, Load,
    Project,
};
use redneck_solver::{compute_far_field, compute_polar_cut_metrics, solve};

#[test]
fn verify_canonical_half_wave_dipole_directivity_and_pattern() {
    let mut proj = Project {
        name: "Canonical Half-Wave Dipole".into(),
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
        segments: 41,
        start: ExprVec3::new(0.0, 0.0, "-0.25 * lambda"),
        end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
        radius: ExprValue::expr("0.0005 * lambda"),
        length_ratio: None,
        radius_ratio: None,
    });
    proj.excitations.push(Excitation::VoltageSource {
        tag: 1,
        segment: 21,
        voltage: Complex64::new(1.0, 0.0),
    });

    let soa = proj.compile_segments(300.0).unwrap();
    let res = solve(&proj, 300.0).unwrap();
    assert!(res.linear_residual < 1e-12);

    let theta: Vec<f64> = (0..=180).step_by(2).map(|t| t as f64).collect();
    let phi = vec![0.0];
    let ff = compute_far_field(&soa, &res, &proj, &theta, &phi);

    // Analytical half-wave dipole directivity: 1.6409 -> 2.151 dBi
    assert!(
        (ff.peak_gain_dbi - 2.15).abs() < 0.2,
        "half-wave dipole gain {:.3} dBi deviated from 2.15 dBi",
        ff.peak_gain_dbi
    );
    assert!((ff.radiation_efficiency - 1.0).abs() < 1e-6);

    // Null along wire axis (theta = 0 deg)
    let axial_gain = ff.points[0].gain_total_dbi;
    assert!(axial_gain < -40.0, "expected axial null, got {axial_gain}");
}

#[test]
fn verify_short_hertzian_dipole_directivity_1_76_dbi() {
    let mut proj = Project {
        name: "Short Dipole".into(),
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
        segments: 11,
        start: ExprVec3::new(0.0, 0.0, "-0.04 * lambda"),
        end: ExprVec3::new(0.0, 0.0, "0.04 * lambda"),
        radius: ExprValue::expr("0.0002 * lambda"),
        length_ratio: None,
        radius_ratio: None,
    });
    proj.excitations.push(Excitation::VoltageSource {
        tag: 1,
        segment: 6,
        voltage: Complex64::new(1.0, 0.0),
    });

    let soa = proj.compile_segments(300.0).unwrap();
    let res = solve(&proj, 300.0).unwrap();
    let theta: Vec<f64> = (0..=180).step_by(5).map(|t| t as f64).collect();
    let ff = compute_far_field(&soa, &res, &proj, &theta, &[0.0]);
    // Analytical short dipole directivity: 1.5 -> 1.761 dBi
    assert!(
        (ff.peak_gain_dbi - 1.76).abs() < 0.25,
        "short dipole gain {:.3} dBi deviated from 1.76 dBi",
        ff.peak_gain_dbi
    );
    // Strongly capacitive input reactance
    assert!(res.feedpoints[0].impedance.im < -500.0);
}

#[test]
fn verify_quarter_wave_monopole_image_theory_gain_5_16_dbi() {
    let mut proj = Project {
        name: "Quarter-Wave Monopole PEC".into(),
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
        segments: 21,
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

    let soa = proj.compile_segments(300.0).unwrap();
    let res = solve(&proj, 300.0).unwrap();
    let theta: Vec<f64> = (0..=90).step_by(2).map(|t| t as f64).collect();
    let ff = compute_far_field(&soa, &res, &proj, &theta, &[0.0]);
    // Analytical monopole over PEC ground: +3.01 dB over dipole -> 5.16 dBi at horizon (theta=90)
    assert!(
        (ff.peak_gain_dbi - 5.16).abs() < 0.4,
        "monopole gain {:.3} dBi deviated from 5.16 dBi",
        ff.peak_gain_dbi
    );
}

#[test]
fn verify_two_element_yagi_front_to_back_and_nec_deck_pipeline() {
    let deck = r#"
CM 2-Element 300 MHz Yagi-Uda
CE
GW 1 15 0 -0.235 0 0 0.235 0 0.001
GW 2 15 -0.18 -0.255 0 -0.18 0.255 0 0.001
GE 0
FR 0 1 0 0 300 0
EX 0 1 8 0 1 0
XQ
EN
"#;
    let proj = parse_nec(deck).unwrap();
    let soa = proj.compile_segments(300.0).unwrap();
    let res = solve(&proj, 300.0).unwrap();
    let phi: Vec<f64> = (0..360).step_by(5).map(|p| p as f64).collect();
    let ff = compute_far_field(&soa, &res, &proj, &[90.0], &phi);

    // Forward beam toward +X (phi = 0 deg) with positive gain > 4 dBi and F/B > 5 dB
    let cut: Vec<(f64, f64)> = ff
        .points
        .iter()
        .map(|p| (p.phi_deg, p.gain_total_dbi))
        .collect();
    let metrics = compute_polar_cut_metrics(&cut);
    assert!(
        metrics.peak_gain_dbi > 4.0,
        "expected Yagi gain > 4 dBi, got {:.2}",
        metrics.peak_gain_dbi
    );
    let fb = metrics.front_to_back_db.unwrap_or(0.0);
    assert!(fb > 5.0, "expected Yagi F/B > 5 dB, got {fb:.2} dB");
}

#[test]
fn verify_copper_loss_reduces_efficiency_slightly() {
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
        start: ExprVec3::new(0.0, 0.0, "-0.236 * lambda"),
        end: ExprVec3::new(0.0, 0.0, "0.236 * lambda"),
        radius: ExprValue::num(0.0005),
        length_ratio: None,
        radius_ratio: None,
    });
    proj.loads.push(Load::Conductivity {
        tag: 1,
        seg_start: 1,
        seg_end: 21,
        sigma_s_per_m: 5.8e7,
    });
    proj.excitations.push(Excitation::VoltageSource {
        tag: 1,
        segment: 11,
        voltage: Complex64::new(1.0, 0.0),
    });
    let soa = proj.compile_segments(300.0).unwrap();
    let res = solve(&proj, 300.0).unwrap();
    let ff = compute_far_field(&soa, &res, &proj, &[90.0], &[0.0]);
    assert!(ff.radiation_efficiency > 0.95 && ff.radiation_efficiency < 1.0);
}
