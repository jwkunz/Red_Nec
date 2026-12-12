<p align="center">
  <img src="docs/logo.png" alt="Red_Neck Logo" width="220"/>
</p>

# Red_Neck

**Red_Neck** (`v0.19.0`) is a memory-safe Rust replacement and major upgrade for the Numerical Electromagnetics Code (NEC-2 / NEC-4) antenna modeling suite. It combines a multi-threaded CPU and cross-platform `wgpu` electromagnetic solver with an embedded Axum HTTP/WebSocket server and dark-themed interactive 3D web studio.

## Features

- **NEC-2 & NEC-4 Wire MoM Solver:** Galerkin rooftop thin-wire EFIE/MPIE with extended kernel (`EK`), lumped/distributed loads (`LD`), transmission lines (`TL`), 2-port networks (`NT`), planar symmetry block-diagonalization, buried/penetrating wires, insulated sheaths (`IS`), and stepped-radius junction corrections.
- **Ground Models:** Free space, PEC ground, Fresnel reflection coefficient, Sommerfeld-Norton with interpolated Norton attenuation tables, radial-wire ground screen, and two-medium cliff (`GN`/`GD`).
- **Surface Patches & RWG Meshes:** Legacy `SP`/`SM` MFIE patches, RWG EFIE/CFIE triangular conducting mesh solver, wire-to-surface junction detection, and STL/OBJ mesh import.
- **Large-Scale Iterative & Precision Modes:** Restarted GMRES, FGMRES, BiCGSTAB with block-Jacobi preconditioning, H-matrix/ACA fast matvec compression, WGSL `wgpu` compute shaders, VRAM tiling, and per-run `Strict f64` / `Mixed (f32 + f64 refinement)` / `Fast f32` precision.
- **Built-in Antenna Optimizer:** Multi-objective Nelder-Mead, Differential Evolution, and Particle Swarm Optimization (PSO) over parametric variables.
- **Modeling, Linting & Exports:** Parametric expression engine (`SY`), legacy `.nec` import/export, versioned `.redneck.json` projects, 10 built-in antenna templates, NEC geometry validation linter, and Touchstone (`.s1p`/`.sNp`) / CSV / JSON exports.
- **Web Studio & REST/WS API:** Single-binary `axum` server with dark logo palette (`#0b0a0a` obsidian, `#c81414` crimson, `#f2e2c4` parchment), interactive 3D viewport, 3D radiation patterns, 2D polar cuts, Smith chart, frequency sweeps, wire current ribbons, near-field slices, `/api/v1/openapi.json`, and `/api/v1/ws`.

## Workspace Layout

| Crate | Responsibility |
|---|---|
| `redneck-core` | Geometry AST, parametric evaluator, `.nec` & `.redneck.json` I/O, STL/OBJ meshes, templates, linter, Touchstone/CSV exports |
| `redneck-solver` | NEC-2/NEC-4 wire MoM, ground models, symmetry, far/near fields, `wgpu`/precision compute, RWG/MFIE, GMRES/BiCGSTAB/H-matrix |
| `redneck-opt` | Multi-objective antenna optimizer (Nelder-Mead, Differential Evolution, PSO) |
| `redneck-server` | `axum` REST API (`/api/v1/...`), WebSocket progress/residual stream, OpenAPI schema |
| `redneck-ui` | Dark-themed embedded web UI, `wgpu` 3D viewport & WGSL shaders, editor, 3D patterns, polar/Smith/sweep plots, currents & near-field slices |
| `redneck-cli` | Headless CLI (`solve`, `sweep`, `optimize`, `validate`, `convert`, `bench`, `serve`) |

## Quickstart

```bash
# Run tests and verification suite
cargo test --workspace

# Start the local web GUI and REST/WS API server
cargo run --release --bin redneck -- serve --bind 127.0.0.1:8080

# Headless CLI examples
cargo run --release --bin redneck -- bench --segments 101 --iters 5
cargo run --release --bin redneck -- validate model.nec
cargo run --release --bin redneck -- solve model.nec --precision mixed
cargo run --release --bin redneck -- sweep model.nec --format touchstone -o antenna.s1p
```

## Safety & Licensing

- Zero `unsafe` code across all workspace crates (`#![forbid(unsafe_code)]`).
- Dual-licensed under `MIT OR Apache-2.0`.
