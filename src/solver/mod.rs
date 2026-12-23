pub mod beginner;
pub mod kociemba;

use crate::cube::{Cube, Move};
use crate::i18n::{self, Language};
pub use crate::i18n::{StageKind, StepReason};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SolverMethod {
    Beginner,
    Kociemba,
}

impl SolverMethod {
    pub const fn name(self) -> &'static str {
        match self {
            SolverMethod::Beginner => "Beginner (7 Stages)",
            SolverMethod::Kociemba => "Optimal (Kociemba)",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            SolverMethod::Beginner => "Layer-by-layer (~60–110 moves, easy to learn)",
            SolverMethod::Kociemba => "Two-phase search (≤ 22 moves, super fast)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SolvedStep {
    pub mv: Move,
    pub reason: StepReason,
    pub formula_step: Option<(u8, u8)>,
    pub explanation: String,
    pub state_after: Cube,
}

impl SolvedStep {
    pub fn localized_action(&self, lang: Language) -> String {
        i18n::move_action(self.mv, lang)
    }

    pub fn localized_hand_guide(&self, lang: Language) -> &'static str {
        i18n::move_hand_guide(self.mv, lang)
    }

    pub fn localized_reason(&self, lang: Language) -> &'static str {
        i18n::step_reason_text(self.reason, lang)
    }

    pub fn formula(&self) -> Option<&'static i18n::FormulaSpec> {
        i18n::formula_for_reason(self.reason)
    }
}

#[derive(Debug, Clone)]
pub struct Stage {
    pub kind: StageKind,
    pub name: String,
    pub goal: String,
    pub tip: String,
    pub steps: Vec<SolvedStep>,
}

impl Stage {
    pub fn localized_name(&self, lang: Language) -> String {
        i18n::stage_name(self.kind, lang)
    }

    pub fn localized_goal(&self, lang: Language) -> String {
        i18n::stage_goal(self.kind, lang)
    }

    pub fn localized_tip(&self, lang: Language) -> String {
        i18n::stage_tip(self.kind, lang)
    }
}

#[derive(Debug, Clone)]
pub struct Solution {
    pub method: SolverMethod,
    pub initial: Cube,
    pub stages: Vec<Stage>,
    pub total_moves: usize,
    pub elapsed_ms: u128,
}

impl Solution {
    /// Returns `(stage_index, step_index_in_stage, &SolvedStep)` for all moves in order.
    pub fn flat_steps(&self) -> Vec<(usize, usize, &SolvedStep)> {
        let mut out = Vec::with_capacity(self.total_moves);
        for (si, stage) in self.stages.iter().enumerate() {
            for (mi, step) in stage.steps.iter().enumerate() {
                out.push((si, mi, step));
            }
        }
        out
    }

    /// Returns the cube state after `index` moves (`0` = initial state).
    pub fn state_at(&self, index: usize) -> &Cube {
        if index == 0 {
            return &self.initial;
        }
        let mut remaining = index - 1;
        for stage in &self.stages {
            if remaining < stage.steps.len() {
                return &stage.steps[remaining].state_after;
            }
            remaining -= stage.steps.len();
        }
        self.stages
            .last()
            .and_then(|s| s.steps.last())
            .map(|st| &st.state_after)
            .unwrap_or(&self.initial)
    }

    /// Returns `(stage_idx, step_in_stage_idx, &SolvedStep)` for 1-based step index `index`.
    pub fn step_info(&self, index: usize) -> Option<(usize, usize, &SolvedStep)> {
        if index == 0 {
            return None;
        }
        let mut remaining = index - 1;
        for (si, stage) in self.stages.iter().enumerate() {
            if remaining < stage.steps.len() {
                return Some((si, remaining, &stage.steps[remaining]));
            }
            remaining -= stage.steps.len();
        }
        None
    }

    /// Build a `Solution` from raw `(StageKind, Vec<(Move, StepReason, Option<(u8, u8)>)>)` descriptors.
    pub(crate) fn from_stage_kinds(
        method: SolverMethod,
        initial: Cube,
        raw_stages: Vec<(StageKind, Vec<(Move, StepReason, Option<(u8, u8)>)>)>,
        started: Instant,
    ) -> Self {
        let mut current = initial;
        let mut stages = Vec::with_capacity(raw_stages.len());
        let mut total_moves = 0usize;

        for (kind, raw_steps) in raw_stages {
            let mut steps = Vec::with_capacity(raw_steps.len());
            for (mv, reason, formula_step) in raw_steps {
                current.apply_move(mv);
                let base_expl = format!(
                    "{} — {}",
                    i18n::move_action(mv, Language::En),
                    i18n::step_reason_text(reason, Language::En)
                );
                let explanation = if let Some(f) = i18n::formula_for_reason(reason) {
                    format!("{base_expl} [{}]", f.notation)
                } else {
                    base_expl
                };
                steps.push(SolvedStep {
                    mv,
                    reason,
                    formula_step,
                    explanation,
                    state_after: current,
                });
                total_moves += 1;
            }
            stages.push(Stage {
                kind,
                name: i18n::stage_name(kind, Language::En),
                goal: i18n::stage_goal(kind, Language::En),
                tip: i18n::stage_tip(kind, Language::En),
                steps,
            });
        }

        Self {
            method,
            initial,
            stages,
            total_moves,
            elapsed_ms: started.elapsed().as_millis(),
        }
    }
}

/// Solve a cube using the requested method. Validates the cube first.
pub fn solve(cube: &Cube, method: SolverMethod) -> Result<Solution, String> {
    crate::cube::validate_cube(cube).map_err(|e| e.to_string())?;
    match method {
        SolverMethod::Beginner => beginner::solve(cube),
        SolverMethod::Kociemba => kociemba::solve(cube),
    }
}

/// Pre-initialize Kociemba lookup tables on a background thread so the first solve is instant.
pub fn warm_up_kociemba_async() {
    std::thread::spawn(|| {
        kociemba::warm_up();
    });
}
