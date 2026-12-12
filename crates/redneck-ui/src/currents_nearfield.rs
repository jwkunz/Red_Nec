//! 3D wire current color-mapping, current-envelope ribbons, animated phase playback,
//! and 2D/3D near-field E/H planar slice heatmaps, vector glyphs, and RF exposure contours.

use num_complex::Complex64;
use redneck_core::{SegmentSoA, Vec3};
use serde::{Deserialize, Serialize};

use crate::plots::Colormap;
use crate::viewport::Vertex3D;

/// Orientation of a 2D planar near-field slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlicePlane {
    Xy,
    Xz,
    Yz,
}

/// Specification of a rectangular near-field sampling slice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NearFieldSliceSpec {
    pub plane: SlicePlane,
    /// Coordinate along the plane normal (meters).
    pub offset_m: f64,
    pub u_min: f64,
    pub u_max: f64,
    pub v_min: f64,
    pub v_max: f64,
    pub nu: usize,
    pub nv: usize,
}

impl Default for NearFieldSliceSpec {
    fn default() -> Self {
        Self {
            plane: SlicePlane::Xz,
            offset_m: 0.0,
            u_min: -1.0,
            u_max: 1.0,
            v_min: -1.0,
            v_max: 1.0,
            nu: 21,
            nv: 21,
        }
    }
}

impl NearFieldSliceSpec {
    /// Generates the row-major 3D grid of observation points for the slice.
    pub fn sample_points(&self) -> Vec<[f64; 3]> {
        let nu = self.nu.max(2);
        let nv = self.nv.max(2);
        let mut pts = Vec::with_capacity(nu * nv);
        for iv in 0..nv {
            let fv = (iv as f64) / ((nv - 1) as f64);
            let v = self.v_min + fv * (self.v_max - self.v_min);
            for iu in 0..nu {
                let fu = (iu as f64) / ((nu - 1) as f64);
                let u = self.u_min + fu * (self.u_max - self.u_min);
                let p = match self.plane {
                    SlicePlane::Xy => [u, v, self.offset_m],
                    SlicePlane::Xz => [u, self.offset_m, v],
                    SlicePlane::Yz => [self.offset_m, u, v],
                };
                pts.push(p);
            }
        }
        pts
    }
}

/// Visual geometry for wire current magnitude/phase overlay.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CurrentOverlay {
    /// Color-mapped wire segment lines.
    pub colored_wires: Vec<Vertex3D>,
    /// 3D current-envelope ribbon lines perpendicular to each wire segment.
    pub envelope_ribbons: Vec<Vertex3D>,
    pub max_current_amps: f64,
}

/// Builds color-mapped wire segments and 3D current-envelope ribbons at animation phase `phase_rad`.
pub fn build_current_overlay(
    soa: &SegmentSoA,
    currents: &[Complex64],
    phase_rad: f64,
    ribbon_scale_m: f64,
    colormap: Colormap,
) -> CurrentOverlay {
    let n = soa.len().min(currents.len());
    if n == 0 {
        return CurrentOverlay::default();
    }
    let max_i = currents
        .iter()
        .take(n)
        .map(|c| c.norm())
        .fold(0.0_f64, f64::max)
        .max(1e-12);

    let (sp, cp) = phase_rad.sin_cos();
    let phase_rot = Complex64::new(cp, sp);

    let mut colored_wires = Vec::with_capacity(n * 2);
    let mut envelope_ribbons = Vec::with_capacity(n * 6);

    for (i, &cur) in currents.iter().enumerate().take(n) {
        let mag_norm = (cur.norm() / max_i) as f32;
        // Instantaneous current Re(I * exp(j * phase)) for animated phase playback
        let inst = (cur * phase_rot).re / max_i;
        let color = colormap.sample(mag_norm, 1.0);

        let p1 = soa.start(i);
        let p2 = soa.end(i);
        let c = soa.center(i);
        let u = soa.dir(i);

        colored_wires.push(Vertex3D {
            position: [p1.x as f32, p1.y as f32, p1.z as f32],
            color,
        });
        colored_wires.push(Vertex3D {
            position: [p2.x as f32, p2.y as f32, p2.z as f32],
            color,
        });

        // Choose stable normal vector perpendicular to wire direction
        let ref_axis = if u.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let normal = u.cross(ref_axis);
        let n_len = normal.norm().max(1e-9);
        let n_hat = normal.scale(1.0 / n_len);

        let offset = n_hat.scale(inst * ribbon_scale_m);
        let tip = c + offset;
        let tip_col = if inst >= 0.0 {
            [0.95, 0.85, 0.65, 0.95]
        } else {
            [0.85, 0.15, 0.15, 0.95]
        };
        envelope_ribbons.push(Vertex3D {
            position: [c.x as f32, c.y as f32, c.z as f32],
            color: tip_col,
        });
        envelope_ribbons.push(Vertex3D {
            position: [tip.x as f32, tip.y as f32, tip.z as f32],
            color: tip_col,
        });
    }

    CurrentOverlay {
        colored_wires,
        envelope_ribbons,
        max_current_amps: max_i,
    }
}

