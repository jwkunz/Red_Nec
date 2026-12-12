//! Geometry AST (GW, GA, GH, GX, GM, GS) and Structure-of-Arrays (SoA) segment compiler.

use std::collections::HashMap;
use std::ops::{Add, Sub};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::expr::ExprValue;

/// 3D Cartesian vector in meters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn dist(self, other: Self) -> f64 {
        (self - other).norm()
    }

    /// Rotates a point by Euler angles (degrees) in NEC GM order: X, then Y, then Z.
    pub fn rotate_xyz_deg(self, rot_deg: [f64; 3]) -> Self {
        let (sx, cx) = rot_deg[0].to_radians().sin_cos();
        let (sy, cy) = rot_deg[1].to_radians().sin_cos();
        let (sz, cz) = rot_deg[2].to_radians().sin_cos();

        // Rotate around X
        let y1 = self.y * cx - self.z * sx;
        let z1 = self.y * sx + self.z * cx;
        let x1 = self.x;

        // Rotate around Y
        let x2 = x1 * cy + z1 * sy;
        let z2 = -x1 * sy + z1 * cy;
        let y2 = y1;

        // Rotate around Z
        let x3 = x2 * cz - y2 * sz;
        let y3 = x2 * sz + y2 * cz;
        Self::new(x3, y3, z2)
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

/// Parametric 3D point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExprVec3 {
    pub x: ExprValue,
    pub y: ExprValue,
    pub z: ExprValue,
}

impl ExprVec3 {
    pub fn new(x: impl Into<ExprValue>, y: impl Into<ExprValue>, z: impl Into<ExprValue>) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
            z: z.into(),
        }
    }

    pub fn eval(&self, vars: &HashMap<String, f64>) -> Result<Vec3, CoreError> {
        Ok(Vec3::new(
            self.x.eval(vars)?,
            self.y.eval(vars)?,
            self.z.eval(vars)?,
        ))
    }
}

/// Geometry construction commands corresponding to NEC geometry cards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GeometryCommand {
    /// Straight wire (`GW`) with optional segment length/radius taper (`GC`).
    Wire {
        tag: u32,
        segments: usize,
        start: ExprVec3,
        end: ExprVec3,
        radius: ExprValue,
        #[serde(default)]
        length_ratio: Option<ExprValue>,
        #[serde(default)]
        radius_ratio: Option<ExprValue>,
    },
    /// Circular wire arc in the X-Z plane (`GA`).
    Arc {
        tag: u32,
        segments: usize,
        arc_radius: ExprValue,
        start_angle_deg: ExprValue,
        end_angle_deg: ExprValue,
        wire_radius: ExprValue,
    },
    /// Helix or spiral along the Z axis (`GH`).
    Helix {
        tag: u32,
        segments: usize,
        spacing: ExprValue,
        total_length: ExprValue,
        radius_x_start: ExprValue,
        radius_y_start: ExprValue,
        radius_x_end: ExprValue,
        radius_y_end: ExprValue,
        wire_radius: ExprValue,
    },
    /// Coordinate rotation and translation (`GM`), optionally creating copies.
    Transform {
        tag_increment: u32,
        repeat_count: usize,
        rotate_deg: ExprVec3,
        translate: ExprVec3,
        #[serde(default)]
        start_tag: u32,
    },
    /// Planar reflection across coordinate planes (`GX`).
    Reflect {
        tag_increment: u32,
        reflect_x: bool,
        reflect_y: bool,
        reflect_z: bool,
    },
    /// Uniform geometry scaling (`GS`).
    Scale { factor: ExprValue },
}

/// SIMD/GPU-friendly Structure-of-Arrays (SoA) representation of compiled wire segments.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SegmentSoA {
    pub x1: Vec<f64>,
    pub y1: Vec<f64>,
    pub z1: Vec<f64>,
    pub x2: Vec<f64>,
    pub y2: Vec<f64>,
    pub z2: Vec<f64>,
    pub xc: Vec<f64>,
    pub yc: Vec<f64>,
    pub zc: Vec<f64>,
    pub dx: Vec<f64>,
    pub dy: Vec<f64>,
    pub dz: Vec<f64>,
    pub length: Vec<f64>,
    pub radius: Vec<f64>,
    pub tag: Vec<u32>,
    /// 1-based segment index within its tag (NEC convention).
    pub seg_in_tag: Vec<usize>,
}

impl SegmentSoA {
    pub fn len(&self) -> usize {
        self.x1.len()
    }

    pub fn is_empty(&self) -> bool {
        self.x1.is_empty()
    }

    pub fn start(&self, idx: usize) -> Vec3 {
        Vec3::new(self.x1[idx], self.y1[idx], self.z1[idx])
    }

