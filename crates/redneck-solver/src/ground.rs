//! Ground models: PEC, Fresnel reflection coefficient, Sommerfeld-Norton with
//! interpolated Norton surface-wave tables, radial-wire ground screen, and two-medium cliff.

use std::f64::consts::PI;

use num_complex::Complex64;
use redneck_core::{GroundModel, Vec3, SPEED_OF_LIGHT};

use crate::mom::{EPS0, MU0};

/// Complex relative permittivity `eps_tilde = eps_r - j * sigma / (omega * eps0)`.
#[inline]
pub fn complex_permittivity(eps_r: f64, sigma: f64, omega: f64) -> Complex64 {
    Complex64::new(eps_r, -sigma / (omega * EPS0))
}

/// Fresnel reflection coefficients `(R_v (TM), R_h (TE))` for grazing angle `sin_psi`, `cos_psi`.
#[inline]
pub fn fresnel_reflection(
    eps_tilde: Complex64,
    sin_psi: f64,
    cos_psi: f64,
) -> (Complex64, Complex64) {
    let sin_p = Complex64::new(sin_psi.clamp(0.0, 1.0), 0.0);
    let cos2 = cos_psi * cos_psi;
    let root = (eps_tilde - Complex64::new(cos2, 0.0)).sqrt();

    // TM (vertical polarization): R_v = (eps_tilde * sin(psi) - root) / (eps_tilde * sin(psi) + root)
    let rv_num = eps_tilde * sin_p - root;
    let rv_den = eps_tilde * sin_p + root;
    let rv = if rv_den.norm_sqr() > 1e-30 {
        rv_num / rv_den
    } else {
        Complex64::new(-1.0, 0.0)
    };

    // TE (horizontal polarization): R_h = (sin(psi) - root) / (sin(psi) + root)
    let rh_num = sin_p - root;
    let rh_den = sin_p + root;
    let rh = if rh_den.norm_sqr() > 1e-30 {
        rh_num / rh_den
    } else {
        Complex64::new(-1.0, 0.0)
    };

    (rv, rh)
}

/// Precomputed lookup table for the Sommerfeld-Norton attenuation function `F(w)`
/// on a 2D polar grid in numerical distance `|w|` and `arg(w)`.
#[derive(Debug, Clone)]
pub struct SommerfeldTable {
    pub eps_tilde: Complex64,
    pub k0: f64,
    /// Log-spaced `|w|` grid points.
    r_grid: Vec<f64>,
    /// `arg(w)` grid points in `[-pi, pi]`.
    phi_grid: Vec<f64>,
    /// Row-major `F(w)` values `[r_idx * n_phi + phi_idx]`.
    values: Vec<Complex64>,
}

impl SommerfeldTable {
    /// Builds an interpolated Sommerfeld-Norton table for the given ground parameters.
    pub fn build(eps_r: f64, sigma: f64, freq_mhz: f64) -> Self {
        let omega = 2.0 * PI * freq_mhz * 1e6;
        let k0 = omega / SPEED_OF_LIGHT;
        let eps_tilde = complex_permittivity(eps_r, sigma, omega);

        let n_r = 32;
        let n_phi = 33;
        let mut r_grid = Vec::with_capacity(n_r);
        for i in 0..n_r {
            let t = (i as f64) / ((n_r - 1) as f64);
            // |w| from 1e-3 to 1e2
            r_grid.push(10.0_f64.powf(-3.0 + 5.0 * t));
        }
        let mut phi_grid = Vec::with_capacity(n_phi);
        for j in 0..n_phi {
            let t = (j as f64) / ((n_phi - 1) as f64);
            phi_grid.push(-PI + 2.0 * PI * t);
        }

        let mut values = Vec::with_capacity(n_r * n_phi);
        for &r in &r_grid {
            for &phi in &phi_grid {
                let w = Complex64::from_polar(r, phi);
                values.push(norton_attenuation_exact(w));
            }
        }

        Self {
            eps_tilde,
            k0,
            r_grid,
            phi_grid,
            values,
        }
    }

