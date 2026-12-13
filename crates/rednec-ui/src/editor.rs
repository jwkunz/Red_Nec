//! Interactive 3D wire editor state, snapping modes, transform tools, and undo/redo command stack.

use rednec_core::{
    build_template, AntennaTemplate, Excitation, ExprVec3, GeometryCommand, GroundModel, Load,
    Project, SegmentSoA, Variable, Vec3,
};
use serde::{Deserialize, Serialize};

/// Snapping modes for interactive 3D wire placement.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SnapSettings {
    pub grid_enabled: bool,
    pub grid_step_m: f64,
    pub endpoint_snap: bool,
    pub midpoint_snap: bool,
    pub axis_lock: Option<AxisLock>,
}

impl Default for SnapSettings {
    fn default() -> Self {
        Self {
            grid_enabled: true,
            grid_step_m: 0.05,
            endpoint_snap: true,
            midpoint_snap: true,
            axis_lock: None,
        }
    }
}

/// Optional axis constraint when dragging or drawing wires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AxisLock {
    X,
    Y,
    Z,
}

/// Reversible editing commands applied to a [`Project`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EditorCommand {
    AddGeometry(GeometryCommand),
    RemoveGeometry(usize),
    SetParameter {
        name: String,
        value: Variable,
    },
    RemoveParameter(String),
    AddExcitation(Excitation),
    AddLoad(Load),
    SetGround(GroundModel),
    LoadTemplate {
        template: AntennaTemplate,
        freq_mhz: f64,
    },
    ReplaceProject(Box<Project>),
}

/// Full interactive editor state with undo/redo history and selection.
#[derive(Debug, Clone)]
pub struct EditorState {
    pub project: Project,
    pub selected_tag: Option<u32>,
    pub snap: SnapSettings,
    undo_stack: Vec<Project>,
    redo_stack: Vec<Project>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new(build_template(AntennaTemplate::HalfWaveDipole, 300.0))
    }
}

impl EditorState {
    pub fn new(project: Project) -> Self {
        Self {
            project,
            selected_tag: None,
            snap: SnapSettings::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Applies an [`EditorCommand`] and records the previous project state on the undo stack.
    pub fn apply(&mut self, cmd: EditorCommand) {
        self.undo_stack.push(self.project.clone());
        self.redo_stack.clear();
        match cmd {
            EditorCommand::AddGeometry(g) => self.project.geometry.push(g),
            EditorCommand::RemoveGeometry(idx) => {
                if idx < self.project.geometry.len() {
                    self.project.geometry.remove(idx);
                }
            }
            EditorCommand::SetParameter { name, value } => {
                self.project.parameters.insert(name, value);
            }
            EditorCommand::RemoveParameter(name) => {
                self.project.parameters.remove(&name);
            }
            EditorCommand::AddExcitation(ex) => self.project.excitations.push(ex),
            EditorCommand::AddLoad(ld) => self.project.loads.push(ld),
            EditorCommand::SetGround(g) => self.project.ground = g,
            EditorCommand::LoadTemplate { template, freq_mhz } => {
                self.project = build_template(template, freq_mhz);
                self.selected_tag = None;
            }
            EditorCommand::ReplaceProject(p) => {
                self.project = *p;
                self.selected_tag = None;
            }
        }
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            let current = std::mem::replace(&mut self.project, prev);
            self.redo_stack.push(current);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            let current = std::mem::replace(&mut self.project, next);
            self.undo_stack.push(current);
            true
        } else {
            false
        }
    }

    /// Snaps a candidate 3D point according to current [`SnapSettings`] and existing geometry.
    pub fn snap_point(&self, raw: Vec3, anchor: Option<Vec3>, soa: &SegmentSoA) -> Vec3 {
        let mut p = raw;
        if let (Some(lock), Some(a)) = (self.snap.axis_lock, anchor) {
            match lock {
                AxisLock::X => {
                    p.y = a.y;
                    p.z = a.z;
                }
                AxisLock::Y => {
                    p.x = a.x;
                    p.z = a.z;
                }
                AxisLock::Z => {
                    p.x = a.x;
                    p.y = a.y;
                }
            }
        }

        let snap_tol = (self.snap.grid_step_m * 0.6).max(0.01);
        if self.snap.endpoint_snap {
            for i in 0..soa.len() {
                for cand in [soa.start(i), soa.end(i)] {
                    if cand.dist(p) <= snap_tol {
                        return cand;
                    }
                }
            }
        }
        if self.snap.midpoint_snap {
            for i in 0..soa.len() {
                let c = soa.center(i);
                if c.dist(p) <= snap_tol {
                    return c;
                }
            }
        }
        if self.snap.grid_enabled && self.snap.grid_step_m > 0.0 {
            let s = self.snap.grid_step_m;
            p.x = (p.x / s).round() * s;
            p.y = (p.y / s).round() * s;
            p.z = (p.z / s).round() * s;
        }
        p
    }

    /// Appends a linear array transform command (`GM`) onto the project.
    pub fn apply_linear_array(&mut self, tag_inc: u32, copies: usize, offset: [f64; 3]) {
        self.apply(EditorCommand::AddGeometry(GeometryCommand::Transform {
            tag_increment: tag_inc,
            repeat_count: copies,
            rotate_deg: ExprVec3::new(0.0, 0.0, 0.0),
            translate: ExprVec3::new(offset[0], offset[1], offset[2]),
            start_tag: 0,
        }));
    }

    /// Appends a polar array transform command (`GM`) rotated around Z.
    pub fn apply_polar_array(&mut self, tag_inc: u32, copies: usize, step_deg: f64) {
        self.apply(EditorCommand::AddGeometry(GeometryCommand::Transform {
            tag_increment: tag_inc,
            repeat_count: copies,
            rotate_deg: ExprVec3::new(0.0, 0.0, step_deg),
            translate: ExprVec3::new(0.0, 0.0, 0.0),
            start_tag: 0,
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_redo_and_snapping_work() {
        let mut ed = EditorState::default();
        let orig_len = ed.project.geometry.len();
        ed.apply(EditorCommand::SetParameter {
            name: "test_p".into(),
            value: Variable::parameter(0.5, 0.1, 1.0, false, Some("m"), Some("Test param")),
        });
        ed.apply_linear_array(10, 1, [0.5, 0.0, 0.0]);
        assert_eq!(ed.project.geometry.len(), orig_len + 1);
        assert!(ed.can_undo());
        assert!(ed.undo());
        assert_eq!(ed.project.geometry.len(), orig_len);
        assert!(ed.can_redo());
        assert!(ed.redo());
        assert_eq!(ed.project.geometry.len(), orig_len + 1);

        let soa = ed.project.compile_segments(300.0).unwrap();
        let snapped = ed.snap_point(Vec3::new(0.01, 0.01, 0.24), None, &soa);
        assert!((snapped.z - 0.25).abs() < 0.05);
    }
}
