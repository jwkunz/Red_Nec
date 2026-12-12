//! Legacy NEC surface patches (`SP`/`SM`/`SC`) and triangular conducting meshes (STL / OBJ).

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::geometry::Vec3;

/// Legacy NEC surface patch (`SP`/`SM`) defined by center, outward normal, and area.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurfacePatch {
    pub center: Vec3,
    pub normal: Vec3,
    pub area_m2: f64,
}

/// Triangular surface mesh for RWG (Rao-Wilton-Glisson) Method of Moments modeling.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TriMesh {
    pub name: String,
    pub vertices: Vec<Vec3>,
    /// 0-based vertex index triples `(v0, v1, v2)`.
    pub triangles: Vec<[usize; 3]>,
}

impl TriMesh {
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    pub fn triangle_centroid(&self, idx: usize) -> Vec3 {
        let [a, b, c] = self.triangles[idx];
        (self.vertices[a] + self.vertices[b] + self.vertices[c]).scale(1.0 / 3.0)
    }

    pub fn triangle_area_and_normal(&self, idx: usize) -> (f64, Vec3) {
        let [a, b, c] = self.triangles[idx];
        let e1 = self.vertices[b] - self.vertices[a];
        let e2 = self.vertices[c] - self.vertices[a];
        let cross = e1.cross(e2);
        let mag = cross.norm();
        let normal = if mag > 1e-15 {
            cross.scale(1.0 / mag)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };
        (0.5 * mag, normal)
    }

    /// Builds a flat rectangular conducting plate mesh in the XY plane at `z`.
    pub fn rectangular_plate(
        name: impl Into<String>,
        width_x: f64,
        length_y: f64,
        z: f64,
        nx: usize,
        ny: usize,
    ) -> Self {
        let nx = nx.max(1);
        let ny = ny.max(1);
        let mut vertices = Vec::with_capacity((nx + 1) * (ny + 1));
        for iy in 0..=ny {
            let y = -0.5 * length_y + length_y * (iy as f64) / (ny as f64);
            for ix in 0..=nx {
                let x = -0.5 * width_x + width_x * (ix as f64) / (nx as f64);
                vertices.push(Vec3::new(x, y, z));
            }
        }
        let mut triangles = Vec::with_capacity(nx * ny * 2);
        let stride = nx + 1;
        for iy in 0..ny {
            for ix in 0..nx {
                let a = iy * stride + ix;
                let b = a + 1;
                let c = (iy + 1) * stride + ix;
                let d = c + 1;
                triangles.push([a, b, d]);
                triangles.push([a, d, c]);
            }
        }
        Self {
            name: name.into(),
            vertices,
            triangles,
        }
    }
}

/// Parses a Wavefront `.obj` mesh (supporting `v` and triangular/quad `f` records).
pub fn parse_obj(input: &str, name: impl Into<String>) -> Result<TriMesh, CoreError> {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();

    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        match parts[0] {
            "v" => {
                if parts.len() < 4 {
                    return Err(CoreError::InvalidGeometry(format!(
                        "OBJ line {}: vertex requires 3 coordinates",
                        idx + 1
                    )));
                }
                let x = parts[1].parse::<f64>().map_err(|_| {
                    CoreError::InvalidGeometry(format!("OBJ line {}: bad x", idx + 1))
                })?;
                let y = parts[2].parse::<f64>().map_err(|_| {
                    CoreError::InvalidGeometry(format!("OBJ line {}: bad y", idx + 1))
                })?;
                let z = parts[3].parse::<f64>().map_err(|_| {
                    CoreError::InvalidGeometry(format!("OBJ line {}: bad z", idx + 1))
                })?;
                vertices.push(Vec3::new(x, y, z));
            }
            "f" => {
                if parts.len() < 4 {
                    continue;
                }
                let mut face_idx = Vec::with_capacity(parts.len() - 1);
                for tok in &parts[1..] {
                    let v_str = tok.split('/').next().unwrap_or("");
                    let raw = v_str.parse::<isize>().map_err(|_| {
                        CoreError::InvalidGeometry(format!(
                            "OBJ line {}: invalid face index '{tok}'",
                            idx + 1
                        ))
                    })?;
                    let resolved = if raw > 0 {
                        (raw - 1) as usize
                    } else {
                        let r = vertices.len() as isize + raw;
                        if r < 0 {
                            return Err(CoreError::InvalidGeometry(format!(
                                "OBJ line {}: out-of-range face index",
                                idx + 1
                            )));
                        }
                        r as usize
                    };
                    if resolved >= vertices.len() {
                        return Err(CoreError::InvalidGeometry(format!(
                            "OBJ line {}: vertex index {resolved} out of bounds",
                            idx + 1
                        )));
                    }
                    face_idx.push(resolved);
                }
                // Fan triangulation for n-gons (n >= 3)
                for k in 1..(face_idx.len() - 1) {
                    triangles.push([face_idx[0], face_idx[k], face_idx[k + 1]]);
                }
            }
            _ => {}
        }
    }

    Ok(TriMesh {
        name: name.into(),
        vertices,
        triangles,
    })
}

