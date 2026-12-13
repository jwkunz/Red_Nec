//! Dielectric, dispersive, magnetic/ferrite, and anisotropic electromagnetic material models
//! plus built-in RF substrate and soil presets.

use std::f64::consts::PI;

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::geometry::Vec3;

const EPS0: f64 = 8.854_187_812_8e-12;

fn default_mu_r() -> f64 {
    1.0
}

/// Frequency-dependent complex permittivity dispersion model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DispersionModel {
    /// Frequency-independent permittivity `eps_r` with optional `tan_delta` and `sigma`.
    #[default]
    Constant,
    /// Single-pole Debye relaxation: `eps(w) = eps_inf + delta_eps / (1 + j * w * tau)`.
    Debye {
        eps_inf: f64,
        delta_eps: f64,
        /// Relaxation time constant in seconds.
        tau_s: f64,
    },
    /// Single-pole Lorentz resonance:
    /// `eps(w) = eps_inf + delta_eps * w0^2 / (w0^2 - w^2 + j * gamma * w)`.
    Lorentz {
        eps_inf: f64,
        delta_eps: f64,
        /// Resonant frequency in GHz.
        f0_ghz: f64,
        /// Damping linewidth in GHz.
        gamma_ghz: f64,
    },
}

/// Diagonal anisotropic permittivity and permeability tensor in Cartesian `(x, y, z)` coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AnisotropyTensor {
    pub diag_eps_r: [f64; 3],
    pub diag_mu_r: [f64; 3],
}

/// Electromagnetic dielectric / magnetic / dispersive / anisotropic material definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomMaterial {
    pub name: String,
    pub eps_r: f64,
    #[serde(default = "default_mu_r")]
    pub mu_r: f64,
    /// Imaginary magnetic permeability loss component `mu_r''` (`mu_tilde = mu_r - j * mu_r_imag`).
    #[serde(default)]
    pub mu_r_imag: f64,
    /// Dielectric loss tangent `tan(delta)`.
    #[serde(default)]
    pub tan_delta: f64,
    /// Static ohmic conductivity in S/m.
    #[serde(default)]
    pub sigma_s_per_m: f64,
    #[serde(default)]
    pub dispersion: DispersionModel,
    #[serde(default)]
    pub anisotropy: Option<AnisotropyTensor>,
    #[serde(default)]
    pub description: String,
}

impl CustomMaterial {
    /// Evaluates the complex relative permittivity `eps_tilde(f)` at `freq_mhz`.
    pub fn complex_eps_r(&self, freq_mhz: f64) -> Complex64 {
        let freq_hz = (freq_mhz.max(1e-6)) * 1e6;
        let omega = 2.0 * PI * freq_hz;
        let base = match self.dispersion {
            DispersionModel::Constant => Complex64::new(self.eps_r.max(1.0), 0.0),
            DispersionModel::Debye {
                eps_inf,
                delta_eps,
                tau_s,
            } => {
                let denom = Complex64::new(1.0, omega * tau_s.max(0.0));
                Complex64::new(eps_inf.max(1.0), 0.0) + Complex64::new(delta_eps, 0.0) / denom
            }
            DispersionModel::Lorentz {
                eps_inf,
                delta_eps,
                f0_ghz,
                gamma_ghz,
            } => {
                let w0 = 2.0 * PI * f0_ghz.max(1e-6) * 1e9;
                let g = 2.0 * PI * gamma_ghz.max(1e-6) * 1e9;
                let denom = Complex64::new(w0 * w0 - omega * omega, g * omega);
                Complex64::new(eps_inf.max(1.0), 0.0)
                    + Complex64::new(delta_eps * w0 * w0, 0.0) / denom
            }
        };
        let loss_tan = -base.re.abs() * self.tan_delta.max(0.0);
        let loss_cond = -self.sigma_s_per_m.max(0.0) / (omega * EPS0);
        Complex64::new(base.re, base.im + loss_tan + loss_cond)
    }

