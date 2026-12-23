use crate::cube::{Color, Face, Move, Turn, ValidationError};
use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    En,
    Vi,
}

impl Language {
    pub const fn label(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::Vi => "VI",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Vi => "Tiếng Việt",
        }
    }
}

/// Semantic identifier for each solver stage so names/goals/tips localize dynamically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StageKind {
    WhiteCross { base: Color },
    WhiteCorners { base: Color },
    MiddleEdges,
    TopCross { top: Color },
    AlignTopCross { top: Color },
    PositionTopCorners { top: Color },
    OrientTopCorners { top: Color },
    KociembaPhase1,
    KociembaPhase2,
}

/// Semantic explanation for *why* a move is performed during solving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepReason {
    LiftBottomEdge,
    LiftMiddleEdge,
    AlignTopEdge,
    InsertCrossDirect,
    InsertCrossFlipped,
    PopCornerToTop,
    AlignCornerAboveSlot,
    RightTrigger,
    EjectMiddleEdge,
    AlignMiddleEdge,
    InsertMiddleRight,
    InsertMiddleLeft,
    TopCrossAlign,
    TopCrossAlg,
    AlignCrossTurn,
    SuneAlg,
    NiklasAlg,
    TwistCornerCycle,
    AdvanceTopCorner,
    FinalTopAlign,
    KociembaOrientSlice,
    KociembaPermute,
}

/// Load a native Windows font that supports full Vietnamese diacritics into `egui`.
/// Falls back silently to default fonts if none of the candidates are present.
pub fn install_vietnamese_fonts(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("vn_sans".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
                list.insert(0, "vn_sans".to_owned());
            }
            if let Some(list) = fonts.families.get_mut(&FontFamily::Monospace) {
                list.push("vn_sans".to_owned());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

pub fn face_name(face: Face, lang: Language) -> &'static str {
    match lang {
        Language::En => match face {
            Face::U => "Up",
            Face::R => "Right",
            Face::F => "Front",
            Face::D => "Down",
            Face::L => "Left",
            Face::B => "Back",
        },
        Language::Vi => match face {
            Face::U => "Mặt Trên",
            Face::R => "Mặt Phải",
            Face::F => "Mặt Trước",
            Face::D => "Mặt Dưới",
            Face::L => "Mặt Trái",
            Face::B => "Mặt Sau",
        },
    }
}

pub fn face_short_name(face: Face, lang: Language) -> &'static str {
    match lang {
        Language::En => face.name(),
        Language::Vi => match face {
            Face::U => "Trên",
            Face::R => "Phải",
            Face::F => "Trước",
            Face::D => "Dưới",
            Face::L => "Trái",
            Face::B => "Sau",
        },
    }
}

pub fn color_name(color: Color, lang: Language) -> &'static str {
    match lang {
        Language::En => color.name(),
        Language::Vi => match color {
            Color::White => "Trắng",
            Color::Red => "Đỏ",
            Color::Green => "Xanh lá",
            Color::Yellow => "Vàng",
            Color::Orange => "Cam",
            Color::Blue => "Xanh dương",
        },
    }
}

pub fn color_short(color: Color, lang: Language) -> &'static str {
    match lang {
        Language::En => match color {
            Color::White => "W",
            Color::Red => "R",
            Color::Green => "G",
            Color::Yellow => "Y",
            Color::Orange => "O",
            Color::Blue => "B",
        },
        Language::Vi => match color {
            Color::White => "Tr",
            Color::Red => "Đ",
            Color::Green => "Xl",
            Color::Yellow => "V",
            Color::Orange => "C",
            Color::Blue => "Xd",
        },
    }
}

pub fn move_action(mv: Move, lang: Language) -> String {
    match lang {
        Language::En => {
            let dir = match mv.turn {
                Turn::Cw => "clockwise 90°",
                Turn::Double => "180° (half turn)",
                Turn::Ccw => "counter-clockwise 90°",
            };
            format!("Turn {} face {}", mv.face.name(), dir)
        }
        Language::Vi => {
            let dir = match mv.turn {
                Turn::Cw => "theo chiều kim đồng hồ 90°",
                Turn::Double => "180° (nửa vòng)",
                Turn::Ccw => "ngược chiều kim đồng hồ 90°",
            };
            format!("Xoay {} {}", face_name(mv.face, lang), dir)
        }
    }
}

