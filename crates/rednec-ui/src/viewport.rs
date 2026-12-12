//! Native `wgpu` 3D viewport scene builder, orbit camera, and WGSL shaders.

use rednec_core::{Excitation, Load, Project, SegmentSoA};
use serde::{Deserialize, Serialize};

use crate::theme::DARK_THEME;

/// WGSL vertex & fragment shader for 3D line/wire and marker rendering in `wgpu`.
pub const WGSL_VIEWPORT_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
"#;

/// Interleaved GPU vertex for line-list and triangle-list rendering.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vertex3D {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

/// Camera projection mode for the 3D viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionMode {
    #[default]
    Orthographic,
    Perspective,
}

/// Interactive spherical orbit camera for the 3D antenna viewport.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrbitCamera {
    pub target: [f32; 3],
    pub distance: f32,
    pub yaw_rad: f32,
    pub pitch_rad: f32,
    pub fov_y_rad: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    #[serde(default)]
    pub projection: ProjectionMode,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: [0.0, 0.0, 0.0],
            distance: 2.5,
            yaw_rad: std::f32::consts::FRAC_PI_4,
            pitch_rad: 0.45,
            fov_y_rad: 45.0_f32.to_radians(),
            aspect: 16.0 / 9.0,
            near: 0.01,
            far: 1000.0,
            projection: ProjectionMode::Orthographic,
        }
    }
}

impl OrbitCamera {
    pub fn eye(&self) -> [f32; 3] {
        let cp = self.pitch_rad.cos();
        let sp = self.pitch_rad.sin();
        let cy = self.yaw_rad.cos();
        let sy = self.yaw_rad.sin();
        [
            self.target[0] + self.distance * cp * cy,
            self.target[1] + self.distance * cp * sy,
            self.target[2] + self.distance * sp,
        ]
    }

    pub fn orbit(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw_rad += delta_yaw;
        self.pitch_rad = (self.pitch_rad + delta_pitch).clamp(-1.54, 1.54);
    }

    pub fn zoom(&mut self, factor: f32) {
        self.distance = (self.distance * factor).clamp(0.05, 500.0);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let scale = self.distance * 0.002;
        let sy = self.yaw_rad.sin();
        let cy = self.yaw_rad.cos();
        self.target[0] += (-sy * dx) * scale;
        self.target[1] += (cy * dx) * scale;
        self.target[2] += dy * scale;
    }

    /// Computes column-major 4x4 view-projection matrix (Z-up right-handed, WebGPU [0,1] depth).
    pub fn view_projection_matrix(&self) -> [[f32; 4]; 4] {
        let eye = self.eye();
        let view = look_at_z_up(eye, self.target);
        let aspect = self.aspect.max(0.1);
        let proj = match self.projection {
            ProjectionMode::Orthographic => {
                let half_h = (self.distance * (0.5 * self.fov_y_rad).tan()).max(0.05);
                let half_w = half_h * aspect;
                orthographic_rh_zo(-half_w, half_w, -half_h, half_h, -self.far, self.far)
            }
            ProjectionMode::Perspective => {
                perspective_rh_zo(self.fov_y_rad, aspect, self.near, self.far)
            }
        };
        mul_mat4(proj, view)
    }
}

/// Labeled 3D axis indicator tip for viewport overlays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AxisLabel {
    pub text: String,
    pub position: [f32; 3],
    pub color: [f32; 4],
}

/// GPU-ready scene buffers built from a compiled [`SegmentSoA`] and [`Project`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ViewportScene {
    pub grid_lines: Vec<Vertex3D>,
    pub wire_lines: Vec<Vertex3D>,
    pub marker_lines: Vec<Vertex3D>,
    pub mesh_triangles: Vec<Vertex3D>,
    pub axis_labels: Vec<AxisLabel>,
}

