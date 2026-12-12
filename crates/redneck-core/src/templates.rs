//! Built-in parametric antenna templates.

use std::f64::consts::PI;

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::expr::{ExprValue, SPEED_OF_LIGHT};
use crate::geometry::{ExprVec3, GeometryCommand};
use crate::project::{Excitation, FrequencySpec, GroundModel, Project, TransmissionLine};

/// Identifier for a built-in parametric antenna template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntennaTemplate {
    HalfWaveDipole,
    FoldedDipole,
    MonopoleRadials,
    YagiUda3El,
    Lpda,
    QuadLoop,
    DeltaLoop,
    Helical,
    Discone,
    PhasedArray,
}

/// Metadata describing an available antenna template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateInfo {
    pub id: AntennaTemplate,
    pub name: &'static str,
    pub description: &'static str,
    pub default_freq_mhz: f64,
}

/// Lists all built-in parametric antenna templates.
pub fn list_templates() -> Vec<TemplateInfo> {
    vec![
        TemplateInfo {
            id: AntennaTemplate::HalfWaveDipole,
            name: "Half-Wave Dipole",
            description: "Center-fed resonant half-wave dipole in free space",
            default_freq_mhz: 146.0,
        },
        TemplateInfo {
            id: AntennaTemplate::FoldedDipole,
            name: "Folded Dipole",
            description: "Two-wire folded dipole with ~300 Ohm feedpoint impedance",
            default_freq_mhz: 146.0,
        },
        TemplateInfo {
            id: AntennaTemplate::MonopoleRadials,
            name: "Quarter-Wave Monopole with Radials",
            description: "Vertical quarter-wave radiator with 4 drooping ground radials",
            default_freq_mhz: 146.0,
        },
        TemplateInfo {
            id: AntennaTemplate::YagiUda3El,
            name: "3-Element Yagi-Uda",
            description: "Directional beam with reflector, driven element, and director",
            default_freq_mhz: 146.0,
        },
        TemplateInfo {
            id: AntennaTemplate::Lpda,
            name: "Log-Periodic Dipole Array (LPDA)",
            description: "Wideband 4-element log-periodic array with crossed phase line",
            default_freq_mhz: 300.0,
        },
        TemplateInfo {
            id: AntennaTemplate::QuadLoop,
            name: "Full-Wave Quad Loop",
            description: "Square 1-wavelength loop antenna",
            default_freq_mhz: 146.0,
        },
        TemplateInfo {
            id: AntennaTemplate::DeltaLoop,
            name: "Full-Wave Delta Loop",
            description: "Equilateral triangular 1-wavelength loop antenna",
            default_freq_mhz: 146.0,
        },
        TemplateInfo {
            id: AntennaTemplate::Helical,
            name: "Axial-Mode Helical",
            description: "Circularly polarized axial-mode helix over ground plane",
            default_freq_mhz: 435.0,
        },
        TemplateInfo {
            id: AntennaTemplate::Discone,
            name: "Wideband Discone",
            description: "Top disc and 6-wire conical skirt wideband omnidirectional antenna",
            default_freq_mhz: 300.0,
        },
        TemplateInfo {
            id: AntennaTemplate::PhasedArray,
            name: "2-Element Broadside Phased Array",
            description: "Dual half-wave dipoles spaced 0.5 lambda fed in phase",
            default_freq_mhz: 146.0,
        },
    ]
}

