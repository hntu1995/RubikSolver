use crate::cube::{validate_cube, Color, Cube, CubieCube, Face, Move, Turn};
use crate::i18n::{StageKind, StepReason};
use crate::solver::{Solution, SolverMethod};
use std::time::Instant;

/// Side faces in clockwise order viewed from `U`: `[F, R, B, L]`.
const SIDE_FACES: [Face; 4] = [Face::F, Face::R, Face::B, Face::L];

/// Proper 3D rotation mapping a cube whose `white_face` should sit on `D`
/// into canonical orientation. `map[orig_face] = canon_face`.
fn canonical_face_map(white_face: Face) -> [Face; 6] {
    match white_face {
        Face::D => [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B], // identity
        Face::U => [Face::D, Face::L, Face::F, Face::U, Face::R, Face::B], // z2
        Face::F => [Face::F, Face::R, Face::D, Face::B, Face::L, Face::U], // x'
        Face::B => [Face::B, Face::R, Face::U, Face::F, Face::L, Face::D], // x
        Face::R => [Face::R, Face::D, Face::F, Face::L, Face::U, Face::B], // z
        Face::L => [Face::L, Face::U, Face::F, Face::R, Face::D, Face::B], // z'
    }
}

/// Invert a `[Face; 6]` permutation map.
fn invert_face_map(map: [Face; 6]) -> [Face; 6] {
    let mut inv = [Face::U; 6];
    for orig in Face::ALL {
        inv[map[orig.index()].index()] = orig;
    }
    inv
}

/// Build the canonical `Cube` (where `white_face` sits at `D`) by rotating
/// 3D sticker coordinates via the proper rotation induced by `map`.
fn rotate_cube_by_map(orig: &Cube, map: [Face; 6]) -> Cube {
    let basis = |f: Face| -> ([i32; 3], [i32; 3], [i32; 3]) {
        match f {
            Face::U => ([0, 1, 0], [1, 0, 0], [0, 0, 1]),
            Face::D => ([0, -1, 0], [1, 0, 0], [0, 0, -1]),
            Face::F => ([0, 0, 1], [1, 0, 0], [0, -1, 0]),
            Face::B => ([0, 0, -1], [-1, 0, 0], [0, -1, 0]),
            Face::R => ([1, 0, 0], [0, 0, -1], [0, -1, 0]),
            Face::L => ([-1, 0, 0], [0, 0, 1], [0, -1, 0]),
        }
    };

    let vec_to_face = |v: [i32; 3]| -> Face {
        match v {
            [0, 1, 0] => Face::U,
            [0, -1, 0] => Face::D,
            [0, 0, 1] => Face::F,
            [0, 0, -1] => Face::B,
            [1, 0, 0] => Face::R,
            [-1, 0, 0] => Face::L,
            _ => unreachable!("invalid basis vector {:?}", v),
        }
    };

    let rot_vec = |v: [i32; 3]| -> [i32; 3] {
        let f = vec_to_face(v);
        basis(map[f.index()]).0
    };

    let mut out = Cube::solved();
    for f in Face::ALL {
        let (n, r, d) = basis(f);
        let rn = rot_vec(n);
        let rr = rot_vec(r);
        let rd = rot_vec(d);

        let nf = vec_to_face(rn);
        let (_, nr, nd) = basis(nf);

        for row in 0..3 {
            for col in 0..3 {
                let u = col as i32 - 1;
                let v = row as i32 - 1;
                let p = [
                    u * rr[0] + v * rd[0],
                    u * rr[1] + v * rd[1],
                    u * rr[2] + v * rd[2],
                ];
                let n_col = (p[0] * nr[0] + p[1] * nr[1] + p[2] * nr[2] + 1) as usize;
                let n_row = (p[0] * nd[0] + p[1] * nd[1] + p[2] * nd[2] + 1) as usize;
                out.set(nf, n_row, n_col, orig.get(f, row, col));
            }
        }
    }
    out
}