/// Intuitive physical finger/hand guide for all 18 face turns.
pub fn move_hand_guide(mv: Move, lang: Language) -> &'static str {
    match lang {
        Language::En => match (mv.face, mv.turn) {
            (Face::U, Turn::Cw) => "Push the top layer from right to left (looking at the front).",
            (Face::U, Turn::Ccw) => "Push the top layer from left to right (looking at the front).",
            (Face::U, Turn::Double) => "Spin the top layer 180° (half turn, either direction).",
            (Face::D, Turn::Cw) => "Push the bottom layer from left to right (looking at the front).",
            (Face::D, Turn::Ccw) => "Push the bottom layer from right to left (looking at the front).",
            (Face::D, Turn::Double) => "Spin the bottom layer 180° (half turn, either direction).",
            (Face::R, Turn::Cw) => "Push the front-right column upward.",
            (Face::R, Turn::Ccw) => "Pull the front-right column downward.",
            (Face::R, Turn::Double) => "Flip the right side 180° (half turn, either direction).",
            (Face::L, Turn::Cw) => "Pull the front-left column downward.",
            (Face::L, Turn::Ccw) => "Push the front-left column upward.",
            (Face::L, Turn::Double) => "Flip the left side 180° (half turn, either direction).",
            (Face::F, Turn::Cw) => "Turn the front face clockwise (top moves to the right).",
            (Face::F, Turn::Ccw) => "Turn the front face counter-clockwise (top moves to the left).",
            (Face::F, Turn::Double) => "Spin the front face 180° (half turn, either direction).",
            (Face::B, Turn::Cw) => "Turn the back face clockwise when looking from behind (top moves left from front).",
            (Face::B, Turn::Ccw) => "Turn the back face counter-clockwise from behind (top moves right from front).",
            (Face::B, Turn::Double) => "Spin the back face 180° (half turn, either direction).",
        },
        Language::Vi => match (mv.face, mv.turn) {
            (Face::U, Turn::Cw) => "Gạt tầng trên từ phải sang trái (khi nhìn thẳng mặt trước).",
            (Face::U, Turn::Ccw) => "Gạt tầng trên từ trái sang phải (khi nhìn thẳng mặt trước).",
            (Face::U, Turn::Double) => "Xoay tầng trên 180° (nửa vòng, chiều nào cũng được).",
            (Face::D, Turn::Cw) => "Gạt tầng dưới từ trái sang phải (khi nhìn thẳng mặt trước).",
            (Face::D, Turn::Ccw) => "Gạt tầng dưới từ phải sang trái (khi nhìn thẳng mặt trước).",
            (Face::D, Turn::Double) => "Xoay tầng dưới 180° (nửa vòng, chiều nào cũng được).",
            (Face::R, Turn::Cw) => "Đẩy cột bên phải ở mặt trước đi lên.",
            (Face::R, Turn::Ccw) => "Kéo cột bên phải ở mặt trước đi xuống.",
            (Face::R, Turn::Double) => "Xoay mặt phải 180° (nửa vòng, chiều nào cũng được).",
            (Face::L, Turn::Cw) => "Kéo cột bên trái ở mặt trước đi xuống.",
            (Face::L, Turn::Ccw) => "Đẩy cột bên trái ở mặt trước đi lên.",
            (Face::L, Turn::Double) => "Xoay mặt trái 180° (nửa vòng, chiều nào cũng được).",
            (Face::F, Turn::Cw) => "Xoay mặt trước theo chiều kim đồng hồ (cạnh trên nghiêng sang phải).",
            (Face::F, Turn::Ccw) => "Xoay mặt trước ngược chiều kim đồng hồ (cạnh trên nghiêng sang trái).",
            (Face::F, Turn::Double) => "Xoay mặt trước 180° (nửa vòng, chiều nào cũng được).",
            (Face::B, Turn::Cw) => "Xoay mặt sau theo chiều kim đồng hồ khi nhìn từ sau (từ trước thấy cạnh trên sang trái).",
            (Face::B, Turn::Ccw) => "Xoay mặt sau ngược kim đồng hồ khi nhìn từ sau (từ trước thấy cạnh trên sang phải).",
            (Face::B, Turn::Double) => "Xoay mặt sau 180° (nửa vòng, chiều nào cũng được).",
        },
    }
}

pub fn validation_error_text(err: &ValidationError, lang: Language) -> String {
    match lang {
        Language::En => err.to_string(),
        Language::Vi => match err {
            ValidationError::DuplicateCenters(c) => format!(
                "Trùng màu tâm ({}) — cả 6 tâm phải có 6 màu khác nhau.",
                color_name(*c, lang)
            ),
            ValidationError::InvalidColorCount { color, found } => format!(
                "Cần đúng 9 ô màu {} (hiện có {}).",
                color_name(*color, lang),
                found
            ),
            ValidationError::InvalidCornerPiece(slot) => {
                let names = ["URF", "UFL", "ULB", "UBR", "DFR", "DLF", "DBL", "DRB"];
                format!(
                    "Viên góc tại {} có tổ hợp màu không thể tồn tại.",
                    names.get(*slot).copied().unwrap_or("?")
                )
            }
            ValidationError::DuplicateCornerPiece => {
                "Có hai vị trí góc chứa cùng một viên góc giống hệt nhau.".to_string()
            }
            ValidationError::InvalidEdgePiece(slot) => {
                let names = [
                    "UR", "UF", "UL", "UB", "DR", "DF", "DL", "DB", "FR", "FL", "BL", "BR",
                ];
                format!(
                    "Viên cạnh tại {} có tổ hợp màu không thể tồn tại.",
                    names.get(*slot).copied().unwrap_or("?")
                )
            }
            ValidationError::DuplicateEdgePiece => {
                "Có hai vị trí cạnh chứa cùng một viên cạnh giống hệt nhau.".to_string()
            }
            ValidationError::CornerTwistParity => {
                "Lỗi xoắn góc — có một viên góc bị xoắn tại chỗ.".to_string()
            }
            ValidationError::EdgeFlipParity => {
                "Lỗi lật cạnh — có một viên cạnh bị lật ngược tại chỗ.".to_string()
            }
            ValidationError::PermutationParity => {
                "Lỗi hoán vị — có đúng hai viên bị đổi chỗ cho nhau (không thể giải được).".to_string()
            }
        },
    }
}

