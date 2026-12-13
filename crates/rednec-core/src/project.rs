//! Versioned `.rednec.json` project schema.

use std::collections::BTreeMap;

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::expr::{EvalContext, Variable};
use crate::geometry::{compile_geometry, GeometryCommand, SegmentSoA};
use crate::mesh::{SurfacePatch, TriMesh};

/// Current `.rednec.json` schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// Excitation definition (`EX` card equivalents).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Excitation {
    /// Applied E-field voltage source (`EX 0`).
    VoltageSource {
        tag: u32,
        segment: usize,
        voltage: Complex64,
    },
    /// Current-slope-discontinuity voltage source (`EX 5`).
    CurrentSlopeSource {
        tag: u32,
        segment: usize,
        voltage: Complex64,
    },
    /// Incident plane wave (`EX 1..3`).
    PlaneWave {
        theta_deg: f64,
        phi_deg: f64,
        eta_deg: f64,
        axial_ratio: f64,
    },
    /// Elementary current source (`EX 4`).
    ElementaryCurrent {
        position: [f64; 3],
        theta_deg: f64,
        phi_deg: f64,
        moment: f64,
    },
}

/// Lumped or distributed wire loading (`LD` card equivalents).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Load {
    SeriesRlc {
        tag: u32,
        seg_start: usize,
        seg_end: usize,
        r_ohm: f64,
        l_henry: f64,
        c_farad: f64,
    },
    ParallelRlc {
        tag: u32,
        seg_start: usize,
        seg_end: usize,
        r_ohm: f64,
        l_henry: f64,
        c_farad: f64,
    },
    FixedImpedance {
        tag: u32,
        seg_start: usize,
        seg_end: usize,
        z_ohm: Complex64,
    },
    Conductivity {
        tag: u32,
        seg_start: usize,
        seg_end: usize,
        sigma_s_per_m: f64,
    },
}

/// Two-wire transmission line connecting two segments (`TL`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransmissionLine {
    pub tag1: u32,
    pub seg1: usize,
    pub tag2: u32,
    pub seg2: usize,
    pub z0_ohm: f64,
    /// Physical length in meters (0.0 means straight-line distance between segments).
    pub length_m: f64,
    pub y1_shunt: Complex64,
    pub y2_shunt: Complex64,
    /// Crossed transmission line (180 deg phase reversal).
    #[serde(default)]
    pub crossed: bool,
}

/// General 2-port non-radiating admittance network (`NT`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TwoPortNetwork {
    pub tag1: u32,
    pub seg1: usize,
    pub tag2: u32,
    pub seg2: usize,
    pub y11: Complex64,
    pub y12: Complex64,
    pub y22: Complex64,
}

/// Ground environment specification (`GN` / `GD`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GroundModel {
    #[default]
    FreeSpace,
    Perfect,
    ReflectionCoefficient {
        eps_r: f64,
        sigma_s_per_m: f64,
    },
    SommerfeldNorton {
        eps_r: f64,
        sigma_s_per_m: f64,
    },
    RadialScreen {
        eps_r: f64,
        sigma_s_per_m: f64,
        num_radials: usize,
        radial_length_m: f64,
        radial_radius_m: f64,
    },
    TwoMediumCliff {
        eps_r_1: f64,
        sigma_1: f64,
        eps_r_2: f64,
        sigma_2: f64,
        cliff_distance_m: f64,
        cliff_height_m: f64,
    },
}

/// Frequency sweep definition (`FR`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencySpec {
    pub start_mhz: f64,
    pub step_mhz: f64,
    pub count: usize,
    #[serde(default)]
    pub multiplicative: bool,
}

impl Default for FrequencySpec {
    fn default() -> Self {
        Self {
            start_mhz: 146.0,
            step_mhz: 0.0,
            count: 1,
            multiplicative: false,
        }
    }
}

impl FrequencySpec {
    pub fn frequencies_mhz(&self) -> Vec<f64> {
        let n = self.count.max(1);
        (0..n)
            .map(|i| {
                if self.multiplicative {
                    self.start_mhz * self.step_mhz.powi(i as i32)
                } else {
                    self.start_mhz + self.step_mhz * (i as f64)
                }
            })
            .collect()
    }
}

/// NEC-4 dielectric insulation sheath on wire segments (`IS` card).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsulatedSheath {
    pub tag: u32,
    pub seg_start: usize,
    pub seg_end: usize,
    pub eps_r: f64,
    pub sigma_s_per_m: f64,
    /// Outer radius of the dielectric sheath in meters (must exceed wire radius).
    pub outer_radius_m: f64,
}

fn default_mu_r() -> f64 {
    1.0
}

fn default_z0_ohm() -> f64 {
    50.0
}

fn default_unit_voltage() -> Complex64 {
    Complex64::new(1.0, 0.0)
}

/// User-defined custom electromagnetic material.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomMaterial {
    pub name: String,
    pub eps_r: f64,
    #[serde(default = "default_mu_r")]
    pub mu_r: f64,
    #[serde(default)]
    pub sigma_s_per_m: f64,
    #[serde(default)]
    pub description: String,
}

/// Termination / excitation mode of a network port for S-parameter and driven analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortMode {
    #[default]
    Driving,
    Absorbing,
    Short,
    Open,
}

/// Network port boundary condition attached to a wire element/segment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Port {
    pub name: String,
    pub tag: u32,
    pub segment: usize,
    #[serde(default)]
    pub mode: PortMode,
    #[serde(default = "default_z0_ohm")]
    pub z0_ohm: f64,
    #[serde(default = "default_unit_voltage")]
    pub voltage: Complex64,
}

