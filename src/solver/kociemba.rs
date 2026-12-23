use crate::cube::{validate_cube, Cube, CubieCube, Face, Move, Turn};
use crate::solver::{Solution, SolverMethod};
use std::collections::VecDeque;
use std::sync::OnceLock;
use std::time::Instant;

const N_TWIST: usize = 2187; // 3^7
const N_FLIP: usize = 2048; // 2^11
const N_SLICE: usize = 495; // C(12, 4)
const N_CP: usize = 40320; // 8!
const N_UD_EP: usize = 40320; // 8!
const N_E_EP: usize = 24; // 4!

/// The 10 moves allowed in Phase 2 (the G1 subgroup).
const PHASE2_MOVES: [Move; 10] = [
    Move::cw(Face::U),
    Move::double(Face::U),
    Move::ccw(Face::U),
    Move::cw(Face::D),
    Move::double(Face::D),
    Move::ccw(Face::D),
    Move::double(Face::R),
    Move::double(Face::L),
    Move::double(Face::F),
    Move::double(Face::B),
];

struct KociembaTables {
    twist_move: Vec<[u16; 18]>,
    flip_move: Vec<[u16; 18]>,
    slice_move: Vec<[u16; 18]>,

    cp_move: Vec<[u16; 10]>,
    ud_ep_move: Vec<[u16; 10]>,
    e_ep_move: Vec<[u16; 10]>,

    twist_slice_prune: Vec<u8>,
    flip_slice_prune: Vec<u8>,
    cp_e_prune: Vec<u8>,
    ud_ep_e_prune: Vec<u8>,
}

static TABLES: OnceLock<KociembaTables> = OnceLock::new();

pub fn warm_up() {
    let _ = TABLES.get_or_init(KociembaTables::build);
}

fn ncr(n: usize, r: usize) -> usize {
    if r > n {
        return 0;
    }
    let r = r.min(n - r);
    let mut num = 1usize;
    let mut den = 1usize;
    for i in 0..r {
        num *= n - i;
        den *= i + 1;
    }
    num / den
}

// --- Phase 1 coordinate conversions ---

fn get_twist(cc: &CubieCube) -> u16 {
    let mut idx = 0u16;
    for i in 0..7 {
        idx = idx * 3 + cc.co[i] as u16;
    }
    idx
}

fn set_twist(cc: &mut CubieCube, mut twist: u16) {
    let mut sum = 0u8;
    for i in (0..7).rev() {
        let d = (twist % 3) as u8;
        cc.co[i] = d;
        sum += d;
        twist /= 3;
    }
    cc.co[7] = (3 - (sum % 3)) % 3;
}

fn get_flip(cc: &CubieCube) -> u16 {
    let mut idx = 0u16;
    for i in 0..11 {
        idx = (idx << 1) | cc.eo[i] as u16;
    }
    idx
}

fn set_flip(cc: &mut CubieCube, mut flip: u16) {
    let mut parity = 0u8;
    for i in (0..11).rev() {
        let d = (flip & 1) as u8;
        cc.eo[i] = d;
        parity ^= d;
        flip >>= 1;
    }
    cc.eo[11] = parity;
}

/// Rank of the 4 E-slice edges (`ep[i] >= 8`) among slots `0..12`.
/// Solved state (`{8, 9, 10, 11}`) has rank `0`.
fn get_slice(cc: &CubieCube) -> u16 {
    let mut s = 0usize;
    let mut k = 0usize;
    for j in 0..12 {
        let i = 11 - j;
        if cc.ep[i] >= 8 {
            k += 1;
        } else if k < 4 {
            s += ncr(11 - j, 3 - k);
        }
    }
    s as u16
}

fn set_slice(cc: &mut CubieCube, mut idx: u16) {
    let mut rem = idx as usize;
    let mut slice_edge = 8u8;
    let mut other_edge = 0u8;
    let mut k = 0usize;

    for j in 0..12 {
        let i = 11 - j;
        if k < 4 {
            let skip = ncr(11 - j, 3 - k);
            if rem < skip {
                cc.ep[i] = slice_edge;
                slice_edge += 1;
                k += 1;
            } else {
                rem -= skip;
                cc.ep[i] = other_edge;
                other_edge += 1;
            }
        } else {
            cc.ep[i] = other_edge;
            other_edge += 1;
        }
    }
    let _ = idx;
    idx = 0;
    let _ = idx;
}

// --- Phase 2 permutation rank/unrank (Lehmer code) ---