    pub fn end(&self, idx: usize) -> Vec3 {
        Vec3::new(self.x2[idx], self.y2[idx], self.z2[idx])
    }

    pub fn center(&self, idx: usize) -> Vec3 {
        Vec3::new(self.xc[idx], self.yc[idx], self.zc[idx])
    }

    pub fn dir(&self, idx: usize) -> Vec3 {
        Vec3::new(self.dx[idx], self.dy[idx], self.dz[idx])
    }

    /// Pushes a single segment and derives midpoint, length, and unit direction.
    pub fn push_segment(
        &mut self,
        p1: Vec3,
        p2: Vec3,
        radius: f64,
        tag: u32,
        seg_in_tag: usize,
    ) -> Result<(), CoreError> {
        let diff = p2.sub(p1);
        let len = diff.norm();
        if len <= 0.0 || !len.is_finite() {
            return Err(CoreError::InvalidGeometry(
                "zero-length or non-finite wire segment".to_string(),
            ));
        }
        if radius <= 0.0 || !radius.is_finite() {
            return Err(CoreError::InvalidGeometry(
                "wire radius must be positive and finite".to_string(),
            ));
        }
        let mid = p1.add(p2).scale(0.5);
        let dir = diff.scale(1.0 / len);

        self.x1.push(p1.x);
        self.y1.push(p1.y);
        self.z1.push(p1.z);
        self.x2.push(p2.x);
        self.y2.push(p2.y);
        self.z2.push(p2.z);
        self.xc.push(mid.x);
        self.yc.push(mid.y);
        self.zc.push(mid.z);
        self.dx.push(dir.x);
        self.dy.push(dir.y);
        self.dz.push(dir.z);
        self.length.push(len);
        self.radius.push(radius);
        self.tag.push(tag);
        self.seg_in_tag.push(seg_in_tag);
        Ok(())
    }

    /// Resolves a NEC (tag, segment_in_tag) pair (1-based) to a 0-based global segment index.
    /// If `tag == 0`, `seg_in_tag` is treated as a 1-based absolute segment index.
    pub fn resolve_segment_index(&self, tag: u32, seg_in_tag: usize) -> Option<usize> {
        if seg_in_tag == 0 {
            return None;
        }
        if tag == 0 {
            let idx = seg_in_tag - 1;
            (idx < self.len()).then_some(idx)
        } else {
            (0..self.len()).find(|&i| self.tag[i] == tag && self.seg_in_tag[i] == seg_in_tag)
        }
    }

    fn recompute_derived(&mut self, idx: usize) {
        let p1 = self.start(idx);
        let p2 = self.end(idx);
        let diff = p2.sub(p1);
        let len = diff.norm();
        let mid = p1.add(p2).scale(0.5);
        let dir = if len > 0.0 {
            diff.scale(1.0 / len)
        } else {
            Vec3::default()
        };
        self.xc[idx] = mid.x;
        self.yc[idx] = mid.y;
        self.zc[idx] = mid.z;
        self.dx[idx] = dir.x;
        self.dy[idx] = dir.y;
        self.dz[idx] = dir.z;
        self.length[idx] = len;
    }
}