/// Instantiates a parametric [`Project`] from a built-in [`AntennaTemplate`] at `freq_mhz`.
pub fn build_template(template: AntennaTemplate, freq_mhz: f64) -> Project {
    let f = if freq_mhz > 0.0 && freq_mhz.is_finite() {
        freq_mhz
    } else {
        146.0
    };
    let wl = SPEED_OF_LIGHT / (f * 1e6);
    let mut proj = Project {
        frequency: FrequencySpec {
            start_mhz: f,
            step_mhz: (f * 0.01).max(0.1),
            count: 5,
            multiplicative: false,
        },
        ..Project::default()
    };

    match template {
        AntennaTemplate::HalfWaveDipole => {
            proj.name = format!("Half-Wave Dipole ({f:.1} MHz)");
            proj.parameters
                .insert("half_len".into(), ExprValue::expr("0.2375 * lambda"));
            proj.parameters
                .insert("wire_rad".into(), ExprValue::expr("0.001 * lambda"));
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 21,
                start: ExprVec3::new(0.0, 0.0, "-half_len"),
                end: ExprVec3::new(0.0, 0.0, "half_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 11,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::FoldedDipole => {
            proj.name = format!("Folded Dipole ({f:.1} MHz)");
            proj.parameters
                .insert("half_len".into(), ExprValue::expr("0.2375 * lambda"));
            proj.parameters
                .insert("spacing".into(), ExprValue::expr("0.015 * lambda"));
            proj.parameters
                .insert("wire_rad".into(), ExprValue::expr("0.001 * lambda"));
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 19,
                start: ExprVec3::new(0.0, 0.0, "-half_len"),
                end: ExprVec3::new(0.0, 0.0, "half_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Wire {
                tag: 2,
                segments: 19,
                start: ExprVec3::new("spacing", 0.0, "-half_len"),
                end: ExprVec3::new("spacing", 0.0, "half_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Wire {
                tag: 3,
                segments: 3,
                start: ExprVec3::new(0.0, 0.0, "half_len"),
                end: ExprVec3::new("spacing", 0.0, "half_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Wire {
                tag: 4,
                segments: 3,
                start: ExprVec3::new(0.0, 0.0, "-half_len"),
                end: ExprVec3::new("spacing", 0.0, "-half_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 10,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::MonopoleRadials => {
            proj.name = format!("Quarter-Wave Monopole ({f:.1} MHz)");
            proj.parameters
                .insert("rad_len".into(), ExprValue::expr("0.24 * lambda"));
            proj.parameters
                .insert("wire_rad".into(), ExprValue::expr("0.001 * lambda"));
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 15,
                start: ExprVec3::new(0.0, 0.0, 0.0),
                end: ExprVec3::new(0.0, 0.0, "rad_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            for (idx, ang_deg) in [0.0_f64, 90.0, 180.0, 270.0].iter().enumerate() {
                let a = ang_deg.to_radians();
                let rx = 0.24 * wl * a.cos() * 0.707;
                let ry = 0.24 * wl * a.sin() * 0.707;
                let rz = -0.24 * wl * 0.707;
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (idx + 2) as u32,
                    segments: 11,
                    start: ExprVec3::new(0.0, 0.0, 0.0),
                    end: ExprVec3::new(rx, ry, rz),
                    radius: ExprValue::expr("wire_rad"),
                    length_ratio: None,
                    radius_ratio: None,
                });
            }
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 1,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::YagiUda3El => {
            proj.name = format!("3-Element Yagi-Uda ({f:.1} MHz)");
            proj.parameters
                .insert("ref_half".into(), ExprValue::expr("0.252 * lambda"));
            proj.parameters
                .insert("drv_half".into(), ExprValue::expr("0.236 * lambda"));
            proj.parameters
                .insert("dir_half".into(), ExprValue::expr("0.220 * lambda"));
            proj.parameters
                .insert("sp_ref".into(), ExprValue::expr("0.20 * lambda"));
            proj.parameters
                .insert("sp_dir".into(), ExprValue::expr("0.18 * lambda"));
            proj.parameters
                .insert("wire_rad".into(), ExprValue::expr("0.0015 * lambda"));
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 15,
                start: ExprVec3::new("-sp_ref", "-ref_half", 0.0),
                end: ExprVec3::new("-sp_ref", "ref_half", 0.0),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Wire {
                tag: 2,
                segments: 15,
                start: ExprVec3::new(0.0, "-drv_half", 0.0),
                end: ExprVec3::new(0.0, "drv_half", 0.0),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Wire {
                tag: 3,
                segments: 15,
                start: ExprVec3::new("sp_dir", "-dir_half", 0.0),
                end: ExprVec3::new("sp_dir", "dir_half", 0.0),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.excitations.push(Excitation::VoltageSource {
                tag: 2,
                segment: 8,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::Lpda => {
            proj.name = format!("4-Element LPDA ({f:.1} MHz)");
            let tau = 0.85_f64;
            let sigma = 0.14_f64;
            let mut x = 0.0_f64;
            let mut half_l = 0.26 * wl;
            for idx in 0..4 {
                let tag = (idx + 1) as u32;
                proj.geometry.push(GeometryCommand::Wire {
                    tag,
                    segments: 11,
                    start: ExprVec3::new(x, -half_l, 0.0),
                    end: ExprVec3::new(x, half_l, 0.0),
                    radius: ExprValue::num(0.0015 * wl),
                    length_ratio: None,
                    radius_ratio: None,
                });
                if idx > 0 {
                    proj.transmission_lines.push(TransmissionLine {
                        tag1: tag - 1,
                        seg1: 6,
                        tag2: tag,
                        seg2: 6,
                        z0_ohm: 200.0,
                        length_m: 0.0,
                        y1_shunt: Complex64::new(0.0, 0.0),
                        y2_shunt: Complex64::new(0.0, 0.0),
                        crossed: true,
                    });
                }
                x += 4.0 * sigma * half_l;
                half_l *= tau;
            }
            proj.excitations.push(Excitation::VoltageSource {
                tag: 4,
                segment: 6,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::QuadLoop => {
            proj.name = format!("Full-Wave Quad Loop ({f:.1} MHz)");
            proj.parameters
                .insert("half_side".into(), ExprValue::expr("0.128 * lambda"));
            proj.parameters
                .insert("wire_rad".into(), ExprValue::expr("0.001 * lambda"));
            let corners = [
                ("-half_side", "-half_side"),
                ("half_side", "-half_side"),
                ("half_side", "half_side"),
                ("-half_side", "half_side"),
            ];
            for i in 0..4 {
                let (y1, z1) = corners[i];
                let (y2, z2) = corners[(i + 1) % 4];
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (i + 1) as u32,
                    segments: 9,
                    start: ExprVec3::new(0.0, y1, z1),
                    end: ExprVec3::new(0.0, y2, z2),
                    radius: ExprValue::expr("wire_rad"),
                    length_ratio: None,
                    radius_ratio: None,
                });
            }
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 5,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::DeltaLoop => {
            proj.name = format!("Full-Wave Delta Loop ({f:.1} MHz)");
            let side = 0.345 * wl;
            let h = side * 3.0_f64.sqrt() * 0.5;
            let pts = [
                (0.0, -0.5 * side, 0.0),
                (0.0, 0.5 * side, 0.0),
                (0.0, 0.0, h),
            ];
            for i in 0..3 {
                let p1 = pts[i];
                let p2 = pts[(i + 1) % 3];
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (i + 1) as u32,
                    segments: 11,
                    start: ExprVec3::new(p1.0, p1.1, p1.2),
                    end: ExprVec3::new(p2.0, p2.1, p2.2),
                    radius: ExprValue::num(0.001 * wl),
                    length_ratio: None,
                    radius_ratio: None,
                });
            }
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 6,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::Helical => {
            proj.name = format!("Axial-Mode Helical ({f:.1} MHz)");
            proj.ground = GroundModel::Perfect;
            let rad = wl / (2.0 * PI);
            let spacing = 0.24 * wl;
            let turns = 4.0;
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 3,
                start: ExprVec3::new(rad, 0.0, 0.0),
                end: ExprVec3::new(rad, 0.0, 0.04 * wl),
                radius: ExprValue::num(0.002 * wl),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Helix {
                tag: 2,
                segments: 48,
                spacing: ExprValue::num(spacing),
                total_length: ExprValue::num(spacing * turns),
                radius_x_start: ExprValue::num(rad),
                radius_y_start: ExprValue::num(rad),
                radius_x_end: ExprValue::num(rad),
                radius_y_end: ExprValue::num(rad),
                wire_radius: ExprValue::num(0.002 * wl),
            });
            proj.geometry.push(GeometryCommand::Transform {
                tag_increment: 0,
                repeat_count: 0,
                rotate_deg: ExprVec3::new(0.0, 0.0, 0.0),
                translate: ExprVec3::new(0.0, 0.0, 0.04 * wl),
                start_tag: 2,
            });
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 1,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::Discone => {
            proj.name = format!("Wideband Discone ({f:.1} MHz)");
            let disc_r = 0.17 * wl;
            let cone_len = 0.26 * wl;
            let gap = 0.015 * wl;
            // Feed stem
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 3,
                start: ExprVec3::new(0.0, 0.0, 0.0),
                end: ExprVec3::new(0.0, 0.0, gap),
                radius: ExprValue::num(0.002 * wl),
                length_ratio: None,
                radius_ratio: None,
            });
            for i in 0..6 {
                let a = (i as f64) * 2.0 * PI / 6.0;
                // Top disc spoke
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (2 + i) as u32,
                    segments: 5,
                    start: ExprVec3::new(0.0, 0.0, gap),
                    end: ExprVec3::new(disc_r * a.cos(), disc_r * a.sin(), gap),
                    radius: ExprValue::num(0.0015 * wl),
                    length_ratio: None,
                    radius_ratio: None,
                });
                // Bottom cone spoke (60 deg flare)
                let cr = cone_len * 0.5;
                let cz = -cone_len * 0.866_025_4;
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (10 + i) as u32,
                    segments: 7,
                    start: ExprVec3::new(0.0, 0.0, 0.0),
                    end: ExprVec3::new(cr * a.cos(), cr * a.sin(), cz),
                    radius: ExprValue::num(0.0015 * wl),
                    length_ratio: None,
                    radius_ratio: None,
                });
            }
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 2,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::PhasedArray => {
            proj.name = format!("2-Element Phased Array ({f:.1} MHz)");
            proj.parameters
                .insert("half_len".into(), ExprValue::expr("0.236 * lambda"));
            proj.parameters
                .insert("spacing".into(), ExprValue::expr("0.5 * lambda"));
            proj.parameters
                .insert("wire_rad".into(), ExprValue::expr("0.001 * lambda"));
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 15,
                start: ExprVec3::new("-spacing / 2", 0.0, "-half_len"),
                end: ExprVec3::new("-spacing / 2", 0.0, "half_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Wire {
                tag: 2,
                segments: 15,
                start: ExprVec3::new("spacing / 2", 0.0, "-half_len"),
                end: ExprVec3::new("spacing / 2", 0.0, "half_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: 8,
                voltage: Complex64::new(1.0, 0.0),
            });
            proj.excitations.push(Excitation::VoltageSource {
                tag: 2,
                segment: 8,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
    }

    proj
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_templates_compile_cleanly() {
        for info in list_templates() {
            let proj = build_template(info.id, info.default_freq_mhz);
            let soa = proj.compile_segments(info.default_freq_mhz).unwrap();
            assert!(
                soa.len() >= 10,
                "template {:?} produced too few segments: {}",
                info.id,
                soa.len()
            );
            assert!(!proj.excitations.is_empty());
        }
    }
}
