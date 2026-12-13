//! Geometry validation linter enforcing NEC modeling guidelines.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::expr::SPEED_OF_LIGHT;
use crate::geometry::{SegmentSoA, Vec3};
use crate::project::{Excitation, GroundModel, Port, PortKind, PortMode, Project};

/// Severity of a geometry validation diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

/// A single geometry rule violation or advisory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    /// 0-based segment indices affected (for 3D viewport highlighting).
    pub segments: Vec<usize>,
}

/// Aggregated lint results for a compiled model.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LintReport {
    pub frequency_mhz: f64,
    pub wavelength_m: f64,
    pub segment_count: usize,
    pub diagnostics: Vec<Diagnostic>,
}

impl LintReport {
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count()
    }

    pub fn has_errors(&self) -> bool {
        self.error_count() > 0
    }
}

/// Compiles and lints a [`Project`] (geometry + excitations + ports) at the highest configured frequency.
pub fn lint_project(project: &Project) -> Result<LintReport, CoreError> {
    let freqs = project.frequency.frequencies_mhz();
    let max_freq = freqs
        .into_iter()
        .fold(0.0_f64, |acc, f| if f > acc { f } else { acc });
    let freq_mhz = if max_freq > 0.0 { max_freq } else { 146.0 };
    let soa = project.compile_segments(freq_mhz)?;
    let mut report = lint_segments(&soa, freq_mhz, &project.ground, project.extended_kernel);
    let has_driving_port = project.ports.iter().any(|p| p.mode == PortMode::Driving);
    if !has_driving_port || !project.excitations.is_empty() {
        lint_excitations(&soa, &project.excitations, &mut report);
    }
    lint_ports(&soa, &project.ports, &mut report);
    Ok(report)
}

/// Validates network [`Port`] definitions against the compiled [`SegmentSoA`].
pub fn lint_ports(soa: &SegmentSoA, ports: &[Port], report: &mut LintReport) {
    let mut port_segments = HashSet::new();
    for (idx, port) in ports.iter().enumerate() {
        let p_num = idx + 1;
        if !port.z0_ohm.is_finite() || port.z0_ohm <= 0.0 {
            report.diagnostics.push(Diagnostic {
                code: "INVALID_PORT_Z0".to_string(),
                severity: Severity::Error,
                message: format!(
                    "Port #{p_num} ('{}') has invalid reference impedance Z0={}.",
                    port.name, port.z0_ohm
                ),
                segments: Vec::new(),
            });
        }
        if let Some(seg_idx) = soa.resolve_segment_index(port.tag, port.segment) {
            if !port_segments.insert(seg_idx) {
                report.diagnostics.push(Diagnostic {
                    code: "DUPLICATE_PORT".to_string(),
                    severity: Severity::Warning,
                    message: format!(
                        "Port #{p_num} ('{}') shares tag {}, segment {} with another port.",
                        port.name, port.tag, port.segment
                    ),
                    segments: vec![seg_idx],
                });
            }
            let v_eff = port.effective_voltage();
            if port.mode == PortMode::Driving
                && (!v_eff.re.is_finite() || !v_eff.im.is_finite() || v_eff.norm() <= 0.0)
            {
                report.diagnostics.push(Diagnostic {
                    code: "ZERO_PORT_VOLTAGE".to_string(),
                    severity: Severity::Warning,
                    message: format!(
                        "Driving port #{p_num} ('{}') has zero or non-finite voltage.",
                        port.name
                    ),
                    segments: vec![seg_idx],
                });
            }
            if port.kind == PortKind::DifferentialPair {
                match (port.neg_tag, port.neg_segment) {
                    (Some(nt), Some(ns)) => {
                        if let Some(neg_idx) = soa.resolve_segment_index(nt, ns) {
                            if neg_idx == seg_idx {
                                report.diagnostics.push(Diagnostic {
                                    code: "DIFF_PORT_SAME_SEGMENT".to_string(),
                                    severity: Severity::Error,
                                    message: format!(
                                        "Differential port #{p_num} ('{}') positive and negative terminals reference the same segment.",
                                        port.name
                                    ),
                                    segments: vec![seg_idx],
                                });
                            }
                        } else {
                            report.diagnostics.push(Diagnostic {
                                code: "INVALID_DIFF_PORT_NEG_SEGMENT".to_string(),
                                severity: Severity::Error,
                                message: format!(
                                    "Differential port #{p_num} ('{}') negative terminal (tag={nt}, segment={ns}) does not exist.",
                                    port.name
                                ),
                                segments: vec![seg_idx],
                            });
                        }
                    }
                    _ => {
                        report.diagnostics.push(Diagnostic {
                            code: "MISSING_DIFF_PORT_NEG_TERMINAL".to_string(),
                            severity: Severity::Error,
                            message: format!(
                                "Differential port #{p_num} ('{}') requires neg_tag and neg_segment.",
                                port.name
                            ),
                            segments: vec![seg_idx],
                        });
                    }
                }
            }
        } else {
            report.diagnostics.push(Diagnostic {
                code: "INVALID_PORT_SEGMENT".to_string(),
                severity: Severity::Error,
                message: format!(
                    "Port #{p_num} ('{}') references nonexistent element/segment (tag={}, segment={}).",
                    port.name, port.tag, port.segment
                ),
                segments: Vec::new(),
            });
        }
    }
}