/// Parses an ASCII `.stl` mesh and welds coincident vertices within `1e-7` m.
pub fn parse_stl_ascii(input: &str, name: impl Into<String>) -> Result<TriMesh, CoreError> {
    let mut vertices: Vec<Vec3> = Vec::new();
    let mut triangles: Vec<[usize; 3]> = Vec::new();
    let mut cur_tri: Vec<usize> = Vec::with_capacity(3);

    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("vertex") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() < 3 {
                return Err(CoreError::InvalidGeometry(format!(
                    "STL line {}: vertex requires 3 coordinates",
                    idx + 1
                )));
            }
            let x = parts[0]
                .parse::<f64>()
                .map_err(|_| CoreError::InvalidGeometry(format!("STL line {}: bad x", idx + 1)))?;
            let y = parts[1]
                .parse::<f64>()
                .map_err(|_| CoreError::InvalidGeometry(format!("STL line {}: bad y", idx + 1)))?;
            let z = parts[2]
                .parse::<f64>()
                .map_err(|_| CoreError::InvalidGeometry(format!("STL line {}: bad z", idx + 1)))?;
            let p = Vec3::new(x, y, z);
            let v_idx = weld_vertex(&mut vertices, p, 1e-7);
            cur_tri.push(v_idx);
            if cur_tri.len() == 3 {
                triangles.push([cur_tri[0], cur_tri[1], cur_tri[2]]);
                cur_tri.clear();
            }
        }
    }

    Ok(TriMesh {
        name: name.into(),
        vertices,
        triangles,
    })
}

fn weld_vertex(vertices: &mut Vec<Vec3>, p: Vec3, tol: f64) -> usize {
    if let Some((i, _)) = vertices.iter().enumerate().find(|(_, v)| v.dist(p) <= tol) {
        i
    } else {
        let idx = vertices.len();
        vertices.push(p);
        idx
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_obj_and_ascii_stl_meshes() {
        let obj = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";
        let m_obj = parse_obj(obj, "Quad").unwrap();
        assert_eq!(m_obj.vertices.len(), 4);
        assert_eq!(m_obj.triangles.len(), 2);
        let (area0, n0) = m_obj.triangle_area_and_normal(0);
        assert!((area0 - 0.5).abs() < 1e-12);
        assert!((n0.z - 1.0).abs() < 1e-12);

        let stl = r#"
solid plate
  facet normal 0 0 1
    outer loop
      vertex 0 0 0
      vertex 1 0 0
      vertex 1 1 0
    endloop
  endfacet
  facet normal 0 0 1
    outer loop
      vertex 0 0 0
      vertex 1 1 0
      vertex 0 1 0
    endloop
  endfacet
endsolid plate
"#;
        let m_stl = parse_stl_ascii(stl, "Plate").unwrap();
        assert_eq!(m_stl.vertices.len(), 4);
        assert_eq!(m_stl.triangles.len(), 2);
    }
}
