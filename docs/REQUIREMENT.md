# Red_Neck — Software Requirements Specification

- **Project Name:** Red_Neck
- **Version:** `0.0.0`
- **Repository:** `https://github.com/jwkunz/Red_Neck` (Public)
- **License:** Dual-licensed `MIT OR Apache-2.0`
- **Target Platforms:** Linux, macOS (Intel & Apple Silicon), Windows (`x86_64`, `aarch64`)

---

## 1. Executive Summary

**Red_Neck** is a modern, memory-safe Rust replacement and major upgrade to the Numerical Electromagnetics Code (NEC-2 / NEC-4) software suite. It combines a high-performance, multi-threaded CPU and cross-platform GPU (`wgpu`) electromagnetic solver with a locally hosted Rust web server and a pure-Rust WebAssembly (`Leptos` + `wgpu`/WebGL2) graphical user interface for interactive 3D antenna modeling, simulation, optimization, and visualization.

---

## 2. Electromagnetic Physics & Solver Requirements

### 2.1 NEC-2 Core Parity
- **Wire Method of Moments (MoM):** Electric Field Integral Equation (EFIE) thin-wire formulation with three-term (constant/sine/cosine) current basis functions and point-matching.
- **Geometry Primitives & Transforms:** Wires (`GW`), arcs (`GA`), helices (`GH`), planar reflections (`GX`), coordinate rotations/translations (`GM`), scaling (`GS`), and tag/segment addressing.
- **Excitations (`EX`):** Applied E-field voltage sources (`EX 0`), current-slope-discontinuity sources (`EX 5`), incident plane waves (linear, right/left-hand elliptical polarization), and elementary current sources.
- **Loading (`LD`):** Series and parallel RLC lumped loads, fixed complex impedance loads, and finite wire conductivity (skin-effect surface impedance).
- **Transmission Lines & Networks:** Ideal/lossy two-wire transmission lines (`TL`) and general 2-port non-radiating networks (`NT`).
- **Ground Models (`GN`, `GD`, `GR`):**
  - Free space.
  - Perfect Electric Conductor (PEC) ground.
  - Reflection-coefficient approximation.
  - Exact Sommerfeld-Norton ground model with interpolated Sommerfeld integral tables.
  - Radial-wire ground screen approximation.
  - Two-medium (cliff) ground boundary.
- **Symmetry Exploitation:** Automatic block-diagonalization of the interaction matrix for planar (`GX`) and rotational (`GR`) symmetry.

### 2.2 NEC-4 / NEC-4.2 Extensions
- **Buried & Penetrating Wires:** Full support for wires located below the air-ground interface and wires crossing the ground boundary using extended Sommerfeld-Norton formulations.
- **Insulated / Sheathed Wires:** Dielectric insulation jacket loading (`IS` card equivalent) for coated conductors in air or ground.
- **Enhanced Junction & Radius Handling:** Improved multi-wire junction current continuity, stepped-radius wire handling, and extended thin-wire kernel (`EK`) support for thicker wire segments.

### 2.3 Surface Patches & Triangular Meshes
- **Legacy NEC Surface Patches:** Support for `SP`/`SM`/`SC` surface patches via Magnetic Field Integral Equation (MFIE) and hybrid wire-to-patch junction coupling.
- **RWG Triangular Surface Meshes:** Rao-Wilton-Glisson (RWG) basis functions (EFIE / CFIE) over arbitrary triangular conducting meshes imported from standard 3D mesh formats (STL, OBJ), including wire-to-surface attachment junctions.

### 2.4 Large-Scale & Iterative Solvers
- **Direct Dense LU Solver:** Partial-pivoting dense LU factorization for small-to-medium problems and efficient multi-RHS (multi-excitation) solves.
- **Iterative Krylov Solvers:** Restarted GMRES, BiCGSTAB, and FGMRES with configurable residual tolerances and preconditioning (block-Jacobi, sparse approximate inverse / near-field ILU).
- **Fast Matrix-Vector Acceleration:** Multilevel Fast Multipole Method (MLFMM) and/or H-matrix / Adaptive Cross Approximation (ACA) to break $O(N^2)$ memory and $O(N^3)$ solve bottlenecks for large segment/unknown counts ($N > 10^4$).