/// Validates excitations against the compiled [`SegmentSoA`] and appends diagnostics to `report`.
pub fn lint_excitations(soa: &SegmentSoA, excitations: &[Excitation], report: &mut LintReport) {
    if excitations.is_empty() {
        report.diagnostics.push(Diagnostic {
            code: "NO_EXCITATION".to_string(),
            severity: Severity::Warning,
            message: "Model has no excitations configured; add at least one source.".to_string(),
            segments: Vec::new(),
        });
        return;
    }

    let mut excited_segments = HashSet::new();
    for (idx, ex) in excitations.iter().enumerate() {
        let ex_num = idx + 1;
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
                if let Some(seg_idx) = soa.resolve_segment_index(*tag, *segment) {
                    if !excited_segments.insert(seg_idx) {
                        report.diagnostics.push(Diagnostic {
                            code: "DUPLICATE_EXCITATION".to_string(),
                            severity: Severity::Warning,
                            message: format!(
                                "Excitation #{ex_num} duplicates another source on tag {tag}, segment {segment}."
                            ),
                            segments: vec![seg_idx],
                        });
                    }
                    if !voltage.re.is_finite() || !voltage.im.is_finite() || voltage.norm() <= 0.0 {
                        report.diagnostics.push(Diagnostic {
                            code: "ZERO_EXCITATION_VOLTAGE".to_string(),
                            severity: Severity::Warning,
                            message: format!(
                                "Excitation #{ex_num} (tag {tag}, seg {segment}) has zero or non-finite voltage."
                            ),
                            segments: vec![seg_idx],
                        });
                    }
                } else {
                    report.diagnostics.push(Diagnostic {
                        code: "INVALID_EXCITATION_SEGMENT".to_string(),
                        severity: Severity::Error,
                        message: format!(
                            "Excitation #{ex_num} references nonexistent element/segment (tag={tag}, segment={segment})."
                        ),
                        segments: Vec::new(),
                    });
                }
            }
            Excitation::PlaneWave { .. } => {}
            Excitation::ElementaryCurrent { moment, .. } => {
                if !moment.is_finite() || moment.abs() <= 0.0 {
                    report.diagnostics.push(Diagnostic {
                        code: "ZERO_EXCITATION_MOMENT".to_string(),
                        severity: Severity::Warning,
                        message: format!(
                            "Excitation #{ex_num} (elementary current) has zero or non-finite moment."
                        ),
                        segments: Vec::new(),
                    });
                }
            }
        }
    }
}