const FACT: [usize; 9] = [1, 1, 2, 6, 24, 120, 720, 5040, 40320];

fn rank_perm<const N: usize>(perm: &[u8; N]) -> u16 {
    let mut idx = 0usize;
    for i in 0..N {
        let mut smaller = 0usize;
        for j in (i + 1)..N {
            if perm[j] < perm[i] {
                smaller += 1;
            }
        }
        idx += smaller * FACT[N - 1 - i];
    }
    idx as u16
}

fn unrank_perm<const N: usize>(mut idx: usize) -> [u8; N] {
    let mut elems: [u8; N] = [0; N];
    for i in 0..N {
        elems[i] = i as u8;
    }
    let mut out = [0u8; N];
    for i in 0..N {
        let f = FACT[N - 1 - i];
        let q = idx / f;
        idx %= f;
        out[i] = elems[q];
        for j in q..(N - 1 - i) {
            elems[j] = elems[j + 1];
        }
    }
    out
}

fn get_cp(cc: &CubieCube) -> u16 {
    rank_perm(&cc.cp)
}

fn get_ud_ep(cc: &CubieCube) -> u16 {
    let mut p = [0u8; 8];
    p.copy_from_slice(&cc.ep[0..8]);
    rank_perm(&p)
}

fn get_e_ep(cc: &CubieCube) -> u16 {
    let p = [
        cc.ep[8] - 8,
        cc.ep[9] - 8,
        cc.ep[10] - 8,
        cc.ep[11] - 8,
    ];
    rank_perm(&p)
}

fn build_prune_table<const NM: usize>(
    n_a: usize,
    n_b: usize,
    move_a: &[[u16; NM]],
    move_b: &[[u16; NM]],
) -> Vec<u8> {
    let total = n_a * n_b;
    let mut table = vec![u8::MAX; total];
    table[0] = 0;
    let mut queue = VecDeque::with_capacity(total / 2);
    queue.push_back((0u16, 0u16));

    while let Some((a, b)) = queue.pop_front() {
        let d = table[a as usize * n_b + b as usize];
        let nd = d + 1;
        let row_a = &move_a[a as usize];
        let row_b = &move_b[b as usize];
        for m in 0..NM {
            let na = row_a[m];
            let nb = row_b[m];
            let idx = na as usize * n_b + nb as usize;
            if table[idx] == u8::MAX {
                table[idx] = nd;
                queue.push_back((na, nb));
            }
        }
    }
    table
}

impl KociembaTables {
    fn build() -> Self {
        let move_cubies: [CubieCube; 18] = std::array::from_fn(|i| CubieCube::move_cubie(Move::ALL[i]));
        let p2_cubies: [CubieCube; 10] = std::array::from_fn(|i| CubieCube::move_cubie(PHASE2_MOVES[i]));

        // Phase 1 move tables
        let mut twist_move = vec![[0u16; 18]; N_TWIST];
        for t in 0..N_TWIST {
            let mut cc = CubieCube::solved();
            set_twist(&mut cc, t as u16);
            for m in 0..18 {
                let next = cc.multiply(&move_cubies[m]);
                twist_move[t][m] = get_twist(&next);
            }
        }

        let mut flip_move = vec![[0u16; 18]; N_FLIP];
        for f in 0..N_FLIP {
            let mut cc = CubieCube::solved();
            set_flip(&mut cc, f as u16);
            for m in 0..18 {
                let next = cc.multiply(&move_cubies[m]);
                flip_move[f][m] = get_flip(&next);
            }
        }

        let mut slice_move = vec![[0u16; 18]; N_SLICE];
        for s in 0..N_SLICE {
            let mut cc = CubieCube::solved();
            set_slice(&mut cc, s as u16);
            for m in 0..18 {
                let next = cc.multiply(&move_cubies[m]);
                slice_move[s][m] = get_slice(&next);
            }
        }

        // Phase 2 move tables (only permute indices directly for maximum build speed)
        let mut cp_move = vec![[0u16; 10]; N_CP];
        for idx in 0..N_CP {
            let p = unrank_perm::<8>(idx);
            for m in 0..10 {
                let mp = &p2_cubies[m].cp;
                let np: [u8; 8] = std::array::from_fn(|i| p[mp[i] as usize]);
                cp_move[idx][m] = rank_perm(&np);
            }
        }

        let mut ud_ep_move = vec![[0u16; 10]; N_UD_EP];
        for idx in 0..N_UD_EP {
            let p = unrank_perm::<8>(idx);
            for m in 0..10 {
                let mp = &p2_cubies[m].ep;
                let np: [u8; 8] = std::array::from_fn(|i| p[mp[i] as usize]);
                ud_ep_move[idx][m] = rank_perm(&np);
            }
        }

        let mut e_ep_move = vec![[0u16; 10]; N_E_EP];
        for idx in 0..N_E_EP {
            let p = unrank_perm::<4>(idx);
            for m in 0..10 {
                let mp = &p2_cubies[m].ep;
                let np: [u8; 4] = std::array::from_fn(|i| p[(mp[8 + i] - 8) as usize]);
                e_ep_move[idx][m] = rank_perm(&np);
            }
        }

        // Pruning tables via BFS
        let twist_slice_prune = build_prune_table::<18>(N_TWIST, N_SLICE, &twist_move, &slice_move);
        let flip_slice_prune = build_prune_table::<18>(N_FLIP, N_SLICE, &flip_move, &slice_move);
        let cp_e_prune = build_prune_table::<10>(N_CP, N_E_EP, &cp_move, &e_ep_move);
        let ud_ep_e_prune = build_prune_table::<10>(N_UD_EP, N_E_EP, &ud_ep_move, &e_ep_move);

        Self {
            twist_move,
            flip_move,
            slice_move,
            cp_move,
            ud_ep_move,
            e_ep_move,
            twist_slice_prune,
            flip_slice_prune,
            cp_e_prune,
            ud_ep_e_prune,
        }
    }
}