pub fn stage_name(kind: StageKind, lang: Language) -> String {
    match (kind, lang) {
        (StageKind::WhiteCross { base }, Language::En) => {
            format!("Stage 1 — {} Cross", color_name(base, lang))
        }
        (StageKind::WhiteCross { base }, Language::Vi) => {
            format!("Bước 1 — Chữ thập {}", color_name(base, lang))
        }
        (StageKind::WhiteCorners { base }, Language::En) => {
            format!("Stage 2 — {} Corners (First Layer)", color_name(base, lang))
        }
        (StageKind::WhiteCorners { base }, Language::Vi) => {
            format!("Bước 2 — Góc {} (Tầng 1)", color_name(base, lang))
        }
        (StageKind::MiddleEdges, Language::En) => "Stage 3 — Middle Layer Edges".to_string(),
        (StageKind::MiddleEdges, Language::Vi) => "Bước 3 — Cạnh tầng giữa (Tầng 2)".to_string(),
        (StageKind::TopCross { top }, Language::En) => {
            format!("Stage 4 — {} Cross", color_name(top, lang))
        }
        (StageKind::TopCross { top }, Language::Vi) => {
            format!("Bước 4 — Chữ thập {} (Tầng cuối)", color_name(top, lang))
        }
        (StageKind::AlignTopCross { top }, Language::En) => {
            format!("Stage 5 — Align {} Cross", color_name(top, lang))
        }
        (StageKind::AlignTopCross { top }, Language::Vi) => {
            format!("Bước 5 — Căn chỉnh cạnh chữ thập {}", color_name(top, lang))
        }
        (StageKind::PositionTopCorners { top }, Language::En) => {
            format!("Stage 6 — Position {} Corners", color_name(top, lang))
        }
        (StageKind::PositionTopCorners { top }, Language::Vi) => {
            format!("Bước 6 — Đưa góc {} về đúng vị trí", color_name(top, lang))
        }
        (StageKind::OrientTopCorners { top }, Language::En) => {
            format!("Stage 7 — Orient {} Corners", color_name(top, lang))
        }
        (StageKind::OrientTopCorners { top }, Language::Vi) => {
            format!("Bước 7 — Xoay lật góc {} hoàn tất", color_name(top, lang))
        }
        (StageKind::KociembaPhase1, Language::En) => {
            "Phase 1 — Orient & Slice Alignment".to_string()
        }
        (StageKind::KociembaPhase1, Language::Vi) => {
            "Pha 1 — Định hướng & Đưa cạnh tầng giữa".to_string()
        }
        (StageKind::KociembaPhase2, Language::En) => {
            "Phase 2 — Final Half-Turn Solve".to_string()
        }
        (StageKind::KociembaPhase2, Language::Vi) => {
            "Pha 2 — Hoàn tất bằng các bước xoay nửa vòng".to_string()
        }
    }
}

pub fn stage_goal(kind: StageKind, lang: Language) -> String {
    match (kind, lang) {
        (StageKind::WhiteCross { base }, Language::En) => format!(
            "Form a plus (+) on the {} face with side stickers matching each adjacent center.",
            color_name(base, lang)
        ),
        (StageKind::WhiteCross { base }, Language::Vi) => format!(
            "Tạo dấu cộng (+) màu {} sao cho màu cạnh bên khớp với tâm từng mặt kề bên.",
            color_name(base, lang)
        ),
        (StageKind::WhiteCorners { base }, Language::En) => format!(
            "Complete the entire {} face and match the bottom row of all 4 side faces.",
            color_name(base, lang)
        ),
        (StageKind::WhiteCorners { base }, Language::Vi) => format!(
            "Hoàn thành toàn bộ mặt {} và hàng dưới cùng của cả 4 mặt xung quanh.",
            color_name(base, lang)
        ),
        (StageKind::MiddleEdges, Language::En) => {
            "Fill the 4 middle-layer edges between the side centers without disturbing Layer 1.".to_string()
        }
        (StageKind::MiddleEdges, Language::Vi) => {
            "Lắp đúng 4 viên cạnh ở tầng giữa sao cho khớp tâm hai bên mà không phá tầng 1.".to_string()
        }
        (StageKind::TopCross { top }, Language::En) => format!(
            "Orient all 4 top edges so a {} cross appears on the last layer.",
            color_name(top, lang)
        ),
        (StageKind::TopCross { top }, Language::Vi) => format!(
            "Lật cả 4 cạnh tầng cuối để tạo thành hình chữ thập màu {}.",
            color_name(top, lang)
        ),
        (StageKind::AlignTopCross { .. }, Language::En) => {
            "Match all 4 top edge colors with their side centers.".to_string()
        }
        (StageKind::AlignTopCross { .. }, Language::Vi) => {
            "Xoay hoán vị 4 cạnh chữ thập tầng cuối để khớp đúng màu tâm 4 mặt bên.".to_string()
        }
        (StageKind::PositionTopCorners { .. }, Language::En) => {
            "Move each top corner into its correct home slot (orientation doesn't matter yet).".to_string()
        }
        (StageKind::PositionTopCorners { .. }, Language::Vi) => {
            "Đưa từng viên góc tầng cuối về đúng ô của nó (chưa cần mặt màu hướng đúng).".to_string()
        }
        (StageKind::OrientTopCorners { top }, Language::En) => format!(
            "Twist every top corner so {} faces up, then align the top layer to solve!",
            color_name(top, lang)
        ),
        (StageKind::OrientTopCorners { top }, Language::Vi) => format!(
            "Xoay lật từng góc để màu {} hướng lên mặt trên, sau đó căn chỉnh tầng cuối để giải xong!",
            color_name(top, lang)
        ),
        (StageKind::KociembaPhase1, Language::En) => {
            "Orient all corners & edges and move the 4 middle-layer edges into the E-slice (entering the G1 subgroup).".to_string()
        }
        (StageKind::KociembaPhase1, Language::Vi) => {
            "Định hướng mọi góc & cạnh đồng thời đưa 4 cạnh tầng giữa về đúng tầng E (nhóm con G1).".to_string()
        }
        (StageKind::KociembaPhase2, Language::En) => {
            "Permute all corners and edges into their home slots using only G1 moves.".to_string()
        }
        (StageKind::KociembaPhase2, Language::Vi) => {
            "Hoán vị mọi góc và cạnh về vị trí giải xong chỉ bằng các bước thuộc nhóm G1.".to_string()
        }
    }
}