### 2.5 User-Selectable Numerical Precision
Because WGSL/`wgpu` does not guarantee universal native `f64` compute support across all GPUs, precision is configurable per simulation run via the GUI, CLI, and HTTP API:
- **Strict `f64` (Reference):** Full IEEE-754 double precision (`Complex64`) on multi-threaded CPU (and GPU where native `f64` is supported). Serves as the reference validation mode.
- **Mixed Precision (`f32` GPU + `f64` Refinement):** Fast `f32` GPU matrix fill/factorization or matvec paired with `f64` residual computation and iterative refinement to recover near-`f64` accuracy.
- **Fast `f32` GPU:** Pure single-precision (`Complex32`) `wgpu` compute pipeline for rapid interactive sweeps, live previews, and optimizer inner loops.
- All solver outputs must report the active precision mode, backend used, and final linear-system residual.

---

## 3. Compute & Acceleration Architecture

### 3.1 Multi-Threaded CPU Backend
- Work-stealing parallelism via `rayon` across impedance matrix assembly, frequency sweeps, far-field/near-field evaluation, and iterative matvecs.
- High-performance Rust dense/sparse linear algebra (e.g., `faer`) with SIMD-friendly Structure-of-Arrays (SoA) geometry layouts.

### 3.2 Cross-Platform GPU Compute Backend (`wgpu`)
- Compute shaders written in WGSL targeting `wgpu` across Vulkan (Linux/Windows), Metal (macOS/Apple Silicon), and DirectX 12 (Windows).
- GPU-accelerated kernels for:
  - MoM impedance matrix ($Z$) fill.
  - Dense LU / iterative matvec operations.
  - Far-field radiation pattern grids and 3D near-field $E$/$H$ slice evaluations.
- Automatic fallback to multi-threaded CPU when no compatible GPU adapter is present or when problem size exceeds device VRAM (with tiled/out-of-core execution where feasible).

---

## 4. System Architecture & Stack

### 4.1 Pure-Rust Full-Stack Design
- **Backend Server:** Rust async HTTP + WebSocket server (`axum` / `tokio`) serving the REST/WS API and embedding the compiled WASM frontend assets for single-binary local deployment.
- **Frontend GUI:** Pure-Rust WebAssembly application built with **Leptos** (fine-grained reactivity) and a native Rust **`wgpu`** 3D viewport (WebGPU primary, WebGL2 fallback).
- **Deployment:** Single local binary that starts a local web server (default `127.0.0.1:<port>`, configurable bind address for remote/workstation use) and optionally launches the default browser.
- **Branding & Dark Color Theme:** Derived from the project logo (`logo.png`), the GUI uses a dominant dark obsidian/charcoal palette with crimson red primary accents, warm parchment/cream typography, and bronze/umber structural borders:
  - **Background / Canvas:** `#0b0a0a` (primary dark), `#141010` (panel surface), `#1e1817` (elevated card/input)
  - **Borders & Dividers:** `#3b271e` (warm umber), `#583828` (subtle bronze highlight)
  - **Primary Accent (Crimson):** `#c81414` (active/CTA), `#dc2626` (hover/highlight), `#8f0e0e` (pressed/subtle badge)
  - **Text & Highlights (Warm Parchment):** `#f2e2c4` (primary text), `#d8bc90` (secondary text), `#9c8366` (muted labels)
  - **3D Viewport & Plots:** Deep dark `#0a0909` canvas, warm gold/amber wire highlights (`#f0d0a0`), crimson excitation/feedpoint markers (`#e01e1e`), and high-contrast thermal/crimson-gold colormaps for radiation patterns and currents.

### 4.2 Proposed Cargo Workspace Layout
| Crate | Responsibility |
|---|---|
| `redneck-core` | Geometry AST, parametric expression engine, validation linter, `.nec` / JSON / Touchstone / CSV I/O |
| `redneck-solver` | NEC-2/4 wire MoM, Sommerfeld-Norton ground, patches/RWG, direct/iterative/MLFMM solvers, CPU + `wgpu` backends |
| `redneck-opt` | Multi-objective antenna optimizer (Nelder-Mead, Differential Evolution, PSO) |
| `redneck-server` | `axum` REST & WebSocket API, job scheduler, embedded WASM frontend asset hosting |
| `redneck-ui` | Leptos WASM GUI, interactive 3D `wgpu` viewport, 2D polar/Smith/sweep plotting |
| `redneck-cli` | Headless CLI for batch solving, sweeping, optimizing, validating, converting, and launching the server |