    /// Evaluates the complex relative permeability `mu_tilde = mu_r - j * mu_r_imag`.
    pub fn complex_mu_r(&self, _freq_mhz: f64) -> Complex64 {
        Complex64::new(self.mu_r.max(1e-4), -self.mu_r_imag.max(0.0))
    }

    /// Evaluates directional effective complex permittivity along unit vector `dir`.
    pub fn effective_eps_r_along(&self, dir: Vec3, freq_mhz: f64) -> Complex64 {
        let iso = self.complex_eps_r(freq_mhz);
        if let Some(aniso) = self.anisotropy {
            let norm_sq = dir.dot(dir).max(1e-12);
            let ux2 = dir.x * dir.x / norm_sq;
            let uy2 = dir.y * dir.y / norm_sq;
            let uz2 = dir.z * dir.z / norm_sq;
            let proj_re =
                aniso.diag_eps_r[0] * ux2 + aniso.diag_eps_r[1] * uy2 + aniso.diag_eps_r[2] * uz2;
            let scale = if self.eps_r.abs() > 1e-9 {
                proj_re / self.eps_r
            } else {
                1.0
            };
            Complex64::new(proj_re.max(1.0), iso.im * scale.abs())
        } else {
            iso
        }
    }

    /// Evaluates directional effective complex permeability along unit vector `dir`.
    pub fn effective_mu_r_along(&self, dir: Vec3, freq_mhz: f64) -> Complex64 {
        let iso = self.complex_mu_r(freq_mhz);
        if let Some(aniso) = self.anisotropy {
            let norm_sq = dir.dot(dir).max(1e-12);
            let ux2 = dir.x * dir.x / norm_sq;
            let uy2 = dir.y * dir.y / norm_sq;
            let uz2 = dir.z * dir.z / norm_sq;
            let proj_re =
                aniso.diag_mu_r[0] * ux2 + aniso.diag_mu_r[1] * uy2 + aniso.diag_mu_r[2] * uz2;
            Complex64::new(proj_re.max(1e-4), iso.im)
        } else {
            iso
        }
    }
}

/// 3D axis-aligned dielectric / magnetic volume slab.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DielectricSlab {
    pub name: String,
    #[serde(default)]
    pub material_name: Option<String>,
    pub center: [f64; 3],
    pub size: [f64; 3],
    pub eps_r: f64,
    #[serde(default)]
    pub tan_delta: f64,
    #[serde(default = "default_mu_r")]
    pub mu_r: f64,
    #[serde(default)]
    pub mu_r_imag: f64,
}

impl DielectricSlab {
    /// Returns `true` if `pt` lies inside (or within `margin_m` of) the slab bounding box.
    pub fn contains_point(&self, pt: Vec3, margin_m: f64) -> bool {
        let hx = 0.5 * self.size[0].abs() + margin_m;
        let hy = 0.5 * self.size[1].abs() + margin_m;
        let hz = 0.5 * self.size[2].abs() + margin_m;
        (pt.x - self.center[0]).abs() <= hx
            && (pt.y - self.center[1]).abs() <= hy
            && (pt.z - self.center[2]).abs() <= hz
    }
}