pub fn stage_tip(kind: StageKind, lang: Language) -> String {
    match (kind, lang) {
        (StageKind::WhiteCross { .. }, Language::En) => {
            "Insert each bottom edge with a half turn (F2) once aligned, or U' R' F R when flipped.".to_string()
        }
        (StageKind::WhiteCross { .. }, Language::Vi) => {
            "Căn thẳng cạnh rồi xoay 180° (F2) để thả xuống, hoặc dùng U' R' F R nếu cạnh bị lật.".to_string()
        }
        (StageKind::WhiteCorners { .. }, Language::En) => {
            "Position each corner above its home slot and repeat the Right Trigger (R U R' U').".to_string()
        }
        (StageKind::WhiteCorners { .. }, Language::Vi) => {
            "Đưa góc lên ngay phía trên ô đích rồi lặp công thức tay phải (R U R' U') đến khi vào khớp.".to_string()
        }
        (StageKind::MiddleEdges, Language::En) => {
            "Match the top edge's side color with its center, then insert Right (U R U' R' U' F' U F) or Left.".to_string()
        }
        (StageKind::MiddleEdges, Language::Vi) => {
            "Ghép màu cạnh với tâm bên rồi dùng công thức lắp Phải (U R U' R' U' F' U F) hoặc lắp Trái.".to_string()
        }
        (StageKind::TopCross { .. }, Language::En) => {
            "Repeat F R U R' U' F' through the Dot → L-shape → Line → Cross progression.".to_string()
        }
        (StageKind::TopCross { .. }, Language::Vi) => {
            "Lặp công thức F R U R' U' F' qua chuỗi: Chấm đơn → Chữ L → Thanh ngang → Chữ thập.".to_string()
        }
        (StageKind::AlignTopCross { .. }, Language::En) => {
            "Use the Sune algorithm (R U R' U R U2 R') to cycle edges until all 4 align.".to_string()
        }
        (StageKind::AlignTopCross { .. }, Language::Vi) => {
            "Dùng công thức Sune (R U R' U R U2 R') để hoán đổi cạnh cho đến khi cả 4 mặt đều khớp.".to_string()
        }
        (StageKind::PositionTopCorners { .. }, Language::En) => {
            "Keep a correctly placed corner in front-right and run Niklas (U R U' L' U R' U' L).".to_string()
        }
        (StageKind::PositionTopCorners { .. }, Language::Vi) => {
            "Giữ 1 góc đã đúng ở vị trí trước-phải rồi chạy công thức Niklas (U R U' L' U R' U' L).".to_string()
        }
        (StageKind::OrientTopCorners { .. }, Language::En) => {
            "Repeat R' D' R D on each twisted corner in place — the bottom layer repairs itself automatically.".to_string()
        }
        (StageKind::OrientTopCorners { .. }, Language::Vi) => {
            "Lặp cặp R' D' R D tại góc cần lật — đừng lo nếu tầng dưới rối, xong góc cuối nó sẽ tự khớp lại!".to_string()
        }
        (StageKind::KociembaPhase1, Language::En) => {
            "Once Phase 1 ends, the cube can be solved using only U, D turns and 180° R2, L2, F2, B2 turns.".to_string()
        }
        (StageKind::KociembaPhase1, Language::Vi) => {
            "Sau khi kết thúc Pha 1, khối Rubik chỉ cần xoay U, D và các bước nửa vòng R2, L2, F2, B2 là giải xong.".to_string()
        }
        (StageKind::KociembaPhase2, Language::En) => {
            "Notice how R, L, F, and B only ever appear as 180° half turns (R2, L2, F2, B2).".to_string()
        }
        (StageKind::KociembaPhase2, Language::Vi) => {
            "Lưu ý rằng ở Pha 2, các mặt R, L, F, B chỉ bao giờ xoay 180° (R2, L2, F2, B2).".to_string()
        }
    }
}

