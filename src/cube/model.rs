use crate::cube::validate::ValidationError;
use crate::cube::moves::{Move, Turn};
use std::fmt;

/// The six faces of a Rubik's Cube in standard Kociemba order (U, R, F, D, L, B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Face {
    U = 0,
    R = 1,
    F = 2,
    D = 3,
    L = 4,
    B = 5,
}

impl Face {
    pub const ALL: [Face; 6] = [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn from_index(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Face::U),
            1 => Some(Face::R),
            2 => Some(Face::F),
            3 => Some(Face::D),
            4 => Some(Face::L),
            5 => Some(Face::B),
            _ => None,
        }
    }

    pub const fn char(self) -> char {
        match self {
            Face::U => 'U',
            Face::R => 'R',
            Face::F => 'F',
            Face::D => 'D',
            Face::L => 'L',
            Face::B => 'B',
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Face::U => "Up",
            Face::R => "Right",
            Face::F => "Front",
            Face::D => "Down",
            Face::L => "Left",
            Face::B => "Back",
        }
    }

    pub const fn opposite(self) -> Face {
        match self {
            Face::U => Face::D,
            Face::D => Face::U,
            Face::R => Face::L,
            Face::L => Face::R,
            Face::F => Face::B,
            Face::B => Face::F,
        }
    }

    pub const fn default_color(self) -> Color {
        match self {
            Face::U => Color::White,
            Face::R => Color::Red,
            Face::F => Color::Green,
            Face::D => Color::Yellow,
            Face::L => Color::Orange,
            Face::B => Color::Blue,
        }
    }
}

impl fmt::Display for Face {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.char())
    }
}

/// The six sticker colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Color {
    White = 0,
    Red = 1,
    Green = 2,
    Yellow = 3,
    Orange = 4,
    Blue = 5,
}