/// Rotate a single canonical move relative to `front_slot` (`0=F, 1=R, 2=B, 3=L`).
#[inline]
fn rel_face(face: Face, front_slot: usize) -> Face {
    match face {
        Face::U => Face::U,
        Face::D => Face::D,
        Face::F => SIDE_FACES[front_slot % 4],
        Face::R => SIDE_FACES[(front_slot + 1) % 4],
        Face::B => SIDE_FACES[(front_slot + 2) % 4],
        Face::L => SIDE_FACES[(front_slot + 3) % 4],
    }
}

#[inline]
fn rel_move(mv: Move, front_slot: usize) -> Move {
    Move::new(rel_face(mv.face, front_slot), mv.turn)
}

type TaggedMove = (Move, StepReason, Option<(u8, u8)>);

/// Simplify a tagged move sequence (merging/canceling same-face and commuting opposite-face
/// turns) while keeping the surviving move's `StepReason`. If two moves merge into one,
/// `formula_step` is cleared to `None` so highlighted token indices stay accurate.
fn simplify_tagged_moves(moves: &[TaggedMove]) -> Vec<TaggedMove> {
    let mut out: Vec<TaggedMove> = Vec::with_capacity(moves.len());
    for &(mv, reason, fstep) in moves {
        if let Some((last_mv, _, _)) = out.last().copied() {
            if last_mv.face == mv.face {
                let total = (last_mv.turn.quarter_turns() + mv.turn.quarter_turns()) % 4;
                let (_, prev_reason, _) = out.pop().unwrap();
                if let Some(turn) = Turn::from_quarter_turns(total) {
                    out.push((Move::new(mv.face, turn), prev_reason, None));
                }
                continue;
            }
            if last_mv.face == mv.face.opposite() && out.len() >= 2 {
                let (prev_mv, prev_reason, _) = out[out.len() - 2];
                if prev_mv.face == mv.face {
                    let total = (prev_mv.turn.quarter_turns() + mv.turn.quarter_turns()) % 4;
                    out.remove(out.len() - 2);
                    if let Some(turn) = Turn::from_quarter_turns(total) {
                        if prev_mv.face.index() < last_mv.face.index() {
                            let opp = out.pop().unwrap();
                            out.push((Move::new(mv.face, turn), prev_reason, None));
                            out.push(opp);
                        } else {
                            out.push((Move::new(mv.face, turn), reason, None));
                        }
                    }
                    continue;
                }
            }
        }
        out.push((mv, reason, fstep));
    }
    out
}

struct Recorder {
    cc: CubieCube,
    stage_moves: Vec<TaggedMove>,
}

impl Recorder {
    fn new(cc: CubieCube) -> Self {
        Self {
            cc,
            stage_moves: Vec::new(),
        }
    }

    fn do_move(&mut self, mv: Move, reason: StepReason) {
        self.cc.apply_move(mv);
        self.stage_moves.push((mv, reason, None));
    }

    fn do_rel(&mut self, front_slot: usize, moves: &[Move], reason: StepReason) {
        for &m in moves {
            self.do_move(rel_move(m, front_slot), reason);
        }
    }

    fn do_formula(&mut self, front_slot: usize, moves: &[Move], reason: StepReason) {
        let total = moves.len() as u8;
        for (i, &m) in moves.iter().enumerate() {
            let mv = rel_move(m, front_slot);
            self.cc.apply_move(mv);
            self.stage_moves.push((mv, reason, Some(((i + 1) as u8, total))));
        }
    }

    fn do_u_turns(&mut self, cw_steps: usize, reason: StepReason) {
        match cw_steps % 4 {
            1 => self.do_move(Move::cw(Face::U), reason),
            2 => self.do_move(Move::double(Face::U), reason),
            3 => self.do_move(Move::ccw(Face::U), reason),
            _ => {}
        }
    }

    fn take_simplified(&mut self) -> Vec<TaggedMove> {
        let raw = std::mem::take(&mut self.stage_moves);
        simplify_tagged_moves(&raw)
    }
}

fn find_edge(cc: &CubieCube, target: u8) -> usize {
    cc.ep.iter().position(|&e| e == target).unwrap()
}

fn find_corner(cc: &CubieCube, target: u8) -> usize {
    cc.cp.iter().position(|&c| c == target).unwrap()
}