/// Skip same face consecutively, and enforce canonical order on commuting opposite faces:
/// `U` before `D`, `R` before `L`, `F` before `B`.
#[inline]
fn is_redundant(prev: Option<Face>, next: Face) -> bool {
    let Some(p) = prev else { return false };
    if p == next {
        return true;
    }
    p == next.opposite() && p.index() > next.index()
}

fn search_phase2(
    tables: &KociembaTables,
    cp: u16,
    ud_ep: u16,
    e_ep: u16,
    depth: u8,
    prev_face: Option<Face>,
    path: &mut Vec<Move>,
) -> bool {
    if cp == 0 && ud_ep == 0 && e_ep == 0 {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let h1 = tables.cp_e_prune[cp as usize * N_E_EP + e_ep as usize];
    let h2 = tables.ud_ep_e_prune[ud_ep as usize * N_E_EP + e_ep as usize];
    if h1.max(h2) > depth {
        return false;
    }

    for m in 0..10 {
        let mv = PHASE2_MOVES[m];
        if is_redundant(prev_face, mv.face) {
            continue;
        }
        let ncp = tables.cp_move[cp as usize][m];
        let nud = tables.ud_ep_move[ud_ep as usize][m];
        let ne = tables.e_ep_move[e_ep as usize][m];
        path.push(mv);
        if search_phase2(tables, ncp, nud, ne, depth - 1, Some(mv.face), path) {
            return true;
        }
        path.pop();
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn search_phase1(
    tables: &KociembaTables,
    initial: &CubieCube,
    twist: u16,
    flip: u16,
    slice: u16,
    depth: u8,
    max_total: u8,
    prev_face: Option<Face>,
    p1: &mut Vec<Move>,
    p2: &mut Vec<Move>,
) -> bool {
    let h1 = tables.twist_slice_prune[twist as usize * N_SLICE + slice as usize];
    let h2 = tables.flip_slice_prune[flip as usize * N_SLICE + slice as usize];
    let h = h1.max(h2);
    if h > depth {
        return false;
    }

    if depth == 0 {
        if twist != 0 || flip != 0 || slice != 0 {
            return false;
        }
        // Compute cubie state at the end of Phase 1 and attempt Phase 2
        let mut mid = *initial;
        for &mv in p1.iter() {
            mid.apply_move(mv);
        }
        let cp = get_cp(&mid);
        let ud_ep = get_ud_ep(&mid);
        let e_ep = get_e_ep(&mid);

        let max_d2 = max_total.saturating_sub(p1.len() as u8);
        let min_d2 = tables.cp_e_prune[cp as usize * N_E_EP + e_ep as usize]
            .max(tables.ud_ep_e_prune[ud_ep as usize * N_E_EP + e_ep as usize]);
        if min_d2 > max_d2 {
            return false;
        }
        for d2 in min_d2..=max_d2 {
            p2.clear();
            if search_phase2(tables, cp, ud_ep, e_ep, d2, prev_face, p2) {
                return true;
            }
        }
        return false;
    }

    for m in 0..18 {
        let mv = Move::ALL[m];
        if is_redundant(prev_face, mv.face) {
            continue;
        }
        // Avoid ending Phase 1 with a move that is already in Phase 2 unless we're strictly reducing h
        let nt = tables.twist_move[twist as usize][m];
        let nf = tables.flip_move[flip as usize][m];
        let ns = tables.slice_move[slice as usize][m];

        if depth == 1 && (nt != 0 || nf != 0 || ns != 0) {
            continue;
        }

        // Slight optimization: skip quarter-turns of R/L/F/B only when it cannot reach G1 —
        // handled naturally by `h > depth`.
        if depth == 1 && matches!(mv.face, Face::U | Face::D) && mv.turn == Turn::Cw && p1.is_empty() && false {
            continue;
        }

        p1.push(mv);
        if search_phase1(
            tables,
            initial,
            nt,
            nf,
            ns,
            depth - 1,
            max_total,
            Some(mv.face),
            p1,
            p2,
        ) {
            return true;
        }
        p1.pop();
    }
    false
}

/// Find a near-optimal `(phase1_moves, phase2_moves)` pair using Kociemba's two-phase algorithm.
pub fn solve_raw(cc: &CubieCube, max_len: u8) -> Option<(Vec<Move>, Vec<Move>)> {
    if cc.is_solved() {
        return Some((Vec::new(), Vec::new()));
    }
    let tables = TABLES.get_or_init(KociembaTables::build);

    let twist = get_twist(cc);
    let flip = get_flip(cc);
    let slice = get_slice(cc);

    let mut p1 = Vec::with_capacity(14);
    let mut p2 = Vec::with_capacity(18);

    // Phase 1 iterative deepening up to 12 moves
    let min_d1 = tables.twist_slice_prune[twist as usize * N_SLICE + slice as usize]
        .max(tables.flip_slice_prune[flip as usize * N_SLICE + slice as usize]);

    for d1 in min_d1..=12.min(max_len) {
        p1.clear();
        p2.clear();
        if search_phase1(tables, cc, twist, flip, slice, d1, max_len, None, &mut p1, &mut p2) {
            return Some((p1, p2));
        }
    }
    None
}

pub fn solve(cube: &Cube) -> Result<Solution, String> {
    let started = Instant::now();
    let cc = validate_cube(cube).map_err(|e| e.to_string())?;

    if cube.is_solved() {
        return Ok(Solution::from_stage_kinds(
            SolverMethod::Kociemba,
            *cube,
            Vec::new(),
            started,
        ));
    }

    let (p1, p2) = solve_raw(&cc, 22)
        .or_else(|| solve_raw(&cc, 26))
        .ok_or_else(|| "Kociemba solver could not find a solution within depth limit.".to_string())?;

    let mut stages = Vec::new();
    if !p1.is_empty() {
        let steps = p1
            .into_iter()
            .map(|mv| (mv, crate::i18n::StepReason::KociembaOrientSlice, None))
            .collect();
        stages.push((crate::i18n::StageKind::KociembaPhase1, steps));
    }
    if !p2.is_empty() {
        let steps = p2
            .into_iter()
            .map(|mv| (mv, crate::i18n::StepReason::KociembaPermute, None))
            .collect();
        stages.push((crate::i18n::StageKind::KociembaPhase2, steps));
    }

    Ok(Solution::from_stage_kinds(
        SolverMethod::Kociemba,
        *cube,
        stages,
        started,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coord_roundtrip() {
        let mut cc = CubieCube::solved();
        assert_eq!(get_twist(&cc), 0);
        assert_eq!(get_flip(&cc), 0);
        assert_eq!(get_slice(&cc), 0);
        assert_eq!(get_cp(&cc), 0);
        assert_eq!(get_ud_ep(&cc), 0);
        assert_eq!(get_e_ep(&cc), 0);

        for s in 0..N_SLICE {
            set_slice(&mut cc, s as u16);
            assert_eq!(get_slice(&cc), s as u16, "slice mismatch at {s}");
        }
        for t in 0..N_TWIST {
            set_twist(&mut cc, t as u16);
            assert_eq!(get_twist(&cc), t as u16, "twist mismatch at {t}");
        }
        for f in 0..N_FLIP {
            set_flip(&mut cc, f as u16);
            assert_eq!(get_flip(&cc), f as u16, "flip mismatch at {f}");
        }
    }
}