/// Field monitor boundary condition for near-field or far-field observation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FieldMonitor {
    NearFieldSlice {
        name: String,
        plane: String,
        offset_m: f64,
        span_m: f64,
        resolution: usize,
    },
    NearFieldPoint {
        name: String,
        position: [f64; 3],
    },
    FarFieldCut {
        name: String,
        cut_plane: String,
        fixed_angle_deg: f64,
        step_deg: f64,
    },
}

/// Top-level versioned `.rednec.json` project document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub comments: Vec<String>,
    #[serde(default)]
    pub frequency: FrequencySpec,
    #[serde(default, alias = "variables")]
    pub parameters: BTreeMap<String, Variable>,
    #[serde(default)]
    pub geometry: Vec<GeometryCommand>,
    #[serde(default)]
    pub patches: Vec<SurfacePatch>,
    #[serde(default)]
    pub meshes: Vec<TriMesh>,
    #[serde(default)]
    pub excitations: Vec<Excitation>,
    #[serde(default)]
    pub loads: Vec<Load>,
    #[serde(default)]
    pub sheaths: Vec<InsulatedSheath>,
    #[serde(default)]
    pub custom_materials: Vec<CustomMaterial>,
    #[serde(default)]
    pub ports: Vec<Port>,
    #[serde(default)]
    pub field_monitors: Vec<FieldMonitor>,
    #[serde(default)]
    pub transmission_lines: Vec<TransmissionLine>,
    #[serde(default)]
    pub networks: Vec<TwoPortNetwork>,
    #[serde(default)]
    pub ground: GroundModel,
    #[serde(default)]
    pub extended_kernel: bool,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            name: "Untitled Antenna".to_string(),
            description: String::new(),
            comments: Vec::new(),
            frequency: FrequencySpec::default(),
            parameters: BTreeMap::new(),
            geometry: Vec::new(),
            patches: Vec::new(),
            meshes: Vec::new(),
            excitations: Vec::new(),
            loads: Vec::new(),
            sheaths: Vec::new(),
            custom_materials: Vec::new(),
            ports: Vec::new(),
            field_monitors: Vec::new(),
            transmission_lines: Vec::new(),
            networks: Vec::new(),
            ground: GroundModel::FreeSpace,
            extended_kernel: false,
        }
    }
}

impl Project {
    /// Evaluates all typed variables and returns their resolved scalar values at `freq_mhz`.
    pub fn evaluate_variables(&self, freq_mhz: f64) -> Result<BTreeMap<String, f64>, CoreError> {
        let mut ctx = EvalContext::with_frequency_mhz(freq_mhz);
        ctx.resolve_variables(&self.parameters)?;
        let mut out = BTreeMap::new();
        for name in self.parameters.keys() {
            if let Some(&v) = ctx.vars.get(name) {
                out.insert(name.clone(), v);
            }
        }
        Ok(out)
    }

    /// Returns all unlocked [`VariableKind::Parameter`] entries as `(name, value, min, max)`.
    pub fn unlocked_parameters(&self) -> Vec<(String, f64, f64, f64)> {
        self.parameters
            .iter()
            .filter_map(|(k, v)| {
                v.as_unlocked_parameter()
                    .map(|(val, min, max)| (k.clone(), val, min, max))
            })
            .collect()
    }

    /// Evaluates variables and compiles geometry into a `SegmentSoA` at `freq_mhz`.
    pub fn compile_segments(&self, freq_mhz: f64) -> Result<SegmentSoA, CoreError> {
        let mut ctx = EvalContext::with_frequency_mhz(freq_mhz);
        ctx.resolve_variables(&self.parameters)?;
        compile_geometry(&self.geometry, &ctx.vars)
    }

    /// Serializes the project to pretty-printed `.rednec.json`.
    pub fn to_json_pretty(&self) -> Result<String, CoreError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Deserializes and validates schema version from `.rednec.json`.
    pub fn from_json(json: &str) -> Result<Self, CoreError> {
        let proj: Self = serde_json::from_str(json)?;
        if proj.schema_version == 0 || proj.schema_version > SCHEMA_VERSION {
            return Err(CoreError::UnsupportedSchemaVersion {
                found: proj.schema_version,
                supported: SCHEMA_VERSION,
            });
        }
        Ok(proj)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::ExprValue;
    use crate::geometry::ExprVec3;

    #[test]
    fn project_json_roundtrip_and_compile() {
        let mut proj = Project {
            name: "Half-Wave Dipole".into(),
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 5.0,
                count: 3,
                multiplicative: false,
            },
            ..Project::default()
        };
        proj.parameters.insert(
            "half_len".into(),
            Variable::equation("0.2375 * lambda", Some("m"), Some("Dipole half length")),
        );
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 11,
            start: ExprVec3::new(0.0, 0.0, "-half_len"),
            end: ExprVec3::new(0.0, 0.0, "half_len"),
            radius: ExprValue::num(0.001),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 6,
            voltage: Complex64::new(1.0, 0.0),
        });

        let json = proj.to_json_pretty().unwrap();
        let parsed = Project::from_json(&json).unwrap();
        assert_eq!(parsed, proj);
        assert_eq!(
            parsed.frequency.frequencies_mhz(),
            vec![300.0, 305.0, 310.0]
        );

        let soa = parsed.compile_segments(300.0).unwrap();
        assert_eq!(soa.len(), 11);
        assert!((soa.zc[5]).abs() < 1e-12);
    }
}