pub fn step_reason_text(reason: StepReason, lang: Language) -> &'static str {
    match lang {
        Language::En => match reason {
            StepReason::LiftBottomEdge => "Bring this cross edge up to the top layer so we can align and re-insert it cleanly.",
            StepReason::LiftMiddleEdge => "Lift this cross edge out of the middle layer without disturbing solved bottom edges.",
            StepReason::AlignTopEdge => "Rotate the top layer to line up this cross edge above its matching side center.",
            StepReason::InsertCrossDirect => "Drop the aligned cross edge straight into its bottom slot.",
            StepReason::InsertCrossFlipped => "Insert this flipped cross edge with U' R' F R so it lands color-side down.",
            StepReason::PopCornerToTop => "Pop this corner out of the bottom layer up to the top layer.",
            StepReason::AlignCornerAboveSlot => "Move this corner directly above its target home slot on the first layer.",
            StepReason::RightTrigger => "Right Trigger (R U R' U') — repeats until this corner seats with the right color facing down.",
            StepReason::EjectMiddleEdge => "Eject this trapped or flipped edge from the middle layer up to the top layer.",
            StepReason::AlignMiddleEdge => "Line up the top edge's side color with its matching center to form a solid bar.",
            StepReason::InsertMiddleRight => "Right edge-insert (U R U' R' U' F' U F) places this edge into the slot to its right.",
            StepReason::InsertMiddleLeft => "Left edge-insert (U' L' U L U F U' F') places this edge into the slot to its left.",
            StepReason::TopCrossAlign => "Position the existing top-layer shape (horizontal Line or back-left L) before running the cross formula.",
            StepReason::TopCrossAlg => "Top-cross formula (F R U R' U' F') flips two top edges toward the cross.",
            StepReason::AlignCrossTurn => "Turn the top layer to maximize edges already matching their side centers.",
            StepReason::SuneAlg => "Sune formula (R U R' U R U2 R') cycles 3 top edges while keeping one fixed.",
            StepReason::NiklasAlg => "Niklas formula (U R U' L' U R' U' L) cycles 3 top corners without disturbing the cross.",
            StepReason::TwistCornerCycle => "Double (R' D' R D) twists the front-right top corner in place; bottom layer restores automatically at the end.",
            StepReason::AdvanceTopCorner => "Bring the next top corner into the front-right slot (keep holding the cube steady!).",
            StepReason::FinalTopAlign => "Final top-layer turn to line up every face and finish the solve!",
            StepReason::KociembaOrientSlice => "Phase 1 search move: fixes piece orientations and groups the 4 middle-layer edges into the E-slice.",
            StepReason::KociembaPermute => "Phase 2 search move: permutes corners and edges straight into their solved slots.",
        },
        Language::Vi => match reason {
            StepReason::LiftBottomEdge => "Đưa viên cạnh chữ thập này lên tầng trên để dễ căn màu và lắp lại cho đúng.",
            StepReason::LiftMiddleEdge => "Đưa viên cạnh chữ thập từ tầng giữa lên tầng trên mà không làm xáo trộn các cạnh đã xong ở đáy.",
            StepReason::AlignTopEdge => "Xoay tầng trên để đưa viên cạnh này nằm thẳng phía trên tâm mặt bên cùng màu.",
            StepReason::InsertCrossDirect => "Thả thẳng viên cạnh đã căn đúng màu xuống vị trí chữ thập ở tầng đáy.",
            StepReason::InsertCrossFlipped => "Chèn viên cạnh đang bị lật bằng chuỗi U' R' F R để nó nằm đúng chiều ở tầng đáy.",
            StepReason::PopCornerToTop => "Đẩy viên góc này từ tầng đáy lên tầng trên để lắp lại đúng vị trí.",
            StepReason::AlignCornerAboveSlot => "Xoay tầng trên để đặt viên góc ngay phía trên ô đích ở tầng 1.",
            StepReason::RightTrigger => "Công thức tay phải (R U R' U') — lặp lại cho đến khi viên góc ngồi gọn đúng màu ở tầng 1.",
            StepReason::EjectMiddleEdge => "Đẩy viên cạnh đang kẹt hoặc bị lật ở tầng giữa lên lại tầng trên.",
            StepReason::AlignMiddleEdge => "Ghép màu mặt bên của viên cạnh với tâm cùng màu tạo thành thanh dọc thẳng hàng.",
            StepReason::InsertMiddleRight => "Công thức lắp Phải (U R U' R' U' F' U F) đưa viên cạnh xuống khe bên phải.",
            StepReason::InsertMiddleLeft => "Công thức lắp Trái (U' L' U L U F U' F') đưa viên cạnh xuống khe bên trái.",
            StepReason::TopCrossAlign => "Xoay đặt đúng thế hiện có (Thanh ngang hoặc chữ L ở góc trên-trái) trước khi chạy công thức chữ thập.",
            StepReason::TopCrossAlg => "Công thức tạo chữ thập (F R U R' U' F') giúp lật các cạnh tầng cuối lên trên.",
            StepReason::AlignCrossTurn => "Xoay tầng trên để tối đa hóa số cạnh khớp màu với tâm các mặt bên.",
            StepReason::SuneAlg => "Công thức Sune (R U R' U R U2 R') hoán vòng 3 cạnh tầng trên để căn đều chữ thập.",
            StepReason::NiklasAlg => "Công thức Niklas (U R U' L' U R' U' L) hoán vòng 3 góc tầng cuối mà không phá chữ thập.",
            StepReason::TwistCornerCycle => "Cặp bước R' D' R D xoay lật viên góc trước-phải tại chỗ; tầng dưới sẽ tự khớp lại khi xoay xong góc cuối.",
            StepReason::AdvanceTopCorner => "Đưa viên góc tiếp theo vào vị trí trước-phải (giữ nguyên hướng cầm khối Rubik!).",
            StepReason::FinalTopAlign => "Bước xoay căn chỉnh cuối cùng để hoàn tất toàn bộ 6 mặt Rubik!",
            StepReason::KociembaOrientSlice => "Bước tối ưu Pha 1: chỉnh hướng góc/cạnh và gom 4 cạnh tầng giữa về đúng tầng E.",
            StepReason::KociembaPermute => "Bước tối ưu Pha 2: hoán vị các góc và cạnh thẳng về vị trí giải xong.",
        },
    }
}

