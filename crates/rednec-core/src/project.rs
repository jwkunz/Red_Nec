//! Versioned `.rednec.json` project schema.

use std::collections::BTreeMap;

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::expr::{EvalContext, Variable};
use crate::geometry::{compile_geometry, GeometryCommand, SegmentSoA};
use crate::materials::{ConductorAssignment, ConductorMaterial, CustomMaterial, DielectricSlab};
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
    /// Optional dielectric loss tangent `tan(delta)`.
    #[serde(default)]
    pub tan_delta: f64,
    /// Optional named material from `Project::custom_materials` or built-in presets.
    #[serde(default)]
    pub material_name: Option<String>,
}

fn default_z0_ohm() -> f64 {
    50.0
}

fn default_unit_voltage() -> Complex64 {
    Complex64::new(1.0, 0.0)
}

fn default_one_f64() -> f64 {
    1.0
}

fn default_zero_complex() -> Complex64 {
    Complex64::new(0.0, 0.0)
}

/// Physical feed / geometry type of a network port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortKind {
    /// Standard delta-gap voltage/impedance port (`EX 0`).
    #[default]
    LumpedDeltaGap,
    /// Current-slope-discontinuity feed (`EX 5`).
    CurrentSlope,
    /// Coaxial / waveguide aperture feed with characteristic impedance.
    CoaxialFeed,
    /// Balanced differential port pair across two segments (`+V/2` and `-V/2`).
    DifferentialPair,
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
    /// Arbitrary complex load termination (`R + jX` plus optional series `L`/`C`).
    ComplexLoad,
}

/// Network port boundary condition attached to one (or two for differential) wire segments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Port {
    pub name: String,
    #[serde(default)]
    pub kind: PortKind,
    pub tag: u32,
    pub segment: usize,
    /// Optional negative-terminal tag for [`PortKind::DifferentialPair`].
    #[serde(default)]
    pub neg_tag: Option<u32>,
    /// Optional negative-terminal 1-based segment for [`PortKind::DifferentialPair`].
    #[serde(default)]
    pub neg_segment: Option<usize>,
    #[serde(default)]
    pub mode: PortMode,
    #[serde(default = "default_z0_ohm")]
    pub z0_ohm: f64,
    #[serde(default = "default_unit_voltage")]
    pub voltage: Complex64,
    /// Scalar amplitude weight applied to `voltage`.
    #[serde(default = "default_one_f64")]
    pub amplitude: f64,
    /// Phase shift in degrees applied to `voltage`.
    #[serde(default)]
    pub phase_deg: f64,
    /// Fixed complex termination impedance `R + jX` (Ohms) when `mode == PortMode::ComplexLoad`.
    #[serde(default = "default_zero_complex")]
    pub load_impedance: Complex64,
    /// Optional series inductance (Henries) when `mode == PortMode::ComplexLoad`.
    #[serde(default)]
    pub load_l_henry: f64,
    /// Optional series capacitance (Farads) when `mode == PortMode::ComplexLoad`.
    #[serde(default)]
    pub load_c_farad: f64,
}

impl Port {
    /// Creates a standard 50-Ohm driving lumped delta-gap port.
    pub fn driving(name: impl Into<String>, tag: u32, segment: usize, voltage: Complex64) -> Self {
        Self {
            name: name.into(),
            kind: PortKind::LumpedDeltaGap,
            tag,
            segment,
            neg_tag: None,
            neg_segment: None,
            mode: PortMode::Driving,
            z0_ohm: 50.0,
            voltage,
            amplitude: 1.0,
            phase_deg: 0.0,
            load_impedance: Complex64::new(0.0, 0.0),
            load_l_henry: 0.0,
            load_c_farad: 0.0,
        }
    }

    /// Computes the effective complex driving voltage including amplitude and phase weighting.
    pub fn effective_voltage(&self) -> Complex64 {
        let ph = self.phase_deg.to_radians();
        let rot = Complex64::new(ph.cos(), ph.sin());
        self.voltage * self.amplitude * rot
    }