impl Color {
    pub const ALL: [Color; 6] = [
        Color::White,
        Color::Red,
        Color::Green,
        Color::Yellow,
        Color::Orange,
        Color::Blue,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Color::White => "White",
            Color::Red => "Red",
            Color::Green => "Green",
            Color::Yellow => "Yellow",
            Color::Orange => "Orange",
            Color::Blue => "Blue",
        }
    }

    pub const fn short(self) -> char {
        match self {
            Color::White => 'W',
            Color::Red => 'R',
            Color::Green => 'G',
            Color::Yellow => 'Y',
            Color::Orange => 'O',
            Color::Blue => 'B',
        }
    }

    /// Vibrant sRGB colors for crisp visibility on a dark UI theme.
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            Color::White => [244, 245, 247],
            Color::Red => [220, 48, 52],
            Color::Green => [24, 178, 86],
            Color::Yellow => [248, 212, 32],
            Color::Orange => [245, 126, 26],
            Color::Blue => [34, 108, 224],
        }
    }

    pub const fn text_on_rgb(self) -> [u8; 3] {
        match self {
            Color::White | Color::Yellow => [24, 26, 32],
            _ => [248, 250, 252],
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Facelet indices for each of the 8 corners: URF, UFL, ULB, UBR, DFR, DLF, DBL, DRB.
/// First entry is always the U/D sticker, followed clockwise around the corner from outside.
pub const CORNER_FACELETS: [[usize; 3]; 8] = [
    [8, 9, 20],   // URF: U8, R0, F2
    [6, 18, 38],  // UFL: U6, F0, L2
    [0, 36, 47],  // ULB: U0, L0, B2
    [2, 45, 11],  // UBR: U2, B0, R2
    [29, 26, 15], // DFR: D2, F8, R6
    [27, 44, 24], // DLF: D0, L8, F6
    [33, 53, 42], // DBL: D6, B8, L6
    [35, 17, 51], // DRB: D8, R8, B6
];

/// Home face colors (relative to solved cube) for each corner.
pub const CORNER_FACES: [[Face; 3]; 8] = [
    [Face::U, Face::R, Face::F],
    [Face::U, Face::F, Face::L],
    [Face::U, Face::L, Face::B],
    [Face::U, Face::B, Face::R],
    [Face::D, Face::F, Face::R],
    [Face::D, Face::L, Face::F],
    [Face::D, Face::B, Face::L],
    [Face::D, Face::R, Face::B],
];

/// Facelet indices for each of the 12 edges:
/// UR, UF, UL, UB, DR, DF, DL, DB, FR, FL, BL, BR.
pub const EDGE_FACELETS: [[usize; 2]; 12] = [
    [5, 10],  // UR: U5, R1
    [7, 19],  // UF: U7, F1
    [3, 37],  // UL: U3, L1
    [1, 46],  // UB: U1, B1
    [32, 16], // DR: D5, R7
    [28, 25], // DF: D1, F7
    [30, 43], // DL: D3, L7
    [34, 52], // DB: D7, B7
    [23, 12], // FR: F5, R3
    [21, 41], // FL: F3, L5
    [50, 39], // BL: B5, L3
    [48, 14], // BR: B3, R5
];

/// Home face colors (relative to solved cube) for each edge.
pub const EDGE_FACES: [[Face; 2]; 12] = [
    [Face::U, Face::R],
    [Face::U, Face::F],
    [Face::U, Face::L],
    [Face::U, Face::B],
    [Face::D, Face::R],
    [Face::D, Face::F],
    [Face::D, Face::L],
    [Face::D, Face::B],
    [Face::F, Face::R],
    [Face::F, Face::L],
    [Face::B, Face::L],
    [Face::B, Face::R],
];

/// 54-sticker facelet representation in `U, R, F, D, L, B` order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cube {
    pub stickers: [Color; 54],
}

impl Default for Cube {
    fn default() -> Self {
        Self::solved()
    }
}

impl Cube {
    /// Standard Western/WCA solved cube: U=White, R=Red, F=Green, D=Yellow, L=Orange, B=Blue.
    pub fn solved() -> Self {
        let mut stickers = [Color::White; 54];
        for face in Face::ALL {
            let color = face.default_color();
            let start = face.index() * 9;
            for i in 0..9 {
                stickers[start + i] = color;
            }
        }
        Self { stickers }
    }

    /// Construct a solved cube using the given center colors in `[U, R, F, D, L, B]` order.
    pub fn solved_with_centers(centers: [Color; 6]) -> Self {
        let mut stickers = [Color::White; 54];
        for f in 0..6 {
            for i in 0..9 {
                stickers[f * 9 + i] = centers[f];
            }
        }
        Self { stickers }
    }

    #[inline]
    pub fn center(&self, face: Face) -> Color {
        self.stickers[face.index() * 9 + 4]
    }

    pub fn centers(&self) -> [Color; 6] {
        [
            self.center(Face::U),
            self.center(Face::R),
            self.center(Face::F),
            self.center(Face::D),
            self.center(Face::L),
            self.center(Face::B),
        ]
    }

    #[inline]
    pub fn get(&self, face: Face, row: usize, col: usize) -> Color {
        self.stickers[face.index() * 9 + row * 3 + col]
    }

    #[inline]
    pub fn set(&mut self, face: Face, row: usize, col: usize, color: Color) {
        self.stickers[face.index() * 9 + row * 3 + col] = color;
    }

    /// True if every face's 9 stickers match its center sticker.
    pub fn is_solved(&self) -> bool {
        for face in Face::ALL {
            let base = face.index() * 9;
            let c = self.stickers[base + 4];
            for i in 0..9 {
                if self.stickers[base + i] != c {
                    return false;
                }
            }
        }
        true
    }

    /// Count how many stickers of each color exist (indexed by `Color::index()`).
    pub fn color_counts(&self) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for &c in &self.stickers {
            counts[c.index()] += 1;
        }
        counts
    }

    /// Convert sticker colors into face-relative labels using the 6 center stickers.
    pub fn to_face_relative(&self) -> Result<[Face; 54], ValidationError> {
        let mut color_to_face: [Option<Face>; 6] = [None; 6];
        for face in Face::ALL {
            let c = self.center(face);
            if color_to_face[c.index()].is_some() {
                return Err(ValidationError::DuplicateCenters(c));
            }
            color_to_face[c.index()] = Some(face);
        }

        let counts = self.color_counts();
        for color in Color::ALL {
            if counts[color.index()] != 9 {
                return Err(ValidationError::InvalidColorCount {
                    color,
                    found: counts[color.index()],
                });
            }
        }

        let mut rel = [Face::U; 54];
        for i in 0..54 {
            let c = self.stickers[i];
            rel[i] = color_to_face[c.index()].ok_or(ValidationError::InvalidColorCount {
                color: c,
                found: counts[c.index()],
            })?;
        }
        Ok(rel)
    }

    /// Apply a single face move in-place.
    pub fn apply_move(&mut self, mv: Move) {
        let times = match mv.turn {
            Turn::Cw => 1,
            Turn::Double => 2,
            Turn::Ccw => 3,
        };
        for _ in 0..times {
            self.apply_cw(mv.face);
        }
    }

    /// Return a new cube with `mv` applied.
    pub fn with_move(&self, mv: Move) -> Self {
        let mut next = *self;
        next.apply_move(mv);
        next
    }

    /// Apply a sequence of moves in-place.
    pub fn apply_moves(&mut self, moves: &[Move]) {
        for &mv in moves {
            self.apply_move(mv);
        }
    }

    fn rotate_face_cw(&mut self, face: Face) {
        let b = face.index() * 9;
        let old = [
            self.stickers[b],
            self.stickers[b + 1],
            self.stickers[b + 2],
            self.stickers[b + 3],
            self.stickers[b + 4],
            self.stickers[b + 5],
            self.stickers[b + 6],
            self.stickers[b + 7],
            self.stickers[b + 8],
        ];
        self.stickers[b] = old[6];
        self.stickers[b + 1] = old[3];
        self.stickers[b + 2] = old[0];
        self.stickers[b + 3] = old[7];
        self.stickers[b + 4] = old[4];
        self.stickers[b + 5] = old[1];
        self.stickers[b + 6] = old[8];
        self.stickers[b + 7] = old[5];
        self.stickers[b + 8] = old[2];
    }

    fn cycle4_triplets(&mut self, a: [usize; 3], b: [usize; 3], c: [usize; 3], d: [usize; 3]) {
        // Moves a -> b -> c -> d -> a
        let tmp = [self.stickers[d[0]], self.stickers[d[1]], self.stickers[d[2]]];
        for i in 0..3 {
            self.stickers[d[i]] = self.stickers[c[i]];
            self.stickers[c[i]] = self.stickers[b[i]];
            self.stickers[b[i]] = self.stickers[a[i]];
            self.stickers[a[i]] = tmp[i];
        }
    }

    fn apply_cw(&mut self, face: Face) {
        self.rotate_face_cw(face);
        match face {
            // F[0,1,2] -> L[0,1,2] -> B[0,1,2] -> R[0,1,2] -> F[0,1,2]
            Face::U => self.cycle4_triplets(
                [18, 19, 20],
                [36, 37, 38],
                [45, 46, 47],
                [9, 10, 11],
            ),
            // F[6,7,8] -> R[6,7,8] -> B[6,7,8] -> L[6,7,8] -> F[6,7,8]
            Face::D => self.cycle4_triplets(
                [24, 25, 26],
                [15, 16, 17],
                [51, 52, 53],
                [42, 43, 44],
            ),
            // F[2,5,8] -> U[2,5,8] -> B[6,3,0] -> D[2,5,8] -> F[2,5,8]
            Face::R => self.cycle4_triplets(
                [20, 23, 26],
                [2, 5, 8],
                [51, 48, 45],
                [29, 32, 35],
            ),
            // U[0,3,6] -> F[0,3,6] -> D[0,3,6] -> B[8,5,2] -> U[0,3,6]
            Face::L => self.cycle4_triplets(
                [0, 3, 6],
                [18, 21, 24],
                [27, 30, 33],
                [53, 50, 47],
            ),
            // U[6,7,8] -> R[0,3,6] -> D[2,1,0] -> L[8,5,2] -> U[6,7,8]
            Face::F => self.cycle4_triplets(
                [6, 7, 8],
                [9, 12, 15],
                [29, 28, 27],
                [44, 41, 38],
            ),
            // U[2,1,0] -> L[0,3,6] -> D[6,7,8] -> R[8,5,2] -> U[2,1,0]
            Face::B => self.cycle4_triplets(
                [2, 1, 0],
                [36, 39, 42],
                [33, 34, 35],
                [17, 14, 11],
            ),
        }
    }
}