pub fn solver_method_name(method: crate::solver::SolverMethod, lang: Language) -> &'static str {
    match (method, lang) {
        (crate::solver::SolverMethod::Beginner, Language::En) => "Beginner (7 Stages)",
        (crate::solver::SolverMethod::Beginner, Language::Vi) => "Cơ bản (7 bước dễ học)",
        (crate::solver::SolverMethod::Kociemba, Language::En) => "Optimal (Kociemba)",
        (crate::solver::SolverMethod::Kociemba, Language::Vi) => "Tối ưu (Kociemba)",
    }
}

pub fn solver_method_subtitle(method: crate::solver::SolverMethod, lang: Language) -> &'static str {
    match (method, lang) {
        (crate::solver::SolverMethod::Beginner, Language::En) => {
            "Layer-by-layer (~60–110 moves, easy to learn)"
        }
        (crate::solver::SolverMethod::Beginner, Language::Vi) => {
            "Giải từng tầng (~60–110 bước, có giải thích chi tiết)"
        }
        (crate::solver::SolverMethod::Kociemba, Language::En) => {
            "Two-phase search (≤ 22 moves, super fast)"
        }
        (crate::solver::SolverMethod::Kociemba, Language::Vi) => {
            "Tìm kiếm 2 pha (≤ 22 bước, cực nhanh)"
        }
    }
}

pub fn capture_instruction(face: Face, lang: Language) -> &'static str {
    match (face, lang) {
        (Face::F, Language::En) => "Hold Green center facing the camera, White on top.",
        (Face::R, Language::En) => "Rotate cube left: Red center facing the camera, White on top.",
        (Face::B, Language::En) => "Rotate cube left: Blue center facing the camera, White on top.",
        (Face::L, Language::En) => "Rotate cube left: Orange center facing the camera, White on top.",
        (Face::U, Language::En) => "Tilt cube down: White center facing the camera, Green on bottom.",
        (Face::D, Language::En) => "Tilt cube up twice: Yellow center facing the camera, Green on top.",
        (Face::F, Language::Vi) => "Hướng tâm Xanh lá về phía camera, giữ mặt Trắng ở trên.",
        (Face::R, Language::Vi) => "Xoay khối sang trái: tâm Đỏ hướng về camera, giữ mặt Trắng ở trên.",
        (Face::B, Language::Vi) => "Xoay khối sang trái: tâm Xanh dương hướng về camera, giữ mặt Trắng ở trên.",
        (Face::L, Language::Vi) => "Xoay khối sang trái: tâm Cam hướng về camera, giữ mặt Trắng ở trên.",
        (Face::U, Language::Vi) => "Nghiêng mặt trên về phía camera: tâm Trắng đối diện camera, Xanh lá ở dưới.",
        (Face::D, Language::Vi) => "Lật mặt dưới lên phía camera: tâm Vàng đối diện camera, Xanh lá ở trên.",
    }
}

/// Canonical solving formula specification with bilingual explanations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormulaSpec {
    pub id: &'static str,
    pub stage_label_en: &'static str,
    pub stage_label_vi: &'static str,
    pub name_en: &'static str,
    pub name_vi: &'static str,
    pub notation: &'static str,
    pub tokens: &'static [&'static str],
    pub when_en: &'static str,
    pub when_vi: &'static str,
    pub effect_en: &'static str,
    pub effect_vi: &'static str,
    pub memory_en: &'static str,
    pub memory_vi: &'static str,
}

impl FormulaSpec {
    pub const fn stage_label(&self, lang: Language) -> &'static str {
        match lang {
            Language::En => self.stage_label_en,
            Language::Vi => self.stage_label_vi,
        }
    }

    pub const fn name(&self, lang: Language) -> &'static str {
        match lang {
            Language::En => self.name_en,
            Language::Vi => self.name_vi,
        }
    }

    pub const fn when(&self, lang: Language) -> &'static str {
        match lang {
            Language::En => self.when_en,
            Language::Vi => self.when_vi,
        }
    }

    pub const fn effect(&self, lang: Language) -> &'static str {
        match lang {
            Language::En => self.effect_en,
            Language::Vi => self.effect_vi,
        }
    }

    pub const fn memory(&self, lang: Language) -> &'static str {
        match lang {
            Language::En => self.memory_en,
            Language::Vi => self.memory_vi,
        }
    }
}