/// Stage 1: White Cross (`DF=5, DR=4, DB=7, DL=6`).
fn stage_white_cross(rec: &mut Recorder) -> Result<Vec<TaggedMove>, String> {
    const D_EDGES: [u8; 4] = [5, 4, 7, 6];
    const U_EDGES: [usize; 4] = [1, 0, 3, 2]; // UF=1, UR=0, UB=3, UL=2
    const E_EDGES: [usize; 4] = [8, 11, 10, 9]; // FR=8, BR=11, BL=10, FL=9

    for target_slot in 0..4 {
        let edge_id = D_EDGES[target_slot];
        let target_pos = edge_id as usize;

        for _guard in 0..16 {
            if rec.cc.ep[target_pos] == edge_id && rec.cc.eo[target_pos] == 0 {
                break;
            }
            let pos = find_edge(&rec.cc, edge_id);

            if let Some(d_slot) = D_EDGES.iter().position(|&e| e as usize == pos) {
                rec.do_rel(d_slot, &[Move::double(Face::F)], StepReason::LiftBottomEdge);
                continue;
            }

            if let Some(e_slot) = E_EDGES.iter().position(|&e| e == pos) {
                rec.do_rel(
                    e_slot,
                    &[Move::cw(Face::R), Move::cw(Face::U), Move::ccw(Face::R)],
                    StepReason::LiftMiddleEdge,
                );
                continue;
            }

            let u_slot = U_EDGES.iter().position(|&e| e == pos).unwrap();
            let cw_steps = (u_slot + 4 - target_slot) % 4;
            rec.do_u_turns(cw_steps, StepReason::AlignTopEdge);

            let uf_pos = U_EDGES[target_slot];
            if rec.cc.eo[uf_pos] == 0 {
                rec.do_rel(
                    target_slot,
                    &[Move::double(Face::F)],
                    StepReason::InsertCrossDirect,
                );
            } else {
                rec.do_formula(
                    target_slot,
                    &[
                        Move::ccw(Face::U),
                        Move::ccw(Face::R),
                        Move::cw(Face::F),
                        Move::cw(Face::R),
                    ],
                    StepReason::InsertCrossFlipped,
                );
            }
        }
        if rec.cc.ep[target_pos] != edge_id || rec.cc.eo[target_pos] != 0 {
            return Err("Stage 1 (Cross) failed to insert a bottom edge.".to_string());
        }
    }
    Ok(rec.take_simplified())
}

/// Stage 2: White Corners (`DFR=4, DRB=7, DBL=6, DLF=5`).
fn stage_white_corners(rec: &mut Recorder) -> Result<Vec<TaggedMove>, String> {
    const D_CORNERS: [u8; 4] = [4, 7, 6, 5];
    const U_CORNERS: [usize; 4] = [0, 3, 2, 1];
    const RIGHT_TRIGGER: [Move; 4] = [
        Move::cw(Face::R),
        Move::cw(Face::U),
        Move::ccw(Face::R),
        Move::ccw(Face::U),
    ];

    for target_slot in 0..4 {
        let corner_id = D_CORNERS[target_slot];
        let target_pos = corner_id as usize;

        for _guard in 0..16 {
            if rec.cc.cp[target_pos] == corner_id && rec.cc.co[target_pos] == 0 {
                break;
            }
            let pos = find_corner(&rec.cc, corner_id);

            if let Some(d_slot) = D_CORNERS.iter().position(|&c| c as usize == pos) {
                rec.do_formula(d_slot, &RIGHT_TRIGGER, StepReason::PopCornerToTop);
                continue;
            }

            let u_slot = U_CORNERS.iter().position(|&c| c == pos).unwrap();
            let cw_steps = (u_slot + 4 - target_slot) % 4;
            rec.do_u_turns(cw_steps, StepReason::AlignCornerAboveSlot);

            for _ in 0..6 {
                if rec.cc.cp[target_pos] == corner_id && rec.cc.co[target_pos] == 0 {
                    break;
                }
                rec.do_formula(target_slot, &RIGHT_TRIGGER, StepReason::RightTrigger);
            }
        }
        if rec.cc.cp[target_pos] != corner_id || rec.cc.co[target_pos] != 0 {
            return Err("Stage 2 (First Layer Corners) failed to insert a corner.".to_string());
        }
    }
    Ok(rec.take_simplified())
}