/// Compiles a list of geometry commands into a flat `SegmentSoA`.
pub fn compile_geometry(
    commands: &[GeometryCommand],
    vars: &HashMap<String, f64>,
) -> Result<SegmentSoA, CoreError> {
    let mut soa = SegmentSoA::default();

    for cmd in commands {
        match cmd {
            GeometryCommand::Wire {
                tag,
                segments,
                start,
                end,
                radius,
                length_ratio,
                radius_ratio,
            } => {
                if *segments == 0 {
                    return Err(CoreError::InvalidGeometry(
                        "wire must have at least 1 segment".to_string(),
                    ));
                }
                let p1 = start.eval(vars)?;
                let p2 = end.eval(vars)?;
                let r0 = radius.eval(vars)?;
                let rdel = match length_ratio {
                    Some(v) => v.eval(vars)?,
                    None => 1.0,
                };
                let rrad = match radius_ratio {
                    Some(v) => v.eval(vars)?,
                    None => 1.0,
                };
                if rdel <= 0.0 || rrad <= 0.0 {
                    return Err(CoreError::InvalidGeometry(
                        "taper ratios must be positive".to_string(),
                    ));
                }

                let n = *segments;
                let total_weight = if (rdel - 1.0).abs() < 1e-12 {
                    n as f64
                } else {
                    (1.0 - rdel.powi(n as i32)) / (1.0 - rdel)
                };

                let mut t_acc = 0.0;
                let mut cur_r = r0;
                let dir = p2.sub(p1);
                for k in 0..n {
                    let w = rdel.powi(k as i32) / total_weight;
                    let t_next = (t_acc + w).min(1.0);
                    let sp1 = p1.add(dir.scale(t_acc));
                    let sp2 = p1.add(dir.scale(t_next));
                    soa.push_segment(sp1, sp2, cur_r, *tag, k + 1)?;
                    t_acc = t_next;
                    cur_r *= rrad;
                }
            }
            GeometryCommand::Arc {
                tag,
                segments,
                arc_radius,
                start_angle_deg,
                end_angle_deg,
                wire_radius,
            } => {
                if *segments == 0 {
                    return Err(CoreError::InvalidGeometry(
                        "arc must have at least 1 segment".to_string(),
                    ));
                }
                let ra = arc_radius.eval(vars)?;
                let a1 = start_angle_deg.eval(vars)?.to_radians();
                let a2 = end_angle_deg.eval(vars)?.to_radians();
                let rw = wire_radius.eval(vars)?;
                let da = (a2 - a1) / (*segments as f64);
                for k in 0..*segments {
                    let t1 = a1 + da * (k as f64);
                    let t2 = a1 + da * ((k + 1) as f64);
                    let p1 = Vec3::new(ra * t1.cos(), 0.0, ra * t1.sin());
                    let p2 = Vec3::new(ra * t2.cos(), 0.0, ra * t2.sin());
                    soa.push_segment(p1, p2, rw, *tag, k + 1)?;
                }
            }
            GeometryCommand::Helix {
                tag,
                segments,
                spacing,
                total_length,
                radius_x_start,
                radius_y_start,
                radius_x_end,
                radius_y_end,
                wire_radius,
            } => {
                if *segments == 0 {
                    return Err(CoreError::InvalidGeometry(
                        "helix must have at least 1 segment".to_string(),
                    ));
                }
                let s = spacing.eval(vars)?;
                let hl = total_length.eval(vars)?;
                if s.abs() < 1e-15 || hl.abs() < 1e-15 {
                    return Err(CoreError::InvalidGeometry(
                        "helix spacing and total_length must be non-zero".to_string(),
                    ));
                }
                let rx1 = radius_x_start.eval(vars)?;
                let ry1 = radius_y_start.eval(vars)?;
                let rx2 = radius_x_end.eval(vars)?;
                let ry2 = radius_y_end.eval(vars)?;
                let rw = wire_radius.eval(vars)?;

                let turns = hl / s;
                let total_angle = 2.0 * std::f64::consts::PI * turns;
                let point_at = |frac: f64| {
                    let ang = total_angle * frac;
                    let rx = rx1 + (rx2 - rx1) * frac;
                    let ry = ry1 + (ry2 - ry1) * frac;
                    Vec3::new(rx * ang.cos(), ry * ang.sin(), hl * frac)
                };
                for k in 0..*segments {
                    let f1 = (k as f64) / (*segments as f64);
                    let f2 = ((k + 1) as f64) / (*segments as f64);
                    soa.push_segment(point_at(f1), point_at(f2), rw, *tag, k + 1)?;
                }
            }
            GeometryCommand::Transform {
                tag_increment,
                repeat_count,
                rotate_deg,
                translate,
                start_tag,
            } => {
                let rot = rotate_deg.eval(vars)?;
                let tr = translate.eval(vars)?;
                let rot_arr = [rot.x, rot.y, rot.z];
                let indices: Vec<usize> = (0..soa.len())
                    .filter(|&i| *start_tag == 0 || soa.tag[i] >= *start_tag)
                    .collect();

                if *repeat_count == 0 {
                    // Move in place
                    for idx in indices {
                        let p1 = soa.start(idx).rotate_xyz_deg(rot_arr).add(tr);
                        let p2 = soa.end(idx).rotate_xyz_deg(rot_arr).add(tr);
                        soa.x1[idx] = p1.x;
                        soa.y1[idx] = p1.y;
                        soa.z1[idx] = p1.z;
                        soa.x2[idx] = p2.x;
                        soa.y2[idx] = p2.y;
                        soa.z2[idx] = p2.z;
                        soa.recompute_derived(idx);
                    }
                } else {
                    // Create repeat_count transformed copies
                    let mut prev_pts: Vec<(Vec3, Vec3, f64, u32, usize)> = indices
                        .iter()
                        .map(|&i| {
                            (
                                soa.start(i),
                                soa.end(i),
                                soa.radius[i],
                                soa.tag[i],
                                soa.seg_in_tag[i],
                            )
                        })
                        .collect();
                    for step in 1..=*repeat_count {
                        let mut next_pts = Vec::with_capacity(prev_pts.len());
                        for &(p1, p2, r, tag, seg_idx) in &prev_pts {
                            let np1 = p1.rotate_xyz_deg(rot_arr).add(tr);
                            let np2 = p2.rotate_xyz_deg(rot_arr).add(tr);
                            let new_tag = if tag > 0 {
                                tag + tag_increment * (step as u32)
                            } else {
                                0
                            };
                            soa.push_segment(np1, np2, r, new_tag, seg_idx)?;
                            next_pts.push((np1, np2, r, tag, seg_idx));
                        }
                        prev_pts = next_pts;
                    }
                }
            }
            GeometryCommand::Reflect {
                tag_increment,
                reflect_x,
                reflect_y,
                reflect_z,
            } => {
                let axes = [
                    (*reflect_x, Vec3::new(-1.0, 1.0, 1.0)),
                    (*reflect_y, Vec3::new(1.0, -1.0, 1.0)),
                    (*reflect_z, Vec3::new(1.0, 1.0, -1.0)),
                ];
                let mut plane_idx = 0u32;
                for (enabled, mult) in axes {
                    if !enabled {
                        continue;
                    }
                    plane_idx += 1;
                    let current_len = soa.len();
                    for i in 0..current_len {
                        let p1 = soa.start(i);
                        let p2 = soa.end(i);
                        let rp1 = Vec3::new(p1.x * mult.x, p1.y * mult.y, p1.z * mult.z);
                        let rp2 = Vec3::new(p2.x * mult.x, p2.y * mult.y, p2.z * mult.z);
                        let new_tag = if soa.tag[i] > 0 {
                            soa.tag[i] + tag_increment * plane_idx
                        } else {
                            0
                        };
                        soa.push_segment(rp1, rp2, soa.radius[i], new_tag, soa.seg_in_tag[i])?;
                    }
                }
            }
            GeometryCommand::Scale { factor } => {
                let f = factor.eval(vars)?;
                if f <= 0.0 || !f.is_finite() {
                    return Err(CoreError::InvalidGeometry(
                        "scale factor must be positive and finite".to_string(),
                    ));
                }
                for i in 0..soa.len() {
                    soa.x1[i] *= f;
                    soa.y1[i] *= f;
                    soa.z1[i] *= f;
                    soa.x2[i] *= f;
                    soa.y2[i] *= f;
                    soa.z2[i] *= f;
                    soa.radius[i] *= f;
                    soa.recompute_derived(i);
                }
            }
        }
    }

    Ok(soa)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::EvalContext;

    #[test]
    fn compiles_wire_and_reflects() {
        let ctx = EvalContext::with_frequency_mhz(146.0);
        let cmds = vec![
            GeometryCommand::Wire {
                tag: 1,
                segments: 5,
                start: ExprVec3::new(0.0, 0.0, 0.1),
                end: ExprVec3::new(0.0, 0.0, 0.5),
                radius: ExprValue::num(0.001),
                length_ratio: None,
                radius_ratio: None,
            },
            GeometryCommand::Reflect {
                tag_increment: 10,
                reflect_x: false,
                reflect_y: false,
                reflect_z: true,
            },
        ];
        let soa = compile_geometry(&cmds, &ctx.vars).unwrap();
        assert_eq!(soa.len(), 10);
        assert_eq!(soa.resolve_segment_index(1, 3), Some(2));
        assert_eq!(soa.resolve_segment_index(11, 1), Some(5));
        assert!((soa.z1[5] - (-0.1)).abs() < 1e-12);
    }

    #[test]
    fn compiles_arc_helix_transform_and_scale() {
        let ctx = EvalContext::with_frequency_mhz(300.0);
        let cmds = vec![
            GeometryCommand::Arc {
                tag: 1,
                segments: 8,
                arc_radius: ExprValue::num(0.25),
                start_angle_deg: ExprValue::num(0.0),
                end_angle_deg: ExprValue::num(180.0),
                wire_radius: ExprValue::num(0.001),
            },
            GeometryCommand::Helix {
                tag: 2,
                segments: 16,
                spacing: ExprValue::num(0.1),
                total_length: ExprValue::num(0.2),
                radius_x_start: ExprValue::num(0.1),
                radius_y_start: ExprValue::num(0.1),
                radius_x_end: ExprValue::num(0.1),
                radius_y_end: ExprValue::num(0.1),
                wire_radius: ExprValue::num(0.001),
            },
            GeometryCommand::Transform {
                tag_increment: 100,
                repeat_count: 1,
                rotate_deg: ExprVec3::new(0.0, 0.0, 90.0),
                translate: ExprVec3::new(1.0, 0.0, 0.0),
                start_tag: 1,
            },
            GeometryCommand::Scale {
                factor: ExprValue::num(2.0),
            },
        ];
        let soa = compile_geometry(&cmds, &ctx.vars).unwrap();
        assert_eq!(soa.len(), (8 + 16) * 2);
        assert!((soa.radius[0] - 0.002).abs() < 1e-12);
    }
}
