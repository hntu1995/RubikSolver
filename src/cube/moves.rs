use crate::cube::model::Face;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Turn {
    Cw = 1,
    Double = 2,
    Ccw = 3,
}

impl Turn {
    pub const fn quarter_turns(self) -> u8 {
        self as u8
    }

    pub const fn from_quarter_turns(q: u8) -> Option<Self> {
        match q % 4 {
            1 => Some(Turn::Cw),
            2 => Some(Turn::Double),
            3 => Some(Turn::Ccw),
            _ => None,
        }
    }

    pub const fn inverse(self) -> Self {
        match self {
            Turn::Cw => Turn::Ccw,
            Turn::Double => Turn::Double,
            Turn::Ccw => Turn::Cw,
        }
    }

    pub const fn suffix(self) -> &'static str {
        match self {
            Turn::Cw => "",
            Turn::Double => "2",
            Turn::Ccw => "'",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    pub face: Face,
    pub turn: Turn,
}

impl Move {
    pub const fn new(face: Face, turn: Turn) -> Self {
        Self { face, turn }
    }

    pub const fn cw(face: Face) -> Self {
        Self::new(face, Turn::Cw)
    }

    pub const fn double(face: Face) -> Self {
        Self::new(face, Turn::Double)
    }

    pub const fn ccw(face: Face) -> Self {
        Self::new(face, Turn::Ccw)
    }

    /// All 18 face moves in `(U, R, F, D, L, B) × (CW, 2, CCW)` order.
    pub const ALL: [Move; 18] = [
        Move::cw(Face::U),
        Move::double(Face::U),
        Move::ccw(Face::U),
        Move::cw(Face::R),
        Move::double(Face::R),
        Move::ccw(Face::R),
        Move::cw(Face::F),
        Move::double(Face::F),
        Move::ccw(Face::F),
        Move::cw(Face::D),
        Move::double(Face::D),
        Move::ccw(Face::D),
        Move::cw(Face::L),
        Move::double(Face::L),
        Move::ccw(Face::L),
        Move::cw(Face::B),
        Move::double(Face::B),
        Move::ccw(Face::B),
    ];

    pub const fn index(self) -> usize {
        self.face.index() * 3 + (self.turn.quarter_turns() as usize - 1)
    }

    pub const fn from_index(idx: usize) -> Option<Self> {
        if idx < 18 {
            Some(Self::ALL[idx])
        } else {
            None
        }
    }

    pub const fn inverse(self) -> Self {
        Self {
            face: self.face,
            turn: self.turn.inverse(),
        }
    }

    pub fn notation(self) -> String {
        format!("{}{}", self.face.char(), self.turn.suffix())
    }

    pub fn human_description(self) -> String {
        let dir = match self.turn {
            Turn::Cw => "clockwise 90°",
            Turn::Double => "180° (half turn)",
            Turn::Ccw => "counter-clockwise 90°",
        };
        format!("Turn {} face {}", self.face.name(), dir)
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.face.char(), self.turn.suffix())
    }
}

/// Parse Singmaster notation such as `"R U R' U' F2"`.
/// Accepts ASCII `'` and curly `’`, ignores extra whitespace and commas.
pub fn parse_moves(input: &str) -> Result<Vec<Move>, String> {
    let normalized = input.replace(['’', '‘', '`'], "'").replace(',', " ");
    let mut moves = Vec::new();
    for raw in normalized.split_whitespace() {
        let mut chars = raw.chars();
        let face_ch = match chars.next() {
            Some(c) => c,
            None => continue,
        };
        let face = match face_ch.to_ascii_uppercase() {
            'U' => Face::U,
            'R' => Face::R,
            'F' => Face::F,
            'D' => Face::D,
            'L' => Face::L,
            'B' => Face::B,
            _ => {
                return Err(format!(
                    "Invalid move token '{raw}' (expected U, R, F, D, L, or B)"
                ));
            }
        };
        let rest: String = chars.collect();
        let turn = match rest.as_str() {
            "" => Turn::Cw,
            "2" | "2'" | "'2" => Turn::Double,
            "'" | "3" => Turn::Ccw,
            _ => return Err(format!("Invalid modifier in move token '{raw}'")),
        };
        moves.push(Move::new(face, turn));
    }
    Ok(moves)
}

pub fn format_moves(moves: &[Move]) -> String {
    moves
        .iter()
        .map(|m| m.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Simplify a move sequence by merging/canceling adjacent same-face turns,
/// including commuting opposite-face turns (e.g. `U D U'` -> `D`).
pub fn simplify_moves(moves: &[Move]) -> Vec<Move> {
    let mut out: Vec<Move> = Vec::with_capacity(moves.len());
    for &mv in moves {
        push_simplified(&mut out, mv);
    }
    out
}

fn push_simplified(out: &mut Vec<Move>, mv: Move) {
    // Check if we can merge with the last move or the one before an opposite face.
    if let Some(last) = out.last().copied() {
        if last.face == mv.face {
            let total = (last.turn.quarter_turns() + mv.turn.quarter_turns()) % 4;
            out.pop();
            if let Some(turn) = Turn::from_quarter_turns(total) {
                out.push(Move::new(mv.face, turn));
            }
            return;
        }
        if last.face == mv.face.opposite() && out.len() >= 2 {
            let prev = out[out.len() - 2];
            if prev.face == mv.face {
                let total = (prev.turn.quarter_turns() + mv.turn.quarter_turns()) % 4;
                out.remove(out.len() - 2);
                if let Some(turn) = Turn::from_quarter_turns(total) {
                    // Canonical order for opposite faces (keep lower face index first)
                    if prev.face.index() < last.face.index() {
                        let opp = out.pop().unwrap();
                        out.push(Move::new(mv.face, turn));
                        out.push(opp);
                    } else {
                        out.push(Move::new(mv.face, turn));
                    }
                }
                return;
            }
        }
    }
    out.push(mv);
}

/// Generate a WCA-style random scramble of length `len`.
pub fn random_scramble(len: usize) -> Vec<Move> {
    let mut rng = rand::thread_rng();
    random_scramble_with_rng(len, &mut rng)
}

/// Generate a deterministic random scramble for reproducible tests.
pub fn random_scramble_seeded(len: usize, seed: u64) -> Vec<Move> {
    let mut rng = StdRng::seed_from_u64(seed);
    random_scramble_with_rng(len, &mut rng)
}

fn random_scramble_with_rng<R: Rng>(len: usize, rng: &mut R) -> Vec<Move> {
    let mut moves = Vec::with_capacity(len);
    let mut prev: Option<Face> = None;
    let mut prev2: Option<Face> = None;
    let turns = [Turn::Cw, Turn::Double, Turn::Ccw];

    for _ in 0..len {
        let face = loop {
            let candidate = Face::ALL[rng.gen_range(0..6)];
            if Some(candidate) == prev {
                continue;
            }
            if let (Some(p1), Some(p2)) = (prev, prev2) {
                if candidate == p2 && p1 == p2.opposite() {
                    continue;
                }
            }
            break candidate;
        };
        let turn = turns[rng.gen_range(0..3)];
        moves.push(Move::new(face, turn));
        prev2 = prev;
        prev = Some(face);
    }
    moves
}