/// Stage 3: Middle Layer Edges (`FR=8, BR=11, BL=10, FL=9`).
fn stage_middle_edges(rec: &mut Recorder) -> Result<Vec<TaggedMove>, String> {
    const E_EDGES: [u8; 4] = [8, 11, 10, 9];
    const U_EDGES: [usize; 4] = [1, 0, 3, 2]; // UF, UR, UB, UL

    const INSERT_RIGHT: [Move; 8] = [
        Move::cw(Face::U),
        Move::cw(Face::R),
        Move::ccw(Face::U),
        Move::ccw(Face::R),
        Move::ccw(Face::U),
        Move::ccw(Face::F),
        Move::cw(Face::U),
        Move::cw(Face::F),
    ];
    const INSERT_LEFT: [Move; 8] = [
        Move::ccw(Face::U),
        Move::ccw(Face::L),
        Move::cw(Face::U),
        Move::cw(Face::L),
        Move::cw(Face::U),
        Move::cw(Face::F),
        Move::ccw(Face::U),
        Move::ccw(Face::F),
    ];

    for target_slot in 0..4 {
        let edge_id = E_EDGES[target_slot];
        let target_pos = edge_id as usize;

        for _guard in 0..8 {
            if rec.cc.ep[target_pos] == edge_id && rec.cc.eo[target_pos] == 0 {
                break;
            }
            let pos = find_edge(&rec.cc, edge_id);

            if let Some(e_slot) = E_EDGES.iter().position(|&e| e as usize == pos) {
                rec.do_formula(e_slot, &INSERT_RIGHT, StepReason::EjectMiddleEdge);
                continue;
            }

            let u_slot = U_EDGES.iter().position(|&e| e == pos).unwrap();
            let (fb_slot, rl_slot) = match target_slot {
                0 => (0, 1), // FR: F(0), R(1)
                1 => (2, 1), // BR: B(2), R(1)
                2 => (2, 3), // BL: B(2), L(3)
                3 => (0, 3), // FL: F(0), L(3)
                _ => unreachable!(),
            };

            let side_matches_fb = rec.cc.eo[pos] == 1;
            let align_slot = if side_matches_fb { fb_slot } else { rl_slot };
            let cw_steps = (u_slot + 4 - align_slot) % 4;
            rec.do_u_turns(cw_steps, StepReason::AlignMiddleEdge);

            let right_target = match align_slot {
                0 => 0,
                1 => 1,
                2 => 2,
                3 => 3,
                _ => unreachable!(),
            };
            if target_slot == right_target {
                rec.do_formula(align_slot, &INSERT_RIGHT, StepReason::InsertMiddleRight);
            } else {
                rec.do_formula(align_slot, &INSERT_LEFT, StepReason::InsertMiddleLeft);
            }
        }
        if rec.cc.ep[target_pos] != edge_id || rec.cc.eo[target_pos] != 0 {
            return Err("Stage 3 (Middle Layer) failed to insert an edge.".to_string());
        }
    }
    Ok(rec.take_simplified())
}

/// Stage 4: Yellow Cross (`U` edges oriented with `eo == 0`).
fn stage_yellow_cross(rec: &mut Recorder) -> Result<Vec<TaggedMove>, String> {
    const U_EDGES: [usize; 4] = [1, 0, 3, 2]; // UF, UR, UB, UL
    const FRURUF: [Move; 6] = [
        Move::cw(Face::F),
        Move::cw(Face::R),
        Move::cw(Face::U),
        Move::ccw(Face::R),
        Move::ccw(Face::U),
        Move::ccw(Face::F),
    ];

    for _ in 0..4 {
        let good = [
            rec.cc.eo[U_EDGES[0]] == 0,
            rec.cc.eo[U_EDGES[1]] == 0,
            rec.cc.eo[U_EDGES[2]] == 0,
            rec.cc.eo[U_EDGES[3]] == 0,
        ];
        let count = good.iter().filter(|&&b| b).count();
        if count == 4 {
            return Ok(rec.take_simplified());
        }
        if count == 0 {
            rec.do_formula(0, &FRURUF, StepReason::TopCrossAlg);
        } else if (good[0] && good[2]) || (good[1] && good[3]) {
            if good[0] && good[2] {
                rec.do_u_turns(1, StepReason::TopCrossAlign);
            }
            rec.do_formula(0, &FRURUF, StepReason::TopCrossAlg);
        } else {
            for _ in 0..4 {
                if rec.cc.eo[U_EDGES[2]] == 0 && rec.cc.eo[U_EDGES[3]] == 0 {
                    break;
                }
                rec.do_u_turns(1, StepReason::TopCrossAlign);
            }
            rec.do_formula(0, &FRURUF, StepReason::TopCrossAlg);
        }
    }

    if U_EDGES.iter().all(|&e| rec.cc.eo[e] == 0) {
        Ok(rec.take_simplified())
    } else {
        Err("Stage 4 (Top Cross) failed to orient top edges.".to_string())
    }
}

