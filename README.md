# RubikSolver

An interactive 3D Rubik's Cube step-by-step solver desktop app written in pure Rust (`eframe`/`egui`), with full **English** and **Tiếng Việt** support.

## Features

- **Interactive 3D & 2D Cube**: Orbitable 3D perspective cube rendered on `egui::Painter` with smooth cubic-eased face-turn animations, curved directional turn arrows, zoom/camera presets, and a synchronized 2D unfolded net.
- **Two Pure-Rust Solvers**:
  - **Beginner (7-Stage Layer-by-Layer)**: *Cross → First-Layer Corners → Middle Edges → Top Cross → Align Cross → Position Corners → Orient Corners*, supporting any center orientation via 3D canonical rotation.
  - **Optimal (Kociemba Two-Phase)**: Fast IDA* search with precomputed move and pruning tables that solves scrambled cubes in **≤ 22 moves**.
- **Step-by-Step Explanations & Live Formula Tracking**: Every move includes its action, intuitive physical hand/finger direction, reason, and—when part of a standard algorithm—an **Active Formula** box highlighting the exact move token (e.g., `Step 3/6`) and memory rhythm.
- **Dedicated Formula & Notation Guide**: Bilingual side-panel tab with category filters (`All`, `Formulas (8)`, `Notation`, `7-Stage Guide`), face notation tables, turn modifiers (`R`, `R'`, `R2`), all 8 core Layer-by-Layer formulas with **Demo on 3D** animations and **Load into Input** buttons, and a Kociemba overview.
- **Multiple Input Methods**:
  - Click-to-paint sticker editor on both the 3D cube and 2D net (`1–6` color shortcuts + live `n/9` counts) with real-time solvability validation (centers, counts, impossible pieces, corner twist, edge flip, and permutation parity).
  - Quick face-turn buttons, Singmaster notation input (e.g., `R U R' U' F2`), and random 20-move WCA scrambler.
  - **Webcam 6-Face Scanner** (Windows Media Foundation via `nokhwa`): Guided capture wizard with centered 3×3 alignment grid, CIE Lab center-calibrated color classification, and click-to-fix review.
- **Playback Controls**: Start / Prev / Play-Pause / Next / End, timeline scrubber, speed slider (`0.5×–3.0×`), and keyboard shortcuts (`Space`, `←`/`→`, `Home`/`End`).

## Build, Test, and Run

```powershell
# Run release tests (unit, fuzz, i18n, formula catalog, and scanner calibration tests)
cargo test --release

# Build standalone release binary
cargo build --release

# Run the app
cargo run --release
```

On Windows, the release binary is written to `target\release\rubik-solver.exe`.