---

## 5. Modeling Workflows, Validation & File Formats

### 5.1 Interactive 3D Wire & Surface Editor
- Direct 3D viewport creation and manipulation of wires, arcs, helices, surface patches, and imported meshes.
- Snapping modes (grid, endpoint, midpoint, axis lock) and transform tools (translate, rotate, scale, mirror, linear/polar array).
- Visual assignment and editing of voltage/current sources, lumped loads, transmission lines, 2-port networks, and ground planes.
- Full undo/redo command stack and hierarchical scene/tag inspector.

### 5.2 Parametric & Template Builder
- Named variables and mathematical formulas (arithmetic, trig, wavelength-relative expressions) with live reactive geometry updates.
- Built-in parametric antenna templates: half-wave dipole, folded dipole, monopole with radials, Yagi-Uda, log-periodic dipole array (LPDA), quad/delta/magnetic loops, helical, discone, phased arrays, and reflector/patch structures.

### 5.3 Geometry Validation Linter
Real-time and pre-solve NEC modeling rule checks with severity levels (`Error`, `Warning`, `Info`) and direct 3D viewport highlighting:
- Segment length vs. wavelength ($\Delta \le \lambda/10$ recommended; minimum $\Delta \ge 10^{-3}\lambda$).
- Segment length-to-radius ratio ($\Delta/a \ge 8$ thin-wire kernel; $\Delta/a \ge 2$ extended kernel).
- Adjacent segment length ratio and radius step ratio limits.
- Unconnected wire intersections, overlapping/duplicate segments, and acute junction angle warnings.
- Ground clearance and buried-wire ground model compatibility checks.

### 5.4 File Format Support
- **Legacy `.nec` Import/Export:** Compatible with NEC-2, 4NEC2, EZNEC, and NEC-4 card decks, preserving comments and symbolic expressions where applicable.
- **Native Project Format (`.redneck.json`):** Versioned JSON schema storing parametric variables, geometry, excitations, loads, solver/precision configuration, optimization objectives, and UI state.
- **Engineering Exports:**
  - Touchstone S-parameters (`.s1p`, `.s2p`, `.sNp` with configurable reference impedance $Z_0$).
  - CSV tables (frequency sweeps, segment currents, far-field patterns, near-field grids).
  - JSON simulation result bundles.
- **Mesh Import:** STL and OBJ import for RWG conducting surface meshes.

---

## 6. Visualization & Analysis Views

### 6.1 3D Radiation Patterns
- Interactive 3D far-field gain/directivity/E-field pattern rendered in `wgpu` overlaid on the antenna geometry.
- Configurable opacity, colormaps, linear vs. dB scaling, dynamic range clipping, and polarization selection (Total, Theta/Vertical, Phi/Horizontal, RHCP, LHCP, Axial Ratio).

### 6.2 2D Polar & Rectangular Plots
- Azimuth and elevation polar cuts with interactive cursor readouts.
- Automatic computation and display of Peak Gain, -3 dB Half-Power Beamwidth (HPBW), Front-to-Back (F/B) ratio, Front-to-Rear (F/R) ratio, and Sidelobe Level (SLL).
- Multi-trace comparison overlays across frequencies or design revisions.

### 6.3 Smith Chart & Frequency Sweeps
- Interactive Smith chart with impedance/admittance grids, constant-SWR circles, and point markers displaying $Z = R + jX$, $Y$, $\Gamma$, SWR, and Return Loss.
- Frequency sweep plots for SWR, Return Loss ($|S_{11}|$ dB), Feedpoint Impedance ($R$, $X$), Radiation Efficiency, and Gain vs. Frequency.