    /// Evaluates `F(w)` via bilinear interpolation on the precomputed table,
    /// falling back to the analytical asymptotic form outside the table range.
    pub fn eval_f(&self, w: Complex64) -> Complex64 {
        let r = w.norm();
        if r < 1e-3 {
            return norton_attenuation_exact(w);
        }
        if r > 1e2 {
            // Asymptotic expansion: F(w) ~ -1/(2w) - 3/(4w^2)
            let inv_w = Complex64::new(1.0, 0.0) / w;
            return -0.5 * inv_w - 0.75 * inv_w * inv_w;
        }
        let phi = w.arg();
        let n_r = self.r_grid.len();
        let n_phi = self.phi_grid.len();

        let log_r = r.log10();
        let u_r = ((log_r + 3.0) / 5.0 * ((n_r - 1) as f64)).clamp(0.0, (n_r - 1) as f64 - 1e-9);
        let i0 = u_r.floor() as usize;
        let i1 = (i0 + 1).min(n_r - 1);
        let fr = u_r - (i0 as f64);

        let u_p =
            ((phi + PI) / (2.0 * PI) * ((n_phi - 1) as f64)).clamp(0.0, (n_phi - 1) as f64 - 1e-9);
        let j0 = u_p.floor() as usize;
        let j1 = (j0 + 1).min(n_phi - 1);
        let fp = u_p - (j0 as f64);

        let v00 = self.values[i0 * n_phi + j0];
        let v01 = self.values[i0 * n_phi + j1];
        let v10 = self.values[i1 * n_phi + j0];
        let v11 = self.values[i1 * n_phi + j1];

        let v0 = v00 * (1.0 - fp) + v01 * fp;
        let v1 = v10 * (1.0 - fp) + v11 * fp;
        v0 * (1.0 - fr) + v1 * fr
    }
}

/// Evaluates the Norton surface-wave attenuation function `F(w) = 1 - j * sqrt(pi * w) * exp(-w) * erfc(j * sqrt(w))`
/// using a power series for small `|w|` and a continued fraction / asymptotic series for large `|w|`.
#[inline]
pub fn norton_attenuation_exact(w: Complex64) -> Complex64 {
    let r = w.norm();
    let j = Complex64::new(0.0, 1.0);
    if r < 1e-6 {
        return Complex64::new(1.0, 0.0) - j * (PI * w).sqrt();
    }
    if r > 12.0 {
        // Asymptotic expansion for large numerical distance
        let inv_w = Complex64::new(1.0, 0.0) / w;
        let mut sum = Complex64::new(0.0, 0.0);
        let mut term = -0.5 * inv_w;
        for n in 1..=6 {
            sum += term;
            term *= (2 * n + 1) as f64 * 0.5 * inv_w;
        }
        return sum;
    }
    // Continued fraction for w_faddeeva(z) = exp(-z^2) * erfc(-j * z) with z = -sqrt(w)
    // F(w) = 1 - j * sqrt(pi * w) * w_faddeeva(-sqrt(w))
    // Using 16-term Laplace continued fraction for erfcx-like evaluation on moderate |w|
    // and convergent Taylor series for |w| <= 4.0.
    if r <= 4.0 {
        // exp(-w) * erfc(j*sqrt(w)) = exp(-w) * (1 - erf(j*sqrt(w)))
        // erf(j*s) = (2j/sqrt(pi)) * sum_{n=0}^inf s^(2n+1) / (n! * (2n+1))
        let s = w.sqrt();
        let mut erf_series = Complex64::new(0.0, 0.0);
        let mut w_pow = s;
        let mut fact = 1.0;
        for n in 0..24 {
            if n > 0 {
                fact *= n as f64;
                w_pow *= w;
            }
            erf_series += w_pow / (fact * ((2 * n + 1) as f64));
        }
        let erf_js = j * (2.0 / PI.sqrt()) * erf_series;
        let exp_mw = (-w).exp();
        Complex64::new(1.0, 0.0)
            - j * (PI * w).sqrt() * exp_mw * (Complex64::new(1.0, 0.0) - erf_js)
    } else {
        // Continued fraction: sqrt(pi) * z * exp(z^2) * erfc(z) = 1 / (1 + 1/(2z^2) / (1 + 2/(2z^2) / ...))
        // Here z = j * sqrt(w), so z^2 = -w.
        let mut cf = Complex64::new(0.0, 0.0);
        let two_z2 = -2.0 * w;
        for k in (1..=20).rev() {
            cf = Complex64::new(k as f64, 0.0) / (two_z2 + cf);
        }
        let frac = Complex64::new(1.0, 0.0) / (Complex64::new(1.0, 0.0) + cf);
        Complex64::new(1.0, 0.0) - frac
    }
}