/// Stage 5: Align Yellow Cross (`U` edges match side centers).
fn stage_align_cross(rec: &mut Recorder) -> Result<Vec<TaggedMove>, String> {
    const U_EDGES: [usize; 4] = [1, 0, 3, 2]; // UF, UR, UB, UL
    const SUNE: [Move; 7] = [
        Move::cw(Face::R),
        Move::cw(Face::U),
        Move::ccw(Face::R),
        Move::cw(Face::U),
        Move::cw(Face::R),
        Move::double(Face::U),
        Move::ccw(Face::R),
    ];

    let align_best = |rec: &mut Recorder| -> usize {
        let mut best_u = 0usize;
        let mut best_cnt = 0usize;
        for u in 0..4 {
            let mut probe = rec.cc;
            for _ in 0..u {
                probe.apply_move(Move::cw(Face::U));
            }
            let cnt = U_EDGES.iter().filter(|&&e| probe.ep[e] as usize == e).count();
            if cnt > best_cnt {
                best_cnt = cnt;
                best_u = u;
            }
        }
        rec.do_u_turns(best_u, StepReason::AlignCrossTurn);
        best_cnt
    };

    for _ in 0..8 {
        let cnt = align_best(rec);
        if cnt == 4 {
            return Ok(rec.take_simplified());
        }
        let matched = [
            rec.cc.ep[U_EDGES[0]] as usize == U_EDGES[0],
            rec.cc.ep[U_EDGES[1]] as usize == U_EDGES[1],
            rec.cc.ep[U_EDGES[2]] as usize == U_EDGES[2],
            rec.cc.ep[U_EDGES[3]] as usize == U_EDGES[3],
        ];
        if (matched[0] && matched[2]) || (matched[1] && matched[3]) {
            rec.do_formula(0, &SUNE, StepReason::SuneAlg);
        } else {
            let face_slot = if matched[2] && matched[1] {
                0
            } else if matched[1] && matched[0] {
                3
            } else if matched[0] && matched[3] {
                2
            } else {
                1
            };
            rec.do_formula(face_slot, &SUNE, StepReason::SuneAlg);
        }
    }

    if U_EDGES.iter().all(|&e| rec.cc.ep[e] as usize == e) {
        Ok(rec.take_simplified())
    } else {
        Err("Stage 5 (Align Cross) failed to permute top edges.".to_string())
    }
}

/// Stage 6: Position Yellow Corners (every `U` corner sits in its home slot).
fn stage_position_corners(rec: &mut Recorder) -> Result<Vec<TaggedMove>, String> {
    const U_CORNERS: [usize; 4] = [0, 3, 2, 1]; // URF, UBR, ULB, UFL
    const NIKLAS: [Move; 8] = [
        Move::cw(Face::U),
        Move::cw(Face::R),
        Move::ccw(Face::U),
        Move::ccw(Face::L),
        Move::cw(Face::U),
        Move::ccw(Face::R),
        Move::ccw(Face::U),
        Move::cw(Face::L),
    ];

    for _ in 0..8 {
        let correct: Vec<usize> = (0..4)
            .filter(|&s| rec.cc.cp[U_CORNERS[s]] as usize == U_CORNERS[s])
            .collect();
        if correct.len() == 4 {
            return Ok(rec.take_simplified());
        }
        if let Some(&good_slot) = correct.first() {
            rec.do_formula(good_slot, &NIKLAS, StepReason::NiklasAlg);
        } else {
            rec.do_formula(0, &NIKLAS, StepReason::NiklasAlg);
        }
    }

    if U_CORNERS.iter().all(|&c| rec.cc.cp[c] as usize == c) {
        Ok(rec.take_simplified())
    } else {
        Err("Stage 6 (Position Corners) failed to permute top corners.".to_string())
    }
}