pub const FORMULAS: &[FormulaSpec] = &[
    FormulaSpec {
        id: "cross_flip",
        stage_label_en: "Stage 1",
        stage_label_vi: "Bước 1",
        name_en: "Flipped Cross Edge",
        name_vi: "Lật cạnh chữ thập",
        notation: "U' R' F R",
        tokens: &["U'", "R'", "F", "R"],
        when_en: "A bottom-cross edge sits directly above its target slot, but its white sticker faces sideways instead of up.",
        when_vi: "Viên cạnh chữ thập đã nằm ngay trên khe đích nhưng màu Trắng quay ra mặt bên thay vì hướng lên trên.",
        effect_en: "Flips the edge as it inserts into the bottom cross without breaking already-solved cross edges.",
        effect_vi: "Lật đúng chiều viên cạnh và thả vào chữ thập ở đáy mà không phá các cạnh chữ thập đã giải xong.",
        memory_en: "Top back, right down, front clockwise, right back up.",
        memory_vi: "Trên về phải, phải kéo xuống, trước xoay thuận, phải đẩy lên.",
    },
    FormulaSpec {
        id: "right_trigger",
        stage_label_en: "Stage 2",
        stage_label_vi: "Bước 2",
        name_en: "Right Trigger (Sexy Move)",
        name_vi: "Công thức Tay Phải (Sexy Move)",
        notation: "R U R' U'",
        tokens: &["R", "U", "R'", "U'"],
        when_en: "A first-layer corner sits above its home slot (or needs to be popped up out of the bottom layer).",
        when_vi: "Viên góc tầng 1 đang nằm ngay trên ô đích (hoặc cần đẩy góc sai từ tầng dưới lên trên).",
        effect_en: "Cycles the front-right corner between top and bottom while twisting it — repeats 1, 3, or 5 times to seat it cleanly.",
        effect_vi: "Đưa góc trước-phải luân chuyển lên xuống và xoay mặt màu — lặp 1, 3 hoặc 5 lần để lắp khít tầng 1.",
        memory_en: "Up, left, down, right (R up, U push, R down, U back).",
        memory_vi: "Lên, qua trái, xuống, qua phải (nhịp 4 bước nền tảng nhất của Rubik).",
    },
    FormulaSpec {
        id: "middle_right",
        stage_label_en: "Stage 3",
        stage_label_vi: "Bước 3",
        name_en: "Middle Edge — Right Insert",
        name_vi: "Lắp cạnh tầng giữa (Sang Phải)",
        notation: "U R U' R' U' F' U F",
        tokens: &["U", "R", "U'", "R'", "U'", "F'", "U", "F"],
        when_en: "The top edge matches the front center color and belongs in the middle-layer slot to the right.",
        when_vi: "Cạnh tầng trên đã khớp màu tâm mặt trước và cần lắp xuống khe tầng giữa bên phải.",
        effect_en: "Moves the top-front edge into the front-right middle slot while keeping the entire first layer intact.",
        effect_vi: "Chèn viên cạnh vào khe giữa bên phải mà vẫn giữ nguyên toàn bộ tầng 1 đã giải.",
        memory_en: "Away (U), right trigger feel (R U' R'), swing back (U'), fix front corner (F' U F).",
        memory_vi: "Đẩy ra xa (U), mở góc phải (R U' R'), xoay mặt trước để ghép cặp (U' F' U F).",
    },
    FormulaSpec {
        id: "middle_left",
        stage_label_en: "Stage 3",
        stage_label_vi: "Bước 3",
        name_en: "Middle Edge — Left Insert",
        name_vi: "Lắp cạnh tầng giữa (Sang Trái)",
        notation: "U' L' U L U F U' F'",
        tokens: &["U'", "L'", "U", "L", "U", "F", "U'", "F'"],
        when_en: "The top edge matches the front center color and belongs in the middle-layer slot to the left.",
        when_vi: "Cạnh tầng trên đã khớp màu tâm mặt trước và cần lắp xuống khe tầng giữa bên trái.",
        effect_en: "Mirror of Right Insert: moves the top-front edge into the front-left middle slot cleanly.",
        effect_vi: "Phiên bản đối xứng của lắp Phải: đưa viên cạnh xuống khe giữa bên trái an toàn.",
        memory_en: "Away (U'), left side up/back (L' U L), swing (U), fix front corner (F U' F').",
        memory_vi: "Đẩy ra xa (U'), mở góc trái (L' U L), xoay mặt trước để ghép cặp (U F U' F').",
    },
    FormulaSpec {
        id: "top_cross",
        stage_label_en: "Stage 4",
        stage_label_vi: "Bước 4",
        name_en: "Top Cross (FRURUF)",
        name_vi: "Tạo chữ thập tầng cuối (FRURUF)",
        notation: "F R U R' U' F'",
        tokens: &["F", "R", "U", "R'", "U'", "F'"],
        when_en: "Yellow (top) cross is not finished yet: Dot (any angle), L-shape (back-left), or Line (horizontal).",
        when_vi: "Chữ thập tầng cuối chưa đủ: Chấm đơn (hướng nào cũng được), Chữ L (để góc trên-trái), hoặc Thanh ngang.",
        effect_en: "Advances the top-layer pattern step by step: Dot → L-shape → Line → Full Cross.",
        effect_vi: "Nâng cấp hình dáng mặt trên theo thứ tự: Chấm đơn → Chữ L → Thanh ngang → Chữ thập hoàn chỉnh.",
        memory_en: "F, then Right Trigger (R U R' U'), then undo F'.",
        memory_vi: "Xoay F, làm công thức tay phải (R U R' U'), rồi trả F'.",
    },
    FormulaSpec {
        id: "sune",
        stage_label_en: "Stage 5",
        stage_label_vi: "Bước 5",
        name_en: "Sune — Align Cross Edges",
        name_vi: "Công thức Sune (Căn cạnh chữ thập)",
        notation: "R U R' U R U2 R'",
        tokens: &["R", "U", "R'", "U", "R", "U2", "R'"],
        when_en: "Exactly 2 top-cross edges match their side centers (hold adjacent pair at Back & Right).",
        when_vi: "Chỉ có 2 cạnh chữ thập khớp tâm bên (đặt 2 cạnh đúng ở mặt Sau và Phải; nếu đối diện thì cầm tùy ý).",
        effect_en: "Cycles 3 top-layer edges while keeping the back edge fixed so all 4 cross edges align.",
        effect_vi: "Hoán vòng 3 cạnh tầng trên và giữ cố định cạnh sau để cả 4 cạnh khớp đúng màu tâm.",
        memory_en: "Up, left, down, left, up, double-left, down.",
        memory_vi: "Lên, trái, xuống, trái, lên, trái 2 lần, xuống.",
    },
    FormulaSpec {
        id: "niklas",
        stage_label_en: "Stage 6",
        stage_label_vi: "Bước 6",
        name_en: "Niklas — Cycle Top Corners",
        name_vi: "Công thức Niklas (Hoán góc tầng cuối)",
        notation: "U R U' L' U R' U' L",
        tokens: &["U", "R", "U'", "L'", "U", "R'", "U'", "L"],
        when_en: "At most 1 top corner sits in its home slot (keep the correct corner in front-right-top).",
        when_vi: "Chưa đủ 4 góc về đúng chỗ (nếu có 1 góc đúng vị trí, giữ góc đó ở trước-phải-trên).",
        effect_en: "Fixes the front-right-top corner and cycles the other 3 top corners without breaking the cross.",
        effect_vi: "Giữ nguyên góc trước-phải và hoán vòng 3 góc còn lại mà không làm hỏng chữ thập đã căn.",
        memory_en: "Push left, right up, push right, left up, reverse back down.",
        memory_vi: "Trên trái, phải lên, trên phải, trái lên — rồi lần lượt kéo phải xuống, trái xuống.",
    },
    FormulaSpec {
        id: "corner_twist",
        stage_label_en: "Stage 7",
        stage_label_vi: "Bước 7",
        name_en: "Corner Twist Cycle",
        name_vi: "Lật góc tại chỗ (R' D' R D)",
        notation: "R' D' R D",
        tokens: &["R'", "D'", "R", "D"],
        when_en: "All top corners are in their home slots, but one or more still have the top color facing sideways.",
        when_vi: "Mọi góc tầng cuối đã đứng đúng chỗ nhưng còn góc chưa hướng màu đỉnh lên trên.",
        effect_en: "Done in pairs (×2 or ×4), twists the front-right-top corner in place; bottom layer auto-repairs after the last corner!",
        effect_vi: "Làm theo cặp (×2 hoặc ×4) để lật góc trước-phải tại chỗ; tầng dưới tự khớp lại khi xong góc cuối!",
        memory_en: "Down, left, up, right — always finish with D (then turn U to bring the next corner).",
        memory_vi: "Xuống, qua trái, lên, qua phải — luôn nhớ bước D cuối, sau đó CHỈ xoay U để đưa góc tiếp theo tới.",
    },
];