/// Precomputed ground-model runtime evaluator attached to a single-frequency solve.
#[derive(Debug, Clone)]
pub enum GroundContext {
    FreeSpace,
    Perfect,
    ReflectionCoefficient {
        eps_tilde: Complex64,
    },
    SommerfeldNorton {
        table: SommerfeldTable,
    },
    RadialScreen {
        eps_tilde: Complex64,
        num_radials: usize,
        radial_length_m: f64,
        radial_radius_m: f64,
        k0: f64,
        omega: f64,
    },
    TwoMediumCliff {
        eps_tilde_1: Complex64,
        eps_tilde_2: Complex64,
        cliff_distance_m: f64,
        cliff_height_m: f64,
    },
}

impl GroundContext {
    /// Constructs a frequency-specific ground evaluator.
    pub fn new(model: &GroundModel, freq_mhz: f64) -> Self {
        let omega = 2.0 * PI * freq_mhz * 1e6;
        let k0 = omega / SPEED_OF_LIGHT;
        match model {
            GroundModel::FreeSpace => Self::FreeSpace,
            GroundModel::Perfect => Self::Perfect,
            GroundModel::ReflectionCoefficient {
                eps_r,
                sigma_s_per_m,
            } => Self::ReflectionCoefficient {
                eps_tilde: complex_permittivity(*eps_r, *sigma_s_per_m, omega),
            },
            GroundModel::SommerfeldNorton {
                eps_r,
                sigma_s_per_m,
            } => Self::SommerfeldNorton {
                table: SommerfeldTable::build(*eps_r, *sigma_s_per_m, freq_mhz),
            },
            GroundModel::RadialScreen {
                eps_r,
                sigma_s_per_m,
                num_radials,
                radial_length_m,
                radial_radius_m,
            } => Self::RadialScreen {
                eps_tilde: complex_permittivity(*eps_r, *sigma_s_per_m, omega),
                num_radials: *num_radials,
                radial_length_m: *radial_length_m,
                radial_radius_m: *radial_radius_m,
                k0,
                omega,
            },
            GroundModel::TwoMediumCliff {
                eps_r_1,
                sigma_1,
                eps_r_2,
                sigma_2,
                cliff_distance_m,
                cliff_height_m,
            } => Self::TwoMediumCliff {
                eps_tilde_1: complex_permittivity(*eps_r_1, *sigma_1, omega),
                eps_tilde_2: complex_permittivity(*eps_r_2, *sigma_2, omega),
                cliff_distance_m: *cliff_distance_m,
                cliff_height_m: *cliff_height_m,
            },
        }
    }

    pub fn is_free_space(&self) -> bool {
        matches!(self, Self::FreeSpace)
    }