    /// Computes the passive series termination impedance (Ohms) at `freq_mhz`, if any.
    pub fn termination_impedance(&self, freq_mhz: f64) -> Option<Complex64> {
        match self.mode {
            PortMode::Driving | PortMode::Short => None,
            PortMode::Absorbing => Some(Complex64::new(self.z0_ohm.max(0.0), 0.0)),
            PortMode::Open => Some(Complex64::new(1.0e9, 0.0)),
            PortMode::ComplexLoad => {
                let omega = 2.0 * std::f64::consts::PI * freq_mhz * 1e6;
                let mut x = self.load_impedance.im + omega * self.load_l_henry;
                if self.load_c_farad > 0.0 && omega > 0.0 {
                    x -= 1.0 / (omega * self.load_c_farad);
                }
                Some(Complex64::new(self.load_impedance.re, x))
            }
        }
    }
}

fn default_exposure_limit() -> f64 {
    10.0
}

/// Field monitor boundary condition for near-field, far-field, RCS, or current observation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FieldMonitor {
    /// 2D planar near-field E/H/Poynting slice with FCC/ICNIRP exposure threshold.
    NearFieldSlice {
        name: String,
        plane: String,
        offset_m: f64,
        span_m: f64,
        resolution: usize,
        #[serde(default = "default_exposure_limit")]
        exposure_limit_w_per_m2: f64,
    },
    /// 3D volumetric near-field E/H/Poynting box.
    NearFieldBox {
        name: String,
        center: [f64; 3],
        size: [f64; 3],
        resolution: [usize; 3],
        #[serde(default = "default_exposure_limit")]
        exposure_limit_w_per_m2: f64,
    },
    /// Single 3D point E/H probe.
    NearFieldPoint { name: String, position: [f64; 3] },
    /// 1D far-field azimuth or elevation polar cut with polarization decomposition.
    FarFieldCut {
        name: String,
        cut_plane: String,
        fixed_angle_deg: f64,
        step_deg: f64,
    },
    /// Full-sphere 3D far-field radiation pattern monitor.
    FarFieldSphere {
        name: String,
        theta_step_deg: f64,
        phi_step_deg: f64,
    },
    /// Bistatic / monostatic Radar Cross Section (RCS) monitor under plane-wave illumination.
    RcsMonitor {
        name: String,
        cut_plane: String,
        fixed_angle_deg: f64,
        step_deg: f64,
        incident_theta_deg: f64,
        incident_phi_deg: f64,
    },
    /// Wire segment current magnitude & phase monitor for a tag/segment range.
    CurrentMonitor {
        name: String,
        tag: u32,
        #[serde(default)]
        seg_start: usize,
        #[serde(default)]
        seg_end: usize,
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
    pub dielectric_slabs: Vec<DielectricSlab>,
    #[serde(default)]
    pub custom_materials: Vec<CustomMaterial>,
    #[serde(default)]
    pub conductor_materials: Vec<ConductorMaterial>,
    #[serde(default)]
    pub conductor_assignments: Vec<ConductorAssignment>,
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
            dielectric_slabs: Vec::new(),
            custom_materials: Vec::new(),
            conductor_materials: Vec::new(),
            conductor_assignments: Vec::new(),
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

    /// Returns configured [`Port`] entries, or synthesizes 50-Ohm ports from legacy
    /// voltage/current-slope excitations when `self.ports` is empty.
    pub fn effective_ports(&self) -> Vec<Port> {
        if !self.ports.is_empty() {
            return self.ports.clone();
        }
        let mut derived = Vec::new();
        for ex in &self.excitations {
            match ex {
                Excitation::VoltageSource {
                    tag,
                    segment,
                    voltage,
                } => {
                    let idx = derived.len() + 1;
                    derived.push(Port::driving(
                        format!("Port {idx}"),
                        *tag,
                        *segment,
                        *voltage,
                    ));
                }
                Excitation::CurrentSlopeSource {
                    tag,
                    segment,
                    voltage,
                } => {
                    let idx = derived.len() + 1;
                    let mut p = Port::driving(format!("Port {idx}"), *tag, *segment, *voltage);
                    p.kind = PortKind::CurrentSlope;
                    derived.push(p);
                }
                _ => {}
            }
        }
        derived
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