impl ViewportScene {
    /// Builds ground grid, XYZ axes, wire geometry, and source/load markers.
    pub fn from_project(project: &Project, soa: &SegmentSoA, selected_tag: Option<u32>) -> Self {
        let mut scene = Self::default();
        scene.push_grid_and_axes(2.0, 0.25);

        for i in 0..soa.len() {
            let col = if selected_tag == Some(soa.tag[i]) {
                DARK_THEME.wire_selected
            } else {
                DARK_THEME.wire_color
            };
            let p1 = [soa.x1[i] as f32, soa.y1[i] as f32, soa.z1[i] as f32];
            let p2 = [soa.x2[i] as f32, soa.y2[i] as f32, soa.z2[i] as f32];
            scene.wire_lines.push(Vertex3D {
                position: p1,
                color: col,
            });
            scene.wire_lines.push(Vertex3D {
                position: p2,
                color: col,
            });
        }

        // Voltage source markers
        for ex in &project.excitations {
            if let Excitation::VoltageSource { tag, segment, .. }
            | Excitation::CurrentSlopeSource { tag, segment, .. } = ex
            {
                if let Some(idx) = soa.resolve_segment_index(*tag, *segment) {
                    let c = [soa.xc[idx] as f32, soa.yc[idx] as f32, soa.zc[idx] as f32];
                    let r = (soa.length[idx] as f32 * 0.4).clamp(0.015, 0.08);
                    scene.push_crosshair(c, r, DARK_THEME.source_color);
                }
            }
        }

        // Load markers
        for ld in &project.loads {
            let (tag, s0, s1) = match ld {
                Load::SeriesRlc {
                    tag,
                    seg_start,
                    seg_end,
                    ..
                }
                | Load::ParallelRlc {
                    tag,
                    seg_start,
                    seg_end,
                    ..
                }
                | Load::FixedImpedance {
                    tag,
                    seg_start,
                    seg_end,
                    ..
                }
                | Load::Conductivity {
                    tag,
                    seg_start,
                    seg_end,
                    ..
                } => (*tag, *seg_start, *seg_end),
            };
            if s0 > 0 {
                let end = if s1 == 0 { s0 } else { s1 };
                for s in s0..=end {
                    if let Some(idx) = soa.resolve_segment_index(tag, s) {
                        let c = [soa.xc[idx] as f32, soa.yc[idx] as f32, soa.zc[idx] as f32];
                        let r = (soa.length[idx] as f32 * 0.3).clamp(0.01, 0.06);
                        scene.push_crosshair(c, r, DARK_THEME.load_color);
                    }
                }
            }
        }

        // Conducting surface meshes (STL/OBJ/RWG)
        let mesh_col = [0.65, 0.45, 0.30, 0.55];
        for mesh in &project.meshes {
            for &[a, b, c] in &mesh.triangles {
                for &idx in &[a, b, c] {
                    let v = mesh.vertices[idx];
                    scene.mesh_triangles.push(Vertex3D {
                        position: [v.x as f32, v.y as f32, v.z as f32],
                        color: mesh_col,
                    });
                }
            }
        }

        scene
    }

    fn push_grid_and_axes(&mut self, extent: f32, step: f32) {
        let n = (extent / step).round() as i32;
        let gc = DARK_THEME.grid_color;
        for i in -n..=n {
            let v = (i as f32) * step;
            self.grid_lines.push(Vertex3D {
                position: [-extent, v, 0.0],
                color: gc,
            });
            self.grid_lines.push(Vertex3D {
                position: [extent, v, 0.0],
                color: gc,
            });
            self.grid_lines.push(Vertex3D {
                position: [v, -extent, 0.0],
                color: gc,
            });
            self.grid_lines.push(Vertex3D {
                position: [v, extent, 0.0],
                color: gc,
            });
        }
        // Compact, nearly transparent RGB axis guides: X red, Y green, Z blue
        let axis_len = extent * 0.125;
        let label_offset = axis_len + 0.04;
        let x_col = [0.94, 0.27, 0.27, 0.28];
        let y_col = [0.13, 0.77, 0.37, 0.28];
        let z_col = [0.23, 0.51, 0.96, 0.28];
        self.push_line([0.0, 0.0, 0.0], [axis_len, 0.0, 0.0], x_col);
        self.push_line([0.0, 0.0, 0.0], [0.0, axis_len, 0.0], y_col);
        self.push_line([0.0, 0.0, 0.0], [0.0, 0.0, axis_len], z_col);
        self.axis_labels.push(AxisLabel {
            text: "X".to_string(),
            position: [label_offset, 0.0, 0.0],
            color: [0.94, 0.27, 0.27, 0.55],
        });
        self.axis_labels.push(AxisLabel {
            text: "Y".to_string(),
            position: [0.0, label_offset, 0.0],
            color: [0.13, 0.77, 0.37, 0.55],
        });
        self.axis_labels.push(AxisLabel {
            text: "Z".to_string(),
            position: [0.0, 0.0, label_offset],
            color: [0.23, 0.51, 0.96, 0.55],
        });
    }

