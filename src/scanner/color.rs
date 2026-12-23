use crate::cube::Color;

/// CIE Lab color (D65 reference white).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

/// Normalized rectangle in `[0.0, 1.0]` image coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectNorm {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectNorm {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// Centered square ROI occupying `fraction` of the image's shorter side.
    pub fn centered_square(width: u32, height: u32, fraction: f32) -> Self {
        let fw = width.max(1) as f32;
        let fh = height.max(1) as f32;
        let side = fw.min(fh) * fraction.clamp(0.2, 0.95);
        let w = side / fw;
        let h = side / fh;
        Self {
            x: (1.0 - w) * 0.5,
            y: (1.0 - h) * 0.5,
            w,
            h,
        }
    }
}

fn srgb_to_linear(c: u8) -> f32 {
    let v = c as f32 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn lab_f(t: f32) -> f32 {
    const DELTA: f32 = 6.0 / 29.0;
    if t > DELTA * DELTA * DELTA {
        t.cbrt()
    } else {
        t / (3.0 * DELTA * DELTA) + 4.0 / 29.0
    }
}

/// Convert sRGB `[r, g, b]` to CIE Lab (D65).
pub fn rgb_to_lab(rgb: [u8; 3]) -> Lab {
    let r = srgb_to_linear(rgb[0]);
    let g = srgb_to_linear(rgb[1]);
    let b = srgb_to_linear(rgb[2]);

    // sRGB -> XYZ (D65)
    let x = 0.4124564 * r + 0.3575761 * g + 0.1804375 * b;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = 0.0193339 * r + 0.1191920 * g + 0.9503041 * b;

    // Normalize by D65 white point
    let fx = lab_f(x / 0.95047);
    let fy = lab_f(y / 1.00000);
    let fz = lab_f(z / 1.08883);

    Lab {
        l: 116.0 * fy - 16.0,
        a: 500.0 * (fx - fy),
        b: 200.0 * (fy - fz),
    }
}

/// Euclidean color distance in CIE Lab space (CIE76 ΔE).
#[inline]
pub fn delta_e76(a: Lab, b: Lab) -> f32 {
    let dl = a.l - b.l;
    let da = a.a - b.a;
    let db = a.b - b.b;
    (dl * dl + da * da + db * db).sqrt()
}

/// Sample the median RGB color of the central 35% patch of each cell in a 3×3 ROI grid.
/// Returns row-major `[u8; 3]` samples for stickers `0..9`.
pub fn sample_grid_rgb(rgb: &[u8], width: u32, height: u32, roi: RectNorm) -> [[u8; 3]; 9] {
    let mut out = [[128u8; 3]; 9];
    if width == 0 || height == 0 || rgb.len() < (width as usize * height as usize * 3) {
        return out;
    }

    let fw = width as f32;
    let fh = height as f32;
    let mut rs = Vec::with_capacity(256);
    let mut gs = Vec::with_capacity(256);
    let mut bs = Vec::with_capacity(256);

    for row in 0..3 {
        for col in 0..3 {
            let cell_w = roi.w / 3.0;
            let cell_h = roi.h / 3.0;
            let cx = roi.x + (col as f32 + 0.5) * cell_w;
            let cy = roi.y + (row as f32 + 0.5) * cell_h;
            let half_w = cell_w * 0.175; // central 35%
            let half_h = cell_h * 0.175;

            let x0 = ((cx - half_w) * fw).floor().max(0.0) as u32;
            let x1 = ((cx + half_w) * fw).ceil().min(fw - 1.0).max(x0 as f32) as u32;
            let y0 = ((cy - half_h) * fh).floor().max(0.0) as u32;
            let y1 = ((cy + half_h) * fh).ceil().min(fh - 1.0).max(y0 as f32) as u32;

            let step_x = ((x1 - x0) / 10).max(1);
            let step_y = ((y1 - y0) / 10).max(1);

            rs.clear();
            gs.clear();
            bs.clear();
            let mut y = y0;
            while y <= y1 {
                let mut x = x0;
                while x <= x1 {
                    let i = (y as usize * width as usize + x as usize) * 3;
                    rs.push(rgb[i]);
                    gs.push(rgb[i + 1]);
                    bs.push(rgb[i + 2]);
                    x += step_x;
                }
                y += step_y;
            }

            if !rs.is_empty() {
                rs.sort_unstable();
                gs.sort_unstable();
                bs.sort_unstable();
                let mid = rs.len() / 2;
                out[row * 3 + col] = [rs[mid], gs[mid], bs[mid]];
            }
        }
    }

    out
}

/// Default CIE Lab prototypes for the 6 standard cube colors (used for live preview before calibration).
pub fn default_lab_prototypes() -> [Lab; 6] {
    [
        rgb_to_lab(Color::White.rgb()),
        rgb_to_lab(Color::Red.rgb()),
        rgb_to_lab(Color::Green.rgb()),
        rgb_to_lab(Color::Yellow.rgb()),
        rgb_to_lab(Color::Orange.rgb()),
        rgb_to_lab(Color::Blue.rgb()),
    ]
}

fn nearest_color(lab: Lab, prototypes: &[Lab; 6]) -> Color {
    let mut best_idx = 0usize;
    let mut best_dist = f32::INFINITY;
    for i in 0..6 {
        let d = delta_e76(lab, prototypes[i]);
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }
    Color::ALL[best_idx]
}

/// Classify a single 3×3 face sample for live preview using default color references.
pub fn classify_preview_face(samples: &[[u8; 3]; 9]) -> [Color; 9] {
    let protos = default_lab_prototypes();
    std::array::from_fn(|i| nearest_color(rgb_to_lab(samples[i]), &protos))
}

/// Classify all 6 captured faces (`[U, R, F, D, L, B]` order) by calibrating Lab color prototypes
/// directly from the 6 captured center stickers (`face_samples[face][4]`).
///
/// The expected center colors follow standard WCA orientation:
/// `U=White, R=Red, F=Green, D=Yellow, L=Orange, B=Blue`.
pub fn classify_all_faces_calibrated(face_samples: &[[[u8; 3]; 9]; 6]) -> [Color; 54] {
    // Map each Color to its captured center sticker's Lab value.
    let mut prototypes = default_lab_prototypes();
    for face_idx in 0..6 {
        let center_color = crate::cube::Face::ALL[face_idx].default_color();
        prototypes[center_color.index()] = rgb_to_lab(face_samples[face_idx][4]);
    }

    let mut result = [Color::White; 54];
    for face_idx in 0..6 {
        let center_color = crate::cube::Face::ALL[face_idx].default_color();
        for sticker_idx in 0..9 {
            if sticker_idx == 4 {
                result[face_idx * 9 + 4] = center_color;
            } else {
                let lab = rgb_to_lab(face_samples[face_idx][sticker_idx]);
                result[face_idx * 9 + sticker_idx] = nearest_color(lab, &prototypes);
            }
        }
    }
    result
}