/// Lints a compiled [`SegmentSoA`] against NEC modeling rules.
pub fn lint_segments(
    soa: &SegmentSoA,
    freq_mhz: f64,
    ground: &GroundModel,
    extended_kernel: bool,
) -> LintReport {
    let wavelength_m = if freq_mhz > 0.0 {
        SPEED_OF_LIGHT / (freq_mhz * 1e6)
    } else {
        1.0
    };
    let mut report = LintReport {
        frequency_mhz: freq_mhz,
        wavelength_m,
        segment_count: soa.len(),
        diagnostics: Vec::new(),
    };

    if soa.is_empty() {
        report.diagnostics.push(Diagnostic {
            code: "EMPTY_MODEL".to_string(),
            severity: Severity::Warning,
            message: "Model contains no wire segments.".to_string(),
            segments: Vec::new(),
        });
        return report;
    }

    let min_len_rad_ratio = if extended_kernel { 2.0 } else { 8.0 };

    // Per-segment checks
    for i in 0..soa.len() {
        let len = soa.length[i];
        let rad = soa.radius[i];
        let len_wl = len / wavelength_m;
        let ratio = len / rad;

        if len_wl > 0.2 {
            report.diagnostics.push(Diagnostic {
                code: "SEG_TOO_LONG".to_string(),
                severity: Severity::Error,
                message: format!(
                    "Segment {i} length ({len_wl:.3} lambda) exceeds 0.2 lambda; refine segmentation."
                ),
                segments: vec![i],
            });
        } else if len_wl > 0.1 {
            report.diagnostics.push(Diagnostic {
                code: "SEG_LONG".to_string(),
                severity: Severity::Warning,
                message: format!(
                    "Segment {i} length ({len_wl:.3} lambda) exceeds recommended 0.1 lambda."
                ),
                segments: vec![i],
            });
        } else if len_wl < 1e-3 {
            report.diagnostics.push(Diagnostic {
                code: "SEG_TOO_SHORT".to_string(),
                severity: Severity::Warning,
                message: format!("Segment {i} length ({len_wl:.2e} lambda) is below 1e-3 lambda."),
                segments: vec![i],
            });
        }

        if ratio < 1.0 {
            report.diagnostics.push(Diagnostic {
                code: "RADIUS_RATIO_CRITICAL".to_string(),
                severity: Severity::Error,
                message: format!("Segment {i} length-to-radius ratio ({ratio:.2}) is below 1.0."),
                segments: vec![i],
            });
        } else if ratio < min_len_rad_ratio {
            report.diagnostics.push(Diagnostic {
                code: "RADIUS_RATIO_LOW".to_string(),
                severity: Severity::Warning,
                message: format!(
                    "Segment {i} length-to-radius ratio ({ratio:.2}) is below recommended {min_len_rad_ratio:.0}."
                ),
                segments: vec![i],
            });
        }

        // Ground clearance & buried wire compatibility checks
        if !matches!(ground, GroundModel::FreeSpace) {
            let z1 = soa.z1[i];
            let z2 = soa.z2[i];
            let min_z = z1.min(z2);
            let max_z = z1.max(z2);
            if min_z < -1e-9 {
                let supports_buried = matches!(ground, GroundModel::SommerfeldNorton { .. });
                report.diagnostics.push(Diagnostic {
                    code: "BELOW_GROUND".to_string(),
                    severity: if supports_buried {
                        Severity::Info
                    } else {
                        Severity::Error
                    },
                    message: if supports_buried {
                        format!("Segment {i} is below z=0 (buried wire under Sommerfeld-Norton ground).")
                    } else {
                        format!("Segment {i} extends below z=0, which requires Sommerfeld-Norton ground.")
                    },
                    segments: vec![i],
                });
            } else if min_z < rad && max_z > 0.0 && (z1 - z2).abs() < 1e-6 {
                report.diagnostics.push(Diagnostic {
                    code: "GROUND_CLEARANCE".to_string(),
                    severity: Severity::Warning,
                    message: format!(
                        "Horizontal segment {i} height ({min_z:.4} m) is less than wire radius ({rad:.4} m)."
                    ),
                    segments: vec![i],
                });
            }
        }
    }

    // Pairwise topology, duplicate, adjacency, angle, and intersection checks
    let n = soa.len();
    for i in 0..n {
        let p1 = soa.start(i);
        let p2 = soa.end(i);
        let len_i = soa.length[i];
        let rad_i = soa.radius[i];
        let dir_i = soa.dir(i);

        for j in (i + 1)..n {
            let q1 = soa.start(j);
            let q2 = soa.end(j);
            let len_j = soa.length[j];
            let rad_j = soa.radius[j];
            let dir_j = soa.dir(j);

            let tol = 1e-5 * len_i.min(len_j).max(1e-6);

            let d_p1_q1 = p1.dist(q1);
            let d_p1_q2 = p1.dist(q2);
            let d_p2_q1 = p2.dist(q1);
            let d_p2_q2 = p2.dist(q2);

            // Duplicate / overlapping segments
            if (d_p1_q1 <= tol && d_p2_q2 <= tol) || (d_p1_q2 <= tol && d_p2_q1 <= tol) {
                report.diagnostics.push(Diagnostic {
                    code: "DUPLICATE_SEGMENT".to_string(),
                    severity: Severity::Error,
                    message: format!("Segments {i} and {j} are duplicates/overlapping."),
                    segments: vec![i, j],
                });
                continue;
            }

            // Check if segments share an endpoint
            let shared_outward = if d_p1_q1 <= tol {
                Some((dir_i, dir_j))
            } else if d_p1_q2 <= tol {
                Some((dir_i, dir_j.scale(-1.0)))
            } else if d_p2_q1 <= tol {
                Some((dir_i.scale(-1.0), dir_j))
            } else if d_p2_q2 <= tol {
                Some((dir_i.scale(-1.0), dir_j.scale(-1.0)))
            } else {
                None
            };

            if let Some((u, v)) = shared_outward {
                // Adjacent length ratio
                let len_ratio = (len_i / len_j).max(len_j / len_i);
                if len_ratio > 5.0 {
                    report.diagnostics.push(Diagnostic {
                        code: "ADJ_LEN_RATIO_ERROR".to_string(),
                        severity: Severity::Error,
                        message: format!(
                            "Adjacent segments {i} and {j} length ratio ({len_ratio:.2}) exceeds 5.0."
                        ),
                        segments: vec![i, j],
                    });
                } else if len_ratio > 2.0 {
                    report.diagnostics.push(Diagnostic {
                        code: "ADJ_LEN_RATIO_WARN".to_string(),
                        severity: Severity::Warning,
                        message: format!(
                            "Adjacent segments {i} and {j} length ratio ({len_ratio:.2}) exceeds 2.0."
                        ),
                        segments: vec![i, j],
                    });
                }

                // Adjacent radius step ratio
                let rad_ratio = (rad_i / rad_j).max(rad_j / rad_i);
                if rad_ratio > 5.0 {
                    report.diagnostics.push(Diagnostic {
                        code: "ADJ_RAD_RATIO_ERROR".to_string(),
                        severity: Severity::Error,
                        message: format!(
                            "Adjacent segments {i} and {j} radius ratio ({rad_ratio:.2}) exceeds 5.0."
                        ),
                        segments: vec![i, j],
                    });
                } else if rad_ratio > 2.0 {
                    report.diagnostics.push(Diagnostic {
                        code: "ADJ_RAD_RATIO_WARN".to_string(),
                        severity: Severity::Warning,
                        message: format!(
                            "Adjacent segments {i} and {j} radius ratio ({rad_ratio:.2}) exceeds 2.0."
                        ),
                        segments: vec![i, j],
                    });
                }

                // Acute junction angle
                let cos_ang = u.dot(v).clamp(-1.0, 1.0);
                let ang_deg = cos_ang.acos().to_degrees();
                if ang_deg < 15.0 {
                    report.diagnostics.push(Diagnostic {
                        code: "ACUTE_JUNCTION".to_string(),
                        severity: Severity::Warning,
                        message: format!(
                            "Acute junction angle ({ang_deg:.1} deg) between segments {i} and {j}."
                        ),
                        segments: vec![i, j],
                    });
                }
            } else {
                // Unconnected intersection / near-miss check
                let (dist, s, t) = segment_distance(p1, p2, q1, q2);
                let clearance = (rad_i + rad_j) * 0.5;
                if dist < clearance && (s > 0.05 && s < 0.95 || t > 0.05 && t < 0.95) {
                    report.diagnostics.push(Diagnostic {
                        code: "UNCONNECTED_INTERSECTION".to_string(),
                        severity: Severity::Error,
                        message: format!(
                            "Segments {i} and {j} intersect or collide (dist={dist:.4} m) without sharing a junction."
                        ),
                        segments: vec![i, j],
                    });
                }
            }
        }
    }

    report
}