    /// Computes effective `(R_v (vertical/TM), R_h (horizontal/TE))` reflection multipliers
    /// for an interaction between observation point `obs` and source point `src`.
    ///
    /// Convention: for PEC ground, `R_v = +1.0`, `R_h = -1.0`.
    #[inline]
    pub fn image_reflection(&self, obs: Vec3, src: Vec3) -> (Complex64, Complex64) {
        match self {
            Self::FreeSpace => (Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0)),
            Self::Perfect => (Complex64::new(1.0, 0.0), Complex64::new(-1.0, 0.0)),
            Self::ReflectionCoefficient { eps_tilde } => {
                let (sin_psi, cos_psi, _) = specular_angles(obs, src);
                fresnel_reflection(*eps_tilde, sin_psi, cos_psi)
            }
            Self::SommerfeldNorton { table } => {
                let (sin_psi, cos_psi, r_img) = specular_angles(obs, src);
                let (rv_fresnel, rh_fresnel) =
                    fresnel_reflection(table.eps_tilde, sin_psi, cos_psi);
                // Norton numerical distance w = -j * k0 * r_img / (2 * eps_tilde) * (sin(psi) + 1/sqrt(eps_tilde))^2
                let inv_sqrt_eps = Complex64::new(1.0, 0.0) / table.eps_tilde.sqrt();
                let term = Complex64::new(sin_psi, 0.0) + inv_sqrt_eps;
                let w = Complex64::new(0.0, -0.5 * table.k0 * r_img) * term * term;
                let f_w = table.eval_f(w);
                let rv = rv_fresnel + (Complex64::new(1.0, 0.0) - rv_fresnel) * f_w;
                (rv, rh_fresnel)
            }
            Self::RadialScreen {
                eps_tilde,
                num_radials,
                radial_length_m,
                radial_radius_m,
                k0,
                omega,
            } => {
                let (sin_psi, cos_psi, _) = specular_angles(obs, src);
                let rho_mid = (0.5 * (obs.x + src.x)).hypot(0.5 * (obs.y + src.y));
                if *num_radials > 0 && rho_mid <= *radial_length_m {
                    // Wait's radial-wire screen parallel surface impedance approximation
                    let d = (2.0 * PI * rho_mid.max(1e-3)) / (*num_radials as f64);
                    let a = (*radial_radius_m).max(1e-5);
                    let z_screen = Complex64::new(
                        0.0,
                        *omega * MU0 * d / (2.0 * PI) * (d / (2.0 * PI * a)).max(1.0).ln(),
                    );
                    let z_ground = Complex64::new(crate::mom::ETA0, 0.0) / eps_tilde.sqrt();
                    let z_eff = (z_screen * z_ground) / (z_screen + z_ground);
                    let eta_ratio = Complex64::new(crate::mom::ETA0, 0.0) / z_eff;
                    let eps_eff = eta_ratio * eta_ratio;
                    let _ = k0;
                    fresnel_reflection(eps_eff, sin_psi, cos_psi)
                } else {
                    fresnel_reflection(*eps_tilde, sin_psi, cos_psi)
                }
            }
            Self::TwoMediumCliff {
                eps_tilde_1,
                eps_tilde_2,
                cliff_distance_m,
                cliff_height_m,
            } => {
                let (sin_psi, cos_psi, _) = specular_angles(obs, src);
                let rho_spec = specular_rho(obs, src);
                let eps = if rho_spec > *cliff_distance_m {
                    let _ = cliff_height_m;
                    *eps_tilde_2
                } else {
                    *eps_tilde_1
                };
                fresnel_reflection(eps, sin_psi, cos_psi)
            }
        }
    }
}

/// Mirrors a 3D point across the `z = 0` ground plane.
#[inline]
pub fn mirror_z(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.y, -p.z)
}

#[inline]
fn specular_angles(obs: Vec3, src: Vec3) -> (f64, f64, f64) {
    let dx = obs.x - src.x;
    let dy = obs.y - src.y;
    let rho = dx.hypot(dy);
    let dz = (obs.z + src.z).abs();
    let r_img = rho.hypot(dz).max(1e-9);
    (dz / r_img, rho / r_img, r_img)
}

#[inline]
fn specular_rho(obs: Vec3, src: Vec3) -> f64 {
    let z1 = obs.z.abs();
    let z2 = src.z.abs();
    let denom = z1 + z2;
    let t = if denom > 1e-12 { z1 / denom } else { 0.5 };
    let sx = obs.x + t * (src.x - obs.x);
    let sy = obs.y + t * (src.y - obs.y);
    sx.hypot(sy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pec_fresnel_limits_match_image_theory() {
        let high_cond = complex_permittivity(1.0, 1e9, 2.0 * PI * 300e6);
        let (rv, rh) = fresnel_reflection(high_cond, 0.5, 0.866_025_4);
        assert!((rv - Complex64::new(1.0, 0.0)).norm() < 1e-3);
        assert!((rh - Complex64::new(-1.0, 0.0)).norm() < 1e-3);
    }

    #[test]
    fn sommerfeld_table_interpolates_accurately() {
        let table = SommerfeldTable::build(13.0, 0.005, 14.0);
        let w = Complex64::new(0.5, -0.5);
        let exact = norton_attenuation_exact(w);
        let interp = table.eval_f(w);
        assert!(
            (exact - interp).norm() < 0.05,
            "exact={exact}, interp={interp}"
        );
    }
}