/// Cubie-level representation matching Kociemba conventions.
/// Corners: URF=0, UFL=1, ULB=2, UBR=3, DFR=4, DLF=5, DBL=6, DRB=7
/// Edges:   UR=0, UF=1, UL=2, UB=3, DR=4, DF=5, DL=6, DB=7, FR=8, FL=9, BL=10, BR=11
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CubieCube {
    pub cp: [u8; 8],
    pub co: [u8; 8],
    pub ep: [u8; 12],
    pub eo: [u8; 12],
}

impl Default for CubieCube {
    fn default() -> Self {
        Self::solved()
    }
}

impl CubieCube {
    pub const fn solved() -> Self {
        Self {
            cp: [0, 1, 2, 3, 4, 5, 6, 7],
            co: [0; 8],
            ep: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            eo: [0; 12],
        }
    }

    pub fn is_solved(&self) -> bool {
        *self == Self::solved()
    }

    /// Basic CW generators for `[U, R, F, D, L, B]`.
    pub const BASIC_MOVES: [CubieCube; 6] = [
        // U (CW)
        CubieCube {
            cp: [3, 0, 1, 2, 4, 5, 6, 7],
            co: [0, 0, 0, 0, 0, 0, 0, 0],
            ep: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11],
            eo: [0; 12],
        },
        // R (CW)
        CubieCube {
            cp: [4, 1, 2, 0, 7, 5, 6, 3],
            co: [2, 0, 0, 1, 1, 0, 0, 2],
            ep: [8, 1, 2, 3, 11, 5, 6, 7, 4, 9, 10, 0],
            eo: [0; 12],
        },
        // F (CW)
        CubieCube {
            cp: [1, 5, 2, 3, 0, 4, 6, 7],
            co: [1, 2, 0, 0, 2, 1, 0, 0],
            ep: [0, 9, 2, 3, 4, 8, 6, 7, 1, 5, 10, 11],
            eo: [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0],
        },
        // D (CW)
        CubieCube {
            cp: [0, 1, 2, 3, 5, 6, 7, 4],
            co: [0; 8],
            ep: [0, 1, 2, 3, 5, 6, 7, 4, 8, 9, 10, 11],
            eo: [0; 12],
        },
        // L (CW)
        CubieCube {
            cp: [0, 2, 6, 3, 4, 1, 5, 7],
            co: [0, 1, 2, 0, 0, 2, 1, 0],
            ep: [0, 1, 10, 3, 4, 5, 9, 7, 8, 2, 6, 11],
            eo: [0; 12],
        },
        // B (CW)
        CubieCube {
            cp: [0, 1, 3, 7, 4, 5, 2, 6],
            co: [0, 0, 1, 2, 0, 0, 2, 1],
            ep: [0, 1, 2, 11, 4, 5, 6, 10, 8, 9, 3, 7],
            eo: [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1],
        },
    ];

    /// Multiply `self * other`: apply `self` first, then apply `other`.
    pub fn multiply(&self, other: &CubieCube) -> CubieCube {
        let mut cp = [0u8; 8];
        let mut co = [0u8; 8];
        for i in 0..8 {
            let src = other.cp[i] as usize;
            cp[i] = self.cp[src];
            co[i] = (self.co[src] + other.co[i]) % 3;
        }
        let mut ep = [0u8; 12];
        let mut eo = [0u8; 12];
        for i in 0..12 {
            let src = other.ep[i] as usize;
            ep[i] = self.ep[src];
            eo[i] = (self.eo[src] + other.eo[i]) & 1;
        }
        CubieCube { cp, co, ep, eo }
    }

    pub fn apply_move(&mut self, mv: Move) {
        let gen = &Self::BASIC_MOVES[mv.face.index()];
        let times = match mv.turn {
            Turn::Cw => 1,
            Turn::Double => 2,
            Turn::Ccw => 3,
        };
        for _ in 0..times {
            *self = self.multiply(gen);
        }
    }

    pub fn with_move(&self, mv: Move) -> Self {
        let mut c = *self;
        c.apply_move(mv);
        c
    }

    pub fn move_cubie(mv: Move) -> Self {
        Self::solved().with_move(mv)
    }

    /// Convert a 54-sticker `Cube` into a validated `CubieCube`.
    pub fn from_cube(cube: &Cube) -> Result<Self, ValidationError> {
        let rel = cube.to_face_relative()?;

        let mut cp = [0u8; 8];
        let mut co = [0u8; 8];
        let mut corner_seen = [false; 8];

        for i in 0..8 {
            let f = CORNER_FACELETS[i];
            let ori = (0..3)
                .find(|&o| matches!(rel[f[o]], Face::U | Face::D))
                .ok_or(ValidationError::InvalidCornerPiece(i))?;

            let col1 = rel[f[(ori + 1) % 3]];
            let col2 = rel[f[(ori + 2) % 3]];

            let mut matched = None;
            for j in 0..8 {
                if rel[f[ori]] == CORNER_FACES[j][0]
                    && col1 == CORNER_FACES[j][1]
                    && col2 == CORNER_FACES[j][2]
                {
                    matched = Some(j);
                    break;
                }
            }
            let piece = matched.ok_or(ValidationError::InvalidCornerPiece(i))?;
            if corner_seen[piece] {
                return Err(ValidationError::DuplicateCornerPiece);
            }
            corner_seen[piece] = true;
            cp[i] = piece as u8;
            co[i] = ori as u8;
        }

        let mut ep = [0u8; 12];
        let mut eo = [0u8; 12];
        let mut edge_seen = [false; 12];

        for i in 0..12 {
            let f = EDGE_FACELETS[i];
            let c0 = rel[f[0]];
            let c1 = rel[f[1]];
            let mut matched = None;
            for j in 0..12 {
                if c0 == EDGE_FACES[j][0] && c1 == EDGE_FACES[j][1] {
                    matched = Some((j, 0u8));
                    break;
                }
                if c0 == EDGE_FACES[j][1] && c1 == EDGE_FACES[j][0] {
                    matched = Some((j, 1u8));
                    break;
                }
            }
            let (piece, ori) = matched.ok_or(ValidationError::InvalidEdgePiece(i))?;
            if edge_seen[piece] {
                return Err(ValidationError::DuplicateEdgePiece);
            }
            edge_seen[piece] = true;
            ep[i] = piece as u8;
            eo[i] = ori;
        }

        let cc = CubieCube { cp, co, ep, eo };
        crate::cube::validate::validate_cubie_parity(&cc)?;
        Ok(cc)
    }

    /// Convert this `CubieCube` back to a 54-sticker `Cube` using the given center colors.
    pub fn to_cube_with_centers(&self, centers: [Color; 6]) -> Cube {
        let mut cube = Cube::solved_with_centers(centers);
        for i in 0..8 {
            let piece = self.cp[i] as usize;
            let ori = self.co[i] as usize;
            for j in 0..3 {
                let target_facelet = CORNER_FACELETS[i][j];
                let source_face = CORNER_FACES[piece][(j + 3 - ori) % 3];
                cube.stickers[target_facelet] = centers[source_face.index()];
            }
        }
        for i in 0..12 {
            let piece = self.ep[i] as usize;
            let ori = self.eo[i] as usize;
            for j in 0..2 {
                let target_facelet = EDGE_FACELETS[i][j];
                let source_face = EDGE_FACES[piece][(j + ori) % 2];
                cube.stickers[target_facelet] = centers[source_face.index()];
            }
        }
        cube
    }

    pub fn corner_parity(&self) -> u8 {
        let mut s = 0usize;
        for i in (1..8).rev() {
            for j in 0..i {
                if self.cp[j] > self.cp[i] {
                    s += 1;
                }
            }
        }
        (s & 1) as u8
    }

    pub fn edge_parity(&self) -> u8 {
        let mut s = 0usize;
        for i in (1..12).rev() {
            for j in 0..i {
                if self.ep[j] > self.ep[i] {
                    s += 1;
                }
            }
        }
        (s & 1) as u8
    }
}