/// Returns the built-in library of standard RF substrates, soils, and ferrite presets.
pub fn standard_dielectric_presets() -> Vec<CustomMaterial> {
    vec![
        CustomMaterial {
            name: "Air".into(),
            eps_r: 1.0,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0,
            sigma_s_per_m: 0.0,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "Vacuum / free-space air".into(),
        },
        CustomMaterial {
            name: "FR4".into(),
            eps_r: 4.4,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.02,
            sigma_s_per_m: 0.0,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "Standard FR-4 fiberglass epoxy PCB substrate".into(),
        },
        CustomMaterial {
            name: "Rogers RO4350B".into(),
            eps_r: 3.48,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0037,
            sigma_s_per_m: 0.0,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "Low-loss hydrocarbon ceramic RF laminate".into(),
        },
        CustomMaterial {
            name: "PTFE (Teflon)".into(),
            eps_r: 2.1,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0002,
            sigma_s_per_m: 0.0,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "Ultra-low-loss fluoropolymer insulation".into(),
        },
        CustomMaterial {
            name: "Alumina (96%)".into(),
            eps_r: 9.8,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0004,
            sigma_s_per_m: 0.0,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "High-permittivity microwave ceramic substrate".into(),
        },
        CustomMaterial {
            name: "Dry Earth".into(),
            eps_r: 4.0,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0,
            sigma_s_per_m: 0.001,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "Dry sandy / rocky soil".into(),
        },
        CustomMaterial {
            name: "Average Earth".into(),
            eps_r: 13.0,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0,
            sigma_s_per_m: 0.005,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "Typical NEC-2/NEC-4 average ground".into(),
        },
        CustomMaterial {
            name: "Wet Earth".into(),
            eps_r: 25.0,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0,
            sigma_s_per_m: 0.02,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "High-moisture fertile ground".into(),
        },
        CustomMaterial {
            name: "Seawater".into(),
            eps_r: 81.0,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0,
            sigma_s_per_m: 5.0,
            dispersion: DispersionModel::Debye {
                eps_inf: 4.9,
                delta_eps: 76.1,
                tau_s: 8.3e-12,
            },
            anisotropy: None,
            description: "Dispersive saline ocean water (Debye + 5 S/m)".into(),
        },
        CustomMaterial {
            name: "NiZn Ferrite (Mix 43)".into(),
            eps_r: 12.0,
            mu_r: 15.0,
            mu_r_imag: 25.0,
            tan_delta: 0.005,
            sigma_s_per_m: 1e-5,
            dispersion: DispersionModel::Constant,
            anisotropy: None,
            description: "Lossy HF/VHF ferrite suppressor material".into(),
        },
    ]
}

/// Looks up a dielectric material by name (case-insensitive) in `custom` first, then built-in presets.
pub fn resolve_dielectric_material(
    name: &str,
    custom: &[CustomMaterial],
) -> Option<CustomMaterial> {
    if let Some(m) = custom.iter().find(|m| m.name.eq_ignore_ascii_case(name)) {
        return Some(m.clone());
    }
    standard_dielectric_presets()
        .into_iter()
        .find(|m| m.name.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_dispersion_ferrite_and_anisotropy_evaluate_properly() {
        let presets = standard_dielectric_presets();
        assert!(presets.len() >= 10);

        let fr4 = resolve_dielectric_material("FR4", &[]).unwrap();
        let eps_fr4 = fr4.complex_eps_r(1000.0);
        assert!((eps_fr4.re - 4.4).abs() < 1e-9);
        assert!((eps_fr4.im + 4.4 * 0.02).abs() < 1e-9);

        let sea = resolve_dielectric_material("Seawater", &[]).unwrap();
        let eps_low = sea.complex_eps_r(10.0);
        let eps_high = sea.complex_eps_r(20_000.0);
        assert!(
            eps_low.re > eps_high.re,
            "Debye permittivity should roll off at high GHz"
        );

        let ferrite = resolve_dielectric_material("NiZn Ferrite (Mix 43)", &[]).unwrap();
        let mu = ferrite.complex_mu_r(100.0);
        assert!(mu.re > 10.0 && mu.im < -10.0);

        let aniso = CustomMaterial {
            name: "Sapphire".into(),
            eps_r: 9.4,
            mu_r: 1.0,
            mu_r_imag: 0.0,
            tan_delta: 0.0001,
            sigma_s_per_m: 0.0,
            dispersion: DispersionModel::Constant,
            anisotropy: Some(AnisotropyTensor {
                diag_eps_r: [9.4, 9.4, 11.6],
                diag_mu_r: [1.0, 1.0, 1.0],
            }),
            description: "Uniaxial sapphire".into(),
        };
        let ez = aniso.effective_eps_r_along(Vec3::new(0.0, 0.0, 1.0), 1000.0);
        let ex = aniso.effective_eps_r_along(Vec3::new(1.0, 0.0, 0.0), 1000.0);
        assert!((ez.re - 11.6).abs() < 1e-9);
        assert!((ex.re - 9.4).abs() < 1e-9);
    }
}