/// Computes minimum Euclidean distance between two 3D line segments `[p1, p2]` and `[q1, q2]`,
/// returning `(distance, s, t)` where `s, t in [0, 1]` are the closest-point parameters.
fn segment_distance(p1: Vec3, p2: Vec3, q1: Vec3, q2: Vec3) -> (f64, f64, f64) {
    let u = p2 - p1;
    let v = q2 - q1;
    let w = p1 - q1;
    let a = u.dot(u);
    let b = u.dot(v);
    let c = v.dot(v);
    let d = u.dot(w);
    let e = v.dot(w);
    let denom = a * c - b * b;

    let (mut s_n, mut s_d, mut t_n, t_d) = if denom < 1e-12 {
        (0.0, 1.0, e, c)
    } else {
        let sn = b * e - c * d;
        let tn = a * e - b * d;
        if sn < 0.0 {
            (0.0, denom, e, c)
        } else if sn > denom {
            (denom, denom, e + b, c)
        } else {
            (sn, denom, tn, denom)
        }
    };

    if t_n < 0.0 {
        t_n = 0.0;
        if -d < 0.0 {
            s_n = 0.0;
        } else if -d > a {
            s_n = s_d;
        } else {
            s_n = -d;
            s_d = a;
        }
    } else if t_n > t_d {
        t_n = t_d;
        if (-d + b) < 0.0 {
            s_n = 0.0;
        } else if (-d + b) > a {
            s_n = s_d;
        } else {
            s_n = -d + b;
            s_d = a;
        }
    }

    let s = if s_n.abs() < 1e-12 { 0.0 } else { s_n / s_d };
    let t = if t_n.abs() < 1e-12 { 0.0 } else { t_n / t_d };
    let dp = w + u.scale(s) - v.scale(t);
    (dp.norm(), s, t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::ExprValue;
    use crate::geometry::{ExprVec3, GeometryCommand};
    use crate::project::FrequencySpec;

    #[test]
    fn clean_dipole_passes_linter() {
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
            segments: 11,
            start: ExprVec3::new(0.0, 0.0, -0.25),
            end: ExprVec3::new(0.0, 0.0, 0.25),
            radius: ExprValue::num(0.001),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 6,
            voltage: num_complex::Complex64::new(1.0, 0.0),
        });
        let report = lint_project(&proj).unwrap();
        assert!(!report.has_errors());
        assert_eq!(report.warning_count(), 0);
    }

    #[test]
    fn detects_missing_and_invalid_excitations() {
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
            segments: 11,
            start: ExprVec3::new(0.0, 0.0, -0.25),
            end: ExprVec3::new(0.0, 0.0, 0.25),
            radius: ExprValue::num(0.001),
            length_ratio: None,
            radius_ratio: None,
        });
        let report_no_ex = lint_project(&proj).unwrap();
        assert!(report_no_ex
            .diagnostics
            .iter()
            .any(|d| d.code == "NO_EXCITATION"));

        proj.excitations.push(Excitation::VoltageSource {
            tag: 99,
            segment: 1,
            voltage: num_complex::Complex64::new(1.0, 0.0),
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 6,
            voltage: num_complex::Complex64::new(0.0, 0.0),
        });
        let report_bad = lint_project(&proj).unwrap();
        let codes: Vec<&str> = report_bad
            .diagnostics
            .iter()
            .map(|d| d.code.as_str())
            .collect();
        assert!(codes.contains(&"INVALID_EXCITATION_SEGMENT"));
        assert!(codes.contains(&"ZERO_EXCITATION_VOLTAGE"));
    }

    #[test]
    fn detects_duplicates_intersections_and_ground_violations() {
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
        // Duplicate segment
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 1,
            start: ExprVec3::new(0.0, 0.0, 0.1),
            end: ExprVec3::new(0.0, 0.0, 0.2),
            radius: ExprValue::num(0.002),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.geometry.push(GeometryCommand::Wire {
            tag: 2,
            segments: 1,
            start: ExprVec3::new(0.0, 0.0, 0.1),
            end: ExprVec3::new(0.0, 0.0, 0.2),
            radius: ExprValue::num(0.002),
            length_ratio: None,
            radius_ratio: None,
        });
        // Crossing wire without junction
        proj.geometry.push(GeometryCommand::Wire {
            tag: 3,
            segments: 1,
            start: ExprVec3::new(-0.05, 0.0, 0.15),
            end: ExprVec3::new(0.05, 0.0, 0.15),
            radius: ExprValue::num(0.002),
            length_ratio: None,
            radius_ratio: None,
        });
        // Buried wire under PEC ground
        proj.geometry.push(GeometryCommand::Wire {
            tag: 4,
            segments: 1,
            start: ExprVec3::new(0.5, 0.0, -0.1),
            end: ExprVec3::new(0.5, 0.0, 0.05),
            radius: ExprValue::num(0.002),
            length_ratio: None,
            radius_ratio: None,
        });
        let report = lint_project(&proj).unwrap();
        let codes: Vec<&str> = report.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert!(codes.contains(&"DUPLICATE_SEGMENT"));
        assert!(codes.contains(&"UNCONNECTED_INTERSECTION"));
        assert!(codes.contains(&"BELOW_GROUND"));
    }
}