### 6.4 Wire Currents & Near-Field Slices
- 3D wire current magnitude and phase visualization (segment color-mapping, 3D current-envelope ribbons, and animated phase playback).
- 2D/3D near-field $E$-field and $H$-field planar slice heatmaps and vector glyphs, with optional RF safety/exposure contour overlays.

---

## 7. Optimization, Automation & API

### 7.1 Built-in Antenna Optimizer
- Multi-objective weighted cost function builder targeting SWR, Return Loss, Forward Gain, F/B ratio, Input Reactance ($X \to 0$), and Bandwidth across user-defined frequency points.
- Parameter bounds and constraints over parametric model variables.
- Supported algorithms: Nelder-Mead Simplex (local), Differential Evolution (global), and Particle Swarm Optimization (PSO).
- Live convergence history charts, best-candidate 3D preview, and pause/resume/cancel support.

### 7.2 Headless CLI & Batch Mode
- Subcommands: `solve`, `sweep`, `optimize`, `validate`, `convert`, `serve`, `bench`.
- Batch processing of `.nec` and `.redneck.json` inputs with deterministic machine-readable outputs (JSON, CSV, Touchstone) and CI-friendly exit codes.

### 7.3 Scriptable HTTP REST & WebSocket API
- Versioned REST API (`/api/v1/...`) for project management, linting, launching single/sweep/optimization jobs, and fetching structured results.
- WebSocket stream (`/api/v1/ws`) for real-time job progress (matrix assembly %, iterative solver residuals, sweep progress, optimizer generations) and job cancellation.
- OpenAPI schema exposed by the server for external Python/Rust scripting.

---

## 8. Non-Functional Requirements & Verification

### 8.1 Numerical Validation & Benchmarks
- Automated physics verification suite comparing `Strict f64` results against analytical solutions (half-wave dipole, Hertzian dipole, image-theory ground plane) and reference NEC-2 / NEC-4 outputs.
- Target parity tolerances on canonical benchmarks: feedpoint impedance within $< 0.5\%$, far-field gain within $< 0.05\text{ dB}$.
- Regression benchmarks tracking accuracy and speedup across `Strict f64`, `Mixed`, and `Fast f32` modes.

### 8.2 Performance & Usability
- Sub-second interactive solves for typical wire antennas ($< 500$ segments) on modern multi-core CPUs/GPUs.
- Near-linear scaling of multi-frequency sweeps across available CPU cores.
- Smooth 60 FPS 3D viewport interaction for models with tens of thousands of segments/triangles.

### 8.3 Code Quality & Licensing
- Pure safe Rust in modeling, server, and UI crates; any `unsafe` blocks in low-level SIMD/FFI strictly isolated and documented.
- Cross-platform CI covering Linux, macOS, and Windows (`cargo test`, physics benchmarks, `clippy`, `rustfmt`).
- Dual-licensed under `MIT OR Apache-2.0`.

---

## 9. Phased Implementation Roadmap

1. **Phase 0 — Foundation (`v0.0.0`):** Git repository, requirements specification, Cargo workspace skeleton, licenses, and CI setup.
2. **Phase 1 — Core Solver & CLI:** `redneck-core` (`.nec` parser/exporter, geometry AST, linter), `redneck-solver` NEC-2 `f64` CPU reference solver, validation suite, and headless CLI.
3. **Phase 2 — Web Server & Leptos/wgpu GUI:** `redneck-server` (`axum` REST/WS), `redneck-ui` (Leptos + `wgpu` 3D viewport, interactive wire editor, parametric templates, 3D patterns, 2D polar, Smith chart, and sweeps).
4. **Phase 3 — GPU Acceleration & NEC-4:** `wgpu` compute kernels, user-selectable precision (`f32`/Mixed/`f64`), NEC-4 extensions (buried/insulated wires, enhanced junctions), and current/near-field visualizations.
5. **Phase 4 — Surfaces & Large-Scale Solvers:** Legacy patches, RWG triangular mesh solver, iterative Krylov solvers (GMRES/BiCGSTAB), and MLFMM/H-matrix acceleration.
6. **Phase 5 — Optimizer & v1.0.0 Release:** Built-in Antenna Optimizer (Nelder-Mead, DE, PSO), OpenAPI polish, cross-platform release binaries.