/// Stage 7: Orient Yellow Corners using paired `R' D' R D` cycles and final `U` alignment.
fn stage_orient_corners(rec: &mut Recorder) -> Result<Vec<TaggedMove>, String> {
    const RDRD: [Move; 4] = [
        Move::ccw(Face::R),
        Move::ccw(Face::D),
        Move::cw(Face::R),
        Move::cw(Face::D),
    ];

    for _ in 0..4 {
        for _ in 0..3 {
            if rec.cc.co[0] == 0 {
                break;
            }
            rec.do_formula(0, &RDRD, StepReason::TwistCornerCycle);
            rec.do_formula(0, &RDRD, StepReason::TwistCornerCycle);
        }
        rec.do_u_turns(1, StepReason::AdvanceTopCorner);
    }

    for u in 0..4 {
        let mut probe = rec.cc;
        for _ in 0..u {
            probe.apply_move(Move::cw(Face::U));
        }
        if probe.is_solved() {
            rec.do_u_turns(u, StepReason::FinalTopAlign);
            break;
        }
    }

    if rec.cc.is_solved() {
        Ok(rec.take_simplified())
    } else {
        Err("Stage 7 (Orient Corners) did not reach the solved state.".to_string())
    }
}

pub fn solve(cube: &Cube) -> Result<Solution, String> {
    let started = Instant::now();
    let _ = validate_cube(cube).map_err(|e| e.to_string())?;

    if cube.is_solved() {
        return Ok(Solution::from_stage_kinds(
            SolverMethod::Beginner,
            *cube,
            Vec::new(),
            started,
        ));
    }

    let base_color = Color::White;
    let base_face = Face::ALL
        .into_iter()
        .find(|&f| cube.center(f) == base_color)
        .unwrap_or(Face::D);
    let top_color = cube.center(base_face.opposite());

    let map = canonical_face_map(base_face);
    let inv_map = invert_face_map(map);

    let canon_cube = rotate_cube_by_map(cube, map);
    let canon_cc =
        validate_cube(&canon_cube).map_err(|e| format!("Internal rotation error: {e}"))?;

    let mut rec = Recorder::new(canon_cc);

    let s1 = stage_white_cross(&mut rec)?;
    let s2 = stage_white_corners(&mut rec)?;
    let s3 = stage_middle_edges(&mut rec)?;
    let s4 = stage_yellow_cross(&mut rec)?;
    let s5 = stage_align_cross(&mut rec)?;
    let s6 = stage_position_corners(&mut rec)?;
    let s7 = stage_orient_corners(&mut rec)?;

    let unmap_steps = |moves: Vec<TaggedMove>| -> Vec<TaggedMove> {
        moves
            .into_iter()
            .map(|(m, reason, fstep)| (Move::new(inv_map[m.face.index()], m.turn), reason, fstep))
            .collect()
    };

    let raw_stages = vec![
        (StageKind::WhiteCross { base: base_color }, unmap_steps(s1)),
        (StageKind::WhiteCorners { base: base_color }, unmap_steps(s2)),
        (StageKind::MiddleEdges, unmap_steps(s3)),
        (StageKind::TopCross { top: top_color }, unmap_steps(s4)),
        (StageKind::AlignTopCross { top: top_color }, unmap_steps(s5)),
        (StageKind::PositionTopCorners { top: top_color }, unmap_steps(s6)),
        (StageKind::OrientTopCorners { top: top_color }, unmap_steps(s7)),
    ];

    let stages = raw_stages
        .into_iter()
        .filter(|(_, steps)| !steps.is_empty())
        .collect();

    let sol = Solution::from_stage_kinds(SolverMethod::Beginner, *cube, stages, started);
    if !sol.state_at(sol.total_moves).is_solved() {
        return Err("Beginner solver produced an incomplete solution.".to_string());
    }
    Ok(sol)
}