pub fn formula_by_id(id: &str) -> Option<&'static FormulaSpec> {
    FORMULAS.iter().find(|f| f.id == id)
}

pub fn formula_for_reason(reason: StepReason) -> Option<&'static FormulaSpec> {
    match reason {
        StepReason::InsertCrossFlipped => formula_by_id("cross_flip"),
        StepReason::PopCornerToTop | StepReason::RightTrigger => formula_by_id("right_trigger"),
        StepReason::EjectMiddleEdge | StepReason::InsertMiddleRight => formula_by_id("middle_right"),
        StepReason::InsertMiddleLeft => formula_by_id("middle_left"),
        StepReason::TopCrossAlg => formula_by_id("top_cross"),
        StepReason::SuneAlg => formula_by_id("sune"),
        StepReason::NiklasAlg => formula_by_id("niklas"),
        StepReason::TwistCornerCycle => formula_by_id("corner_twist"),
        _ => None,
    }
}

pub fn stage_formula_summary(kind: StageKind, lang: Language) -> &'static str {
    match (kind, lang) {
        (StageKind::WhiteCross { .. }, Language::En) => "F2 (direct)  •  U' R' F R (flipped)",
        (StageKind::WhiteCross { .. }, Language::Vi) => "F2 (thẳng)  •  U' R' F R (lật cạnh)",
        (StageKind::WhiteCorners { .. }, _) => "R U R' U'",
        (StageKind::MiddleEdges, Language::En) => "R: U R U' R' U' F' U F  •  L: U' L' U L U F U' F'",
        (StageKind::MiddleEdges, Language::Vi) => "Phải: U R U' R' U' F' U F  •  Trái: U' L' U L U F U' F'",
        (StageKind::TopCross { .. }, _) => "F R U R' U' F'",
        (StageKind::AlignTopCross { .. }, _) => "R U R' U R U2 R'",
        (StageKind::PositionTopCorners { .. }, _) => "U R U' L' U R' U' L",
        (StageKind::OrientTopCorners { .. }, Language::En) => "(R' D' R D) ×2 / ×4  +  U",
        (StageKind::OrientTopCorners { .. }, Language::Vi) => "(R' D' R D) ×2 / ×4  +  xoay U",
        (StageKind::KociembaPhase1, Language::En) => "G0 → G1 = ⟨U, D, R2, L2, F2, B2⟩",
        (StageKind::KociembaPhase1, Language::Vi) => "G0 → G1 = ⟨U, D, R2, L2, F2, B2⟩",
        (StageKind::KociembaPhase2, Language::En) => "G1 → Solved (U, D, R2, L2, F2, B2 only)",
        (StageKind::KociembaPhase2, Language::Vi) => "G1 → Giải xong (chỉ U, D, R2, L2, F2, B2)",
    }
}