/// 2D/3D near-field heatmap quad mesh, vector glyphs, and RF exposure safety contour segments.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NearFieldSliceMesh {
    pub vertices: Vec<Vertex3D>,
    pub indices: Vec<u32>,
    pub vector_glyphs: Vec<Vertex3D>,
    /// Points exceeding the RF exposure threshold (e.g., FCC/ICNIRP W/m^2 limit).
    pub exposure_contour_points: Vec<[f32; 3]>,
    pub max_field_value: f64,
}

/// Builds a near-field heatmap mesh, vector glyphs, and RF exposure contour markers
/// from sampled `(position, field_mag, field_dir, power_density_w_per_m2)` tuples.
pub fn build_near_field_slice_mesh(
    nu: usize,
    nv: usize,
    samples: &[([f64; 3], f64, [f64; 3], f64)],
    exposure_limit_w_per_m2: f64,
    colormap: Colormap,
) -> NearFieldSliceMesh {
    if nu < 2 || nv < 2 || samples.len() < nu * nv {
        return NearFieldSliceMesh::default();
    }
    let max_val = samples
        .iter()
        .map(|s| s.1)
        .filter(|v| v.is_finite())
        .fold(0.0_f64, f64::max)
        .max(1e-12);

    let mut vertices = Vec::with_capacity(nu * nv);
    let mut vector_glyphs = Vec::new();
    let mut exposure_contour_points = Vec::new();

    let min_db = -40.0_f64;
    for (idx, &(pos, mag, dir, pwr)) in samples.iter().take(nu * nv).enumerate() {
        let ratio = (mag / max_val).max(1e-4);
        let db = 20.0 * ratio.log10();
        let norm = ((db - min_db) / (-min_db)).clamp(0.0, 1.0) as f32;
        let color = colormap.sample(norm, 0.72);
        let p32 = [pos[0] as f32, pos[1] as f32, pos[2] as f32];
        vertices.push(Vertex3D {
            position: p32,
            color,
        });

        if pwr >= exposure_limit_w_per_m2 {
            exposure_contour_points.push(p32);
        }

        // Decimate vector glyphs slightly for readability
        let iu = idx % nu;
        let iv = idx / nu;
        if iu.is_multiple_of(2) && iv.is_multiple_of(2) {
            let d_norm = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
                .sqrt()
                .max(1e-12);
            let scale = 0.08 * (norm as f64).max(0.15);
            let tip = [
                (pos[0] + dir[0] / d_norm * scale) as f32,
                (pos[1] + dir[1] / d_norm * scale) as f32,
                (pos[2] + dir[2] / d_norm * scale) as f32,
            ];
            let glyph_col = [0.95, 0.89, 0.77, 0.85];
            vector_glyphs.push(Vertex3D {
                position: p32,
                color: glyph_col,
            });
            vector_glyphs.push(Vertex3D {
                position: tip,
                color: glyph_col,
            });
        }
    }

    let mut indices = Vec::with_capacity((nu - 1) * (nv - 1) * 6);
    for iv in 0..(nv - 1) {
        for iu in 0..(nu - 1) {
            let a = (iv * nu + iu) as u32;
            let b = (iv * nu + iu + 1) as u32;
            let c = ((iv + 1) * nu + iu) as u32;
            let d = ((iv + 1) * nu + iu + 1) as u32;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    NearFieldSliceMesh {
        vertices,
        indices,
        vector_glyphs,
        exposure_contour_points,
        max_field_value: max_val,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use redneck_core::{ExprValue, ExprVec3, GeometryCommand, Project};

    #[test]
    fn builds_current_ribbons_and_near_field_slice() {
        let mut proj = Project::default();
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 5,
            start: ExprVec3::new(0.0, 0.0, -0.25),
            end: ExprVec3::new(0.0, 0.0, 0.25),
            radius: ExprValue::num(0.001),
            length_ratio: None,
            radius_ratio: None,
        });
        let soa = proj.compile_segments(300.0).unwrap();
        let currents = vec![
            Complex64::new(0.2, 0.0),
            Complex64::new(0.7, 0.1),
            Complex64::new(1.0, 0.0),
            Complex64::new(0.7, -0.1),
            Complex64::new(0.2, 0.0),
        ];
        let overlay = build_current_overlay(&soa, &currents, 0.0, 0.15, Colormap::CrimsonGold);
        assert_eq!(overlay.colored_wires.len(), 10);
        assert_eq!(overlay.envelope_ribbons.len(), 10);
        assert!((overlay.max_current_amps - 1.0).abs() < 1e-12);

        let spec = NearFieldSliceSpec {
            nu: 4,
            nv: 4,
            ..NearFieldSliceSpec::default()
        };
        let pts = spec.sample_points();
        assert_eq!(pts.len(), 16);
        let samples: Vec<_> = pts
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                (
                    p,
                    1.0 + i as f64,
                    [0.0, 0.0, 1.0],
                    if i == 5 { 15.0 } else { 1.0 },
                )
            })
            .collect();
        let mesh = build_near_field_slice_mesh(4, 4, &samples, 10.0, Colormap::CrimsonGold);
        assert_eq!(mesh.vertices.len(), 16);
        assert_eq!(mesh.indices.len(), 3 * 3 * 6);
        assert_eq!(mesh.exposure_contour_points.len(), 1);
        assert!(!mesh.vector_glyphs.is_empty());
    }
}