    fn push_line(&mut self, a: [f32; 3], b: [f32; 3], color: [f32; 4]) {
        self.grid_lines.push(Vertex3D { position: a, color });
        self.grid_lines.push(Vertex3D { position: b, color });
    }

    fn push_crosshair(&mut self, c: [f32; 3], r: f32, color: [f32; 4]) {
        let axes = [
            ([c[0] - r, c[1], c[2]], [c[0] + r, c[1], c[2]]),
            ([c[0], c[1] - r, c[2]], [c[0], c[1] + r, c[2]]),
            ([c[0], c[1], c[2] - r], [c[0], c[1], c[2] + r]),
        ];
        for (a, b) in axes {
            self.marker_lines.push(Vertex3D { position: a, color });
            self.marker_lines.push(Vertex3D { position: b, color });
        }
    }
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-8);
    [v[0] / len, v[1] / len, v[2] / len]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn look_at_z_up(eye: [f32; 3], target: [f32; 3]) -> [[f32; 4]; 4] {
    let f = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
    let up = [0.0, 0.0, 1.0];
    let s = normalize(cross(f, up));
    let u = cross(s, f);
    [
        [s[0], u[0], -f[0], 0.0],
        [s[1], u[1], -f[1], 0.0],
        [s[2], u[2], -f[2], 0.0],
        [-dot(s, eye), -dot(u, eye), dot(f, eye), 1.0],
    ]
}

fn perspective_rh_zo(fov_y: f32, aspect: f32, near: f32, far: f32) -> [[f32; 4]; 4] {
    let f = 1.0 / (0.5 * fov_y).tan();
    let nf = 1.0 / (near - far);
    [
        [f / aspect, 0.0, 0.0, 0.0],
        [0.0, f, 0.0, 0.0],
        [0.0, 0.0, far * nf, -1.0],
        [0.0, 0.0, far * near * nf, 0.0],
    ]
}

fn orthographic_rh_zo(
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    near: f32,
    far: f32,
) -> [[f32; 4]; 4] {
    let rl = 1.0 / (right - left);
    let tb = 1.0 / (top - bottom);
    let fn_inv = 1.0 / (near - far);
    [
        [2.0 * rl, 0.0, 0.0, 0.0],
        [0.0, 2.0 * tb, 0.0, 0.0],
        [0.0, 0.0, fn_inv, 0.0],
        [
            -(right + left) * rl,
            -(top + bottom) * tb,
            near * fn_inv,
            1.0,
        ],
    ]
}

fn mul_mat4(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for c in 0..4 {
        for r in 0..4 {
            out[c][r] =
                a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2] + a[3][r] * b[c][3];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_complex::Complex64;
    use rednec_core::{ExprValue, ExprVec3, GeometryCommand};

    #[test]
    fn builds_scene_and_camera_matrix() {
        let mut proj = Project::default();
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 9,
            start: ExprVec3::new(0.0, 0.0, -0.5),
            end: ExprVec3::new(0.0, 0.0, 0.5),
            radius: ExprValue::num(0.001),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 5,
            voltage: Complex64::new(1.0, 0.0),
        });
        let soa = proj.compile_segments(146.0).unwrap();
        let scene = ViewportScene::from_project(&proj, &soa, Some(1));
        assert_eq!(scene.wire_lines.len(), 18);
        assert_eq!(scene.marker_lines.len(), 6);
        assert!(!scene.grid_lines.is_empty());
        assert_eq!(scene.axis_labels.len(), 3);
        assert_eq!(scene.axis_labels[0].text, "X");
        assert_eq!(scene.axis_labels[1].text, "Y");
        assert_eq!(scene.axis_labels[2].text, "Z");
        assert!(scene.axis_labels.iter().all(|l| l.color[3] < 0.7));

        let mut cam = OrbitCamera::default();
        assert_eq!(cam.projection, ProjectionMode::Orthographic);
        cam.orbit(0.2, 0.1);
        cam.zoom(0.8);
        cam.pan(10.0, -5.0);
        let vp_ortho = cam.view_projection_matrix();
        assert!(vp_ortho[0][0].is_finite());
        cam.projection = ProjectionMode::Perspective;
        let vp_persp = cam.view_projection_matrix();
        assert!(vp_persp[0][0].is_finite());
        assert_ne!(vp_ortho, vp_persp);
    }
}
