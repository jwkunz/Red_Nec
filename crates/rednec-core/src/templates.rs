//! Built-in parametric antenna templates using typed Variables (Constant, Parameter, Equation).

use std::f64::consts::PI;

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::expr::{ExprValue, Variable};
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
            proj.parameters.insert(
                "len_wl".into(),
                Variable::parameter(
                    0.475,
                    0.35,
                    0.60,
                    false,
                    Some("lambda"),
                    Some("Total dipole electrical length"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.001, Some("lambda"), Some("Conductor radius ratio")),
            );
            proj.parameters.insert(
                "half_len".into(),
                Variable::equation(
                    "len_wl * lambda / 2",
                    Some("m"),
                    Some("Half dipole physical length"),
                ),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation(
                    "wire_rad_wl * lambda",
                    Some("m"),
                    Some("Conductor physical radius"),
                ),
            );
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
            proj.parameters.insert(
                "len_wl".into(),
                Variable::parameter(
                    0.475,
                    0.35,
                    0.60,
                    false,
                    Some("lambda"),
                    Some("Folded dipole electrical length"),
                ),
            );
            proj.parameters.insert(
                "spacing_wl".into(),
                Variable::parameter(
                    0.015,
                    0.005,
                    0.04,
                    false,
                    Some("lambda"),
                    Some("Parallel conductor spacing"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.001, Some("lambda"), Some("Conductor radius ratio")),
            );
            proj.parameters.insert(
                "half_len".into(),
                Variable::equation(
                    "len_wl * lambda / 2",
                    Some("m"),
                    Some("Half element length"),
                ),
            );
            proj.parameters.insert(
                "spacing".into(),
                Variable::equation(
                    "spacing_wl * lambda",
                    Some("m"),
                    Some("Conductor center-to-center spacing"),
                ),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Conductor radius")),
            );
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
            proj.parameters.insert(
                "rad_len_wl".into(),
                Variable::parameter(
                    0.24,
                    0.18,
                    0.32,
                    false,
                    Some("lambda"),
                    Some("Vertical radiator electrical length"),
                ),
            );
            proj.parameters.insert(
                "droop_deg".into(),
                Variable::parameter(
                    45.0,
                    0.0,
                    60.0,
                    true,
                    Some("deg"),
                    Some("Ground radial droop angle below horizontal"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.001, Some("lambda"), Some("Conductor radius ratio")),
            );
            proj.parameters.insert(
                "rad_len".into(),
                Variable::equation(
                    "rad_len_wl * lambda",
                    Some("m"),
                    Some("Radiator and radial physical length"),
                ),
            );
            proj.parameters.insert(
                "rad_horiz".into(),
                Variable::equation(
                    "rad_len * Math.cos(rad(droop_deg))",
                    Some("m"),
                    Some("Horizontal projection of drooping radials"),
                ),
            );
            proj.parameters.insert(
                "rad_z".into(),
                Variable::equation(
                    "-rad_len * Math.sin(rad(droop_deg))",
                    Some("m"),
                    Some("Vertical drop of radial tips"),
                ),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Conductor radius")),
            );
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 15,
                start: ExprVec3::new(0.0, 0.0, 0.0),
                end: ExprVec3::new(0.0, 0.0, "rad_len"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            let radial_tips = [
                (ExprValue::expr("rad_horiz"), ExprValue::num(0.0)),
                (ExprValue::num(0.0), ExprValue::expr("rad_horiz")),
                (ExprValue::expr("-rad_horiz"), ExprValue::num(0.0)),
                (ExprValue::num(0.0), ExprValue::expr("-rad_horiz")),
            ];
            for (idx, (rx, ry)) in radial_tips.into_iter().enumerate() {
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (idx + 2) as u32,
                    segments: 11,
                    start: ExprVec3::new(0.0, 0.0, 0.0),
                    end: ExprVec3::new(rx, ry, "rad_z"),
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
            proj.parameters.insert(
                "ref_wl".into(),
                Variable::parameter(
                    0.504,
                    0.46,
                    0.56,
                    false,
                    Some("lambda"),
                    Some("Reflector electrical length"),
                ),
            );
            proj.parameters.insert(
                "drv_wl".into(),
                Variable::parameter(
                    0.472,
                    0.42,
                    0.52,
                    false,
                    Some("lambda"),
                    Some("Driven element electrical length"),
                ),
            );
            proj.parameters.insert(
                "dir_wl".into(),
                Variable::parameter(
                    0.440,
                    0.38,
                    0.48,
                    false,
                    Some("lambda"),
                    Some("Director electrical length"),
                ),
            );
            proj.parameters.insert(
                "sp_ref_wl".into(),
                Variable::parameter(
                    0.20,
                    0.12,
                    0.30,
                    false,
                    Some("lambda"),
                    Some("Reflector-to-driven boom spacing"),
                ),
            );
            proj.parameters.insert(
                "sp_dir_wl".into(),
                Variable::parameter(
                    0.18,
                    0.10,
                    0.30,
                    false,
                    Some("lambda"),
                    Some("Driven-to-director boom spacing"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.0015, Some("lambda"), Some("Element wire radius ratio")),
            );
            proj.parameters.insert(
                "ref_half".into(),
                Variable::equation(
                    "ref_wl * lambda / 2",
                    Some("m"),
                    Some("Reflector half length"),
                ),
            );
            proj.parameters.insert(
                "drv_half".into(),
                Variable::equation("drv_wl * lambda / 2", Some("m"), Some("Driven half length")),
            );
            proj.parameters.insert(
                "dir_half".into(),
                Variable::equation(
                    "dir_wl * lambda / 2",
                    Some("m"),
                    Some("Director half length"),
                ),
            );
            proj.parameters.insert(
                "sp_ref".into(),
                Variable::equation("sp_ref_wl * lambda", Some("m"), Some("Reflector X offset")),
            );
            proj.parameters.insert(
                "sp_dir".into(),
                Variable::equation("sp_dir_wl * lambda", Some("m"), Some("Director X offset")),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Element radius")),
            );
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
            proj.parameters.insert(
                "tau".into(),
                Variable::parameter(
                    0.85,
                    0.75,
                    0.94,
                    false,
                    Some("ratio"),
                    Some("LPDA geometric scale factor tau"),
                ),
            );
            proj.parameters.insert(
                "sigma".into(),
                Variable::parameter(
                    0.14,
                    0.08,
                    0.22,
                    false,
                    Some("lambda"),
                    Some("LPDA relative spacing factor sigma"),
                ),
            );
            proj.parameters.insert(
                "h1_wl".into(),
                Variable::parameter(
                    0.26,
                    0.22,
                    0.32,
                    true,
                    Some("lambda"),
                    Some("Longest element half-length"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.0015, Some("lambda"), Some("Element wire radius ratio")),
            );
            proj.parameters.insert(
                "h1".into(),
                Variable::equation("h1_wl * lambda", Some("m"), Some("Element 1 half-length")),
            );
            proj.parameters.insert(
                "h2".into(),
                Variable::equation("h1 * tau", Some("m"), Some("Element 2 half-length")),
            );
            proj.parameters.insert(
                "h3".into(),
                Variable::equation("h2 * tau", Some("m"), Some("Element 3 half-length")),
            );
            proj.parameters.insert(
                "h4".into(),
                Variable::equation("h3 * tau", Some("m"), Some("Element 4 half-length")),
            );
            proj.parameters.insert(
                "x2".into(),
                Variable::equation("4 * sigma * h1", Some("m"), Some("Element 2 X position")),
            );
            proj.parameters.insert(
                "x3".into(),
                Variable::equation(
                    "x2 + 4 * sigma * h2",
                    Some("m"),
                    Some("Element 3 X position"),
                ),
            );
            proj.parameters.insert(
                "x4".into(),
                Variable::equation(
                    "x3 + 4 * sigma * h3",
                    Some("m"),
                    Some("Element 4 X position"),
                ),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Element radius")),
            );
            let elem_defs = [
                (ExprValue::num(0.0), "h1"),
                (ExprValue::expr("x2"), "h2"),
                (ExprValue::expr("x3"), "h3"),
                (ExprValue::expr("x4"), "h4"),
            ];
            for (idx, (x_expr, h_name)) in elem_defs.into_iter().enumerate() {
                let tag = (idx + 1) as u32;
                proj.geometry.push(GeometryCommand::Wire {
                    tag,
                    segments: 11,
                    start: ExprVec3::new(x_expr.clone(), format!("-{h_name}").as_str(), 0.0),
                    end: ExprVec3::new(x_expr, h_name, 0.0),
                    radius: ExprValue::expr("wire_rad"),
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
            }
            proj.excitations.push(Excitation::VoltageSource {
                tag: 4,
                segment: 6,
                voltage: Complex64::new(1.0, 0.0),
            });
        }
        AntennaTemplate::QuadLoop => {
            proj.name = format!("Full-Wave Quad Loop ({f:.1} MHz)");
            proj.parameters.insert(
                "perim_wl".into(),
                Variable::parameter(
                    1.024,
                    0.90,
                    1.15,
                    false,
                    Some("lambda"),
                    Some("Total square loop perimeter"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.001, Some("lambda"), Some("Conductor radius ratio")),
            );
            proj.parameters.insert(
                "half_side".into(),
                Variable::equation(
                    "perim_wl * lambda / 8",
                    Some("m"),
                    Some("Half of one square side"),
                ),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Conductor radius")),
            );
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
            proj.parameters.insert(
                "side_wl".into(),
                Variable::parameter(
                    0.345,
                    0.28,
                    0.42,
                    false,
                    Some("lambda"),
                    Some("Equilateral triangle side length"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.001, Some("lambda"), Some("Conductor radius ratio")),
            );
            proj.parameters.insert(
                "half_side".into(),
                Variable::equation("side_wl * lambda / 2", Some("m"), Some("Half base width")),
            );
            proj.parameters.insert(
                "height".into(),
                Variable::equation(
                    "side_wl * lambda * Math.sqrt(3) / 2",
                    Some("m"),
                    Some("Triangle apex height"),
                ),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Conductor radius")),
            );
            let pts = [
                (ExprValue::expr("-half_side"), ExprValue::num(0.0)),
                (ExprValue::expr("half_side"), ExprValue::num(0.0)),
                (ExprValue::num(0.0), ExprValue::expr("height")),
            ];
            for i in 0..3 {
                let (y1, z1) = pts[i].clone();
                let (y2, z2) = pts[(i + 1) % 3].clone();
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (i + 1) as u32,
                    segments: 11,
                    start: ExprVec3::new(0.0, y1, z1),
                    end: ExprVec3::new(0.0, y2, z2),
                    radius: ExprValue::expr("wire_rad"),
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
            proj.parameters.insert(
                "spacing_wl".into(),
                Variable::parameter(
                    0.24,
                    0.18,
                    0.30,
                    false,
                    Some("lambda"),
                    Some("Turn-to-turn pitch spacing"),
                ),
            );
            proj.parameters.insert(
                "turns".into(),
                Variable::constant(4.0, Some("turns"), Some("Number of helical turns")),
            );
            proj.parameters.insert(
                "stem_wl".into(),
                Variable::constant(0.04, Some("lambda"), Some("Feed stem height above ground")),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.002, Some("lambda"), Some("Conductor radius ratio")),
            );
            proj.parameters.insert(
                "helix_rad".into(),
                Variable::equation(
                    "lambda / (2 * Math.PI)",
                    Some("m"),
                    Some("Axial-mode helix radius (C = lambda)"),
                ),
            );
            proj.parameters.insert(
                "spacing".into(),
                Variable::equation("spacing_wl * lambda", Some("m"), Some("Turn pitch")),
            );
            proj.parameters.insert(
                "total_len".into(),
                Variable::equation("spacing * turns", Some("m"), Some("Total axial length")),
            );
            proj.parameters.insert(
                "stem_h".into(),
                Variable::equation("stem_wl * lambda", Some("m"), Some("Feed stem height")),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Conductor radius")),
            );
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 3,
                start: ExprVec3::new("helix_rad", 0.0, 0.0),
                end: ExprVec3::new("helix_rad", 0.0, "stem_h"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.geometry.push(GeometryCommand::Helix {
                tag: 2,
                segments: 48,
                spacing: ExprValue::expr("spacing"),
                total_length: ExprValue::expr("total_len"),
                radius_x_start: ExprValue::expr("helix_rad"),
                radius_y_start: ExprValue::expr("helix_rad"),
                radius_x_end: ExprValue::expr("helix_rad"),
                radius_y_end: ExprValue::expr("helix_rad"),
                wire_radius: ExprValue::expr("wire_rad"),
            });
            proj.geometry.push(GeometryCommand::Transform {
                tag_increment: 0,
                repeat_count: 0,
                rotate_deg: ExprVec3::new(0.0, 0.0, 0.0),
                translate: ExprVec3::new(0.0, 0.0, "stem_h"),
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
            proj.parameters.insert(
                "disc_r_wl".into(),
                Variable::parameter(
                    0.17,
                    0.12,
                    0.24,
                    false,
                    Some("lambda"),
                    Some("Top disc radius in wavelengths"),
                ),
            );
            proj.parameters.insert(
                "cone_len_wl".into(),
                Variable::parameter(
                    0.26,
                    0.20,
                    0.35,
                    false,
                    Some("lambda"),
                    Some("Conical skirt spoke length"),
                ),
            );
            proj.parameters.insert(
                "gap_wl".into(),
                Variable::constant(0.015, Some("lambda"), Some("Feed gap height")),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.0015, Some("lambda"), Some("Spoke radius ratio")),
            );
            proj.parameters.insert(
                "disc_r".into(),
                Variable::equation("disc_r_wl * lambda", Some("m"), Some("Top disc radius")),
            );
            proj.parameters.insert(
                "cone_r".into(),
                Variable::equation(
                    "cone_len_wl * lambda * 0.5",
                    Some("m"),
                    Some("Cone base radius (60 deg flare)"),
                ),
            );
            proj.parameters.insert(
                "cone_z".into(),
                Variable::equation(
                    "-cone_len_wl * lambda * Math.sqrt(3) / 2",
                    Some("m"),
                    Some("Cone base Z coordinate"),
                ),
            );
            proj.parameters.insert(
                "gap".into(),
                Variable::equation("gap_wl * lambda", Some("m"), Some("Feed stem height")),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Spoke radius")),
            );
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: 3,
                start: ExprVec3::new(0.0, 0.0, 0.0),
                end: ExprVec3::new(0.0, 0.0, "gap"),
                radius: ExprValue::expr("wire_rad"),
                length_ratio: None,
                radius_ratio: None,
            });
            for i in 0..6 {
                let a = (i as f64) * 2.0 * PI / 6.0;
                let ca = a.cos();
                let sa = a.sin();
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (2 + i) as u32,
                    segments: 5,
                    start: ExprVec3::new(0.0, 0.0, "gap"),
                    end: ExprVec3::new(
                        format!("disc_r * ({ca:.6})").as_str(),
                        format!("disc_r * ({sa:.6})").as_str(),
                        "gap",
                    ),
                    radius: ExprValue::expr("wire_rad"),
                    length_ratio: None,
                    radius_ratio: None,
                });
                proj.geometry.push(GeometryCommand::Wire {
                    tag: (10 + i) as u32,
                    segments: 7,
                    start: ExprVec3::new(0.0, 0.0, 0.0),
                    end: ExprVec3::new(
                        format!("cone_r * ({ca:.6})").as_str(),
                        format!("cone_r * ({sa:.6})").as_str(),
                        "cone_z",
                    ),
                    radius: ExprValue::expr("wire_rad"),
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
            proj.parameters.insert(
                "len_wl".into(),
                Variable::parameter(
                    0.472,
                    0.38,
                    0.56,
                    false,
                    Some("lambda"),
                    Some("Dipole element electrical length"),
                ),
            );
            proj.parameters.insert(
                "spacing_wl".into(),
                Variable::parameter(
                    0.50,
                    0.25,
                    0.85,
                    false,
                    Some("lambda"),
                    Some("Element-to-element spacing"),
                ),
            );
            proj.parameters.insert(
                "wire_rad_wl".into(),
                Variable::constant(0.001, Some("lambda"), Some("Conductor radius ratio")),
            );
            proj.parameters.insert(
                "half_len".into(),
                Variable::equation(
                    "len_wl * lambda / 2",
                    Some("m"),
                    Some("Half element length"),
                ),
            );
            proj.parameters.insert(
                "spacing".into(),
                Variable::equation("spacing_wl * lambda", Some("m"), Some("Array spacing")),
            );
            proj.parameters.insert(
                "wire_rad".into(),
                Variable::equation("wire_rad_wl * lambda", Some("m"), Some("Conductor radius")),
            );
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
    fn all_templates_compile_cleanly_with_typed_variables() {
        for info in list_templates() {
            let proj = build_template(info.id, info.default_freq_mhz);
            assert!(
                !proj.unlocked_parameters().is_empty(),
                "template {:?} should expose at least one unlocked parameter",
                info.id
            );
            let vars = proj.evaluate_variables(info.default_freq_mhz).unwrap();
            assert!(!vars.is_empty());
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
