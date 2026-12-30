//! Brainrot mode: silly chess-piece characters and their synthesised sounds.
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
use crate::operations_view::{Bounds, round};
use eloi_core::{PieceKind, Player, position::Piece};
use std::{f32::consts::TAU, sync::LazyLock, time::Instant};
use tiny_skia::{
    FillRule, FilterQuality, LineCap, LineJoin, Paint, PathBuilder, Pixmap, PixmapPaint, Stroke,
    Transform,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Gag {
    Bonk,
    Honk,
    Boing,
    Airhorn,
    Toot,
    Slay,
    Helicopter,
    Snore,
    Banana,
    SixSeven,
    Cook,
}
/// In declaration order, so a gag's discriminant is its index.
const GAGS: [Gag; 11] = [
    Gag::Bonk,
    Gag::Honk,
    Gag::Boing,
    Gag::Airhorn,
    Gag::Toot,
    Gag::Slay,
    Gag::Helicopter,
    Gag::Snore,
    Gag::Banana,
    Gag::SixSeven,
    Gag::Cook,
];

impl Gag {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bonk => "PAWNZO BONKINI",
            Self::Honk => "ROOKERINO YOINKERINO",
            Self::Boing => "BISHOPPO BOINGINI",
            Self::Airhorn => "KING HONKALONKUS",
            Self::Toot => "HORSELLI TOOTINI",
            Self::Slay => "QUEENIE SLAYATINA",
            Self::Helicopter => "CASTELLO HELICOPTERINO",
            Self::Snore => "SNOOZO PAWNOZZO",
            Self::Banana => "GALLOPO BANANINO",
            Self::SixSeven => "SIXO SEVENO",
            Self::Cook => "CHEFFO COOKATONI",
        }
    }
    /// Complete in-memory WAV, kept alive for asynchronous playback.
    pub fn sound(self) -> &'static [u8] {
        static SOUNDS: LazyLock<[Vec<u8>; 11]> = LazyLock::new(|| GAGS.map(wav));
        &SOUNDS[self as usize]
    }
}

pub(crate) struct Popup {
    pub gag: Gag,
    pub started: Instant,
}
impl Popup {
    pub const SECONDS: f32 = 1.7;
    pub fn age(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }
}

const RATE: u32 = 22_050;

fn wav(gag: Gag) -> Vec<u8> {
    let seconds = match gag {
        Gag::Bonk | Gag::Airhorn => 1.1,
        Gag::Snore => 1.4,
        Gag::Slay | Gag::Helicopter | Gag::Banana | Gag::Cook => 0.9,
        Gag::SixSeven => 0.7,
        Gag::Honk => 0.5,
        Gag::Boing | Gag::Toot => 0.8,
    };
    let count = (seconds * RATE as f32) as u32;
    let bytes = count * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]); // PCM, mono
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend([2, 0, 16, 0]); // 16-bit samples
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    let mut phase = 0.0f32;
    let mut noise = 1u32;
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        let on = |yes: bool| f32::from(u8::from(yes));
        let (pitch, gain) = match gag {
            Gag::Bonk => (48.0 + 170.0 * (-14.0 * t).exp(), (-3.5 * t).exp()),
            Gag::Honk => (
                if t < 0.2 { 392.0 } else { 294.0 },
                on(!(0.16..0.22).contains(&t)),
            ),
            Gag::Boing => (
                200.0 + 260.0 * t + 130.0 * (TAU * 9.0 * t).sin() * (-2.0 * t).exp(),
                (-4.0 * t).exp(),
            ),
            Gag::Airhorn => (466.0, on(t > 0.54 || t % 0.18 < 0.13)),
            Gag::Toot => (
                105.0 - 50.0 * t + 14.0 * (TAU * 6.0 * t).sin(),
                0.6 + 0.4 * (TAU * 27.0 * t).sin(),
            ),
            Gag::Slay => (950.0 * (-1.8 * t).exp() + 25.0 * (TAU * 7.0 * t).sin(), 0.9),
            Gag::Helicopter => (95.0, (TAU * 7.0 * t).sin().max(0.0)),
            Gag::Snore => (
                if t < 0.7 {
                    62.0
                } else {
                    240.0 + 500.0 * (t - 0.7)
                },
                (TAU * t / 1.4).sin().abs() * if t < 0.7 { 1.0 } else { 0.5 },
            ),
            Gag::Banana => {
                let ooh = (TAU * 2.2 * t).sin().abs();
                (330.0 + 330.0 * ooh, ooh)
            }
            Gag::SixSeven => (
                if t < 0.32 { 392.0 } else { 523.0 },
                on(!(0.26..0.34).contains(&t)),
            ),
            Gag::Cook => (0.0, (-2.5 * t).exp()),
        };
        phase += pitch / RATE as f32;
        let saw = phase.fract() * 2.0 - 1.0;
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let hiss = (noise >> 16) as f32 / 32_768.0 - 1.0;
        let wave = match gag {
            Gag::Bonk => ((phase * TAU).sin() * 3.0).tanh(),
            Gag::Boing | Gag::Slay | Gag::Banana => (phase * TAU).sin(),
            Gag::Helicopter => (saw + hiss) / 2.0,
            Gag::Snore if t < 0.7 => saw * 0.7 + hiss * 0.3,
            Gag::Snore => (phase * TAU).sin(),
            Gag::Cook => hiss,
            Gag::Airhorn => (saw + (phase * 1.26).fract() * 2.0 - 1.0) / 2.0,
            Gag::Honk | Gag::Toot | Gag::SixSeven => saw,
        };
        // Short fades prevent clicks; 0.3 leaves the speech audible on top.
        let fade = (t * 100.0).min((seconds - t) * 25.0).clamp(0.0, 1.0);
        let sample = (wave * gain * fade * 0.3 * f32::from(i16::MAX)) as i16;
        out.extend(sample.to_le_bytes());
    }
    out
}

type Rgb = (u8, u8, u8);
const INK: Rgb = (24, 22, 34);
const WHITE: Rgb = (255, 255, 255);
const RED: Rgb = (232, 58, 72);
const SKIN: Rgb = (255, 205, 160);
const YELLOW: Rgb = (255, 222, 60);
const BLUE: Rgb = (70, 130, 240);
const PINK: Rgb = (255, 130, 200);

fn paint(color: Rgb) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(color.0, color.1, color.2, 255);
    paint
}
/// Outlined circle.
fn dot(art: &mut Pixmap, x: f32, y: f32, r: f32, color: Rgb) {
    for (r, color) in [(r + 3.0, INK), (r, color)] {
        if let Some(path) = PathBuilder::from_circle(x, y, r) {
            let paint = paint(color);
            art.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
}
/// Outlined thick polyline.
fn line(art: &mut Pixmap, points: &[(f32, f32)], width: f32, color: Rgb) {
    let mut path = PathBuilder::new();
    path.move_to(points[0].0, points[0].1);
    for p in &points[1..] {
        path.line_to(p.0, p.1);
    }
    let Some(path) = path.finish() else { return };
    for (width, color) in [(width + 6.0, INK), (width, color)] {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        art.stroke_path(&path, &paint(color), &stroke, Transform::identity(), None);
    }
}

fn banana(art: &mut Pixmap, x: f32, y: f32, scale: f32) {
    let at = |angle: f32, r: f32| {
        let (sin, cos) = angle.to_radians().sin_cos();
        (x + (r * cos - 22.0) * scale, y + r * sin * scale)
    };
    let curve: [_; 9] = std::array::from_fn(|i| at(-60.0 + 15.0 * i as f32, 32.0));
    line(
        art,
        &[curve[0], at(-76.0, 34.0)],
        5.0 * scale,
        (120, 90, 30),
    );
    line(art, &curve, 13.0 * scale, YELLOW);
}

/// Eyes for a piece on the board, staring at the latest move.
pub(crate) fn googly_eyes(
    pixmap: &mut Pixmap,
    (x, y): (f32, f32),
    square: f32,
    target: (f32, f32),
) {
    let y = y - square * 0.04;
    let (dx, dy) = (target.0 - x, target.1 - y);
    let reach = square * 0.035 / dx.hypot(dy).max(1.0);
    for side in [-1.0, 1.0] {
        let x = x + side * square * 0.1;
        for (x, y, r, color) in [
            (x, y, 0.105, INK),
            (x, y, 0.085, WHITE),
            (x + dx * reach, y + dy * reach, 0.045, INK),
        ] {
            if let Some(path) = PathBuilder::from_circle(x, y, square * r) {
                let paint = paint(color);
                pixmap.fill_path(
                    &path,
                    &paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
    }
}

/// One character on a 300-by-300 transparent sticker.
fn character(gag: Gag) -> Pixmap {
    let mut art = Pixmap::new(300, 300).expect("fixed sticker size");
    let (kind, burst, eyes) = match gag {
        Gag::Bonk => (PieceKind::Pawn, (255, 120, 90), (150.0, 92.0)),
        Gag::Honk => (PieceKind::Rook, (255, 214, 64), (150.0, 128.0)),
        Gag::Boing => (PieceKind::Bishop, (90, 220, 255), (150.0, 112.0)),
        Gag::Airhorn => (PieceKind::King, (255, 110, 200), (150.0, 142.0)),
        Gag::Toot => (PieceKind::Knight, (150, 230, 90), (142.0, 98.0)),
        Gag::Slay => (PieceKind::Queen, (190, 120, 255), (150.0, 142.0)),
        Gag::Helicopter => (PieceKind::Rook, (120, 200, 255), (150.0, 128.0)),
        Gag::Snore => (PieceKind::Pawn, (90, 110, 190), (150.0, 92.0)),
        Gag::Banana => (PieceKind::Knight, (90, 190, 120), (142.0, 98.0)),
        Gag::SixSeven => (PieceKind::Pawn, (255, 150, 40), (150.0, 92.0)),
        Gag::Cook => (PieceKind::Bishop, (255, 170, 120), (150.0, 112.0)),
    };
    let mut star = PathBuilder::new();
    for i in 0..32 {
        let r = if i % 2 == 0 { 148.0 } else { 116.0 };
        let (sin, cos) = (TAU * i as f32 / 32.0).sin_cos();
        if i == 0 {
            star.move_to(150.0 + r * cos, 150.0 + r * sin);
        } else {
            star.line_to(150.0 + r * cos, 150.0 + r * sin);
        }
    }
    star.close();
    if let Some(star) = star.finish() {
        art.fill_path(
            &star,
            &paint(burst),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    // Behind the body: legs, or a spring, or something worse.
    if gag == Gag::Boing {
        let coil: Vec<_> = (0..7)
            .map(|i| {
                (
                    if i % 2 == 0 { 118.0 } else { 182.0 },
                    208.0 + i as f32 * 11.0,
                )
            })
            .collect();
        line(&mut art, &coil, 7.0, (190, 196, 214));
    } else {
        for (hip, foot) in [(125.0, 98.0), (175.0, 202.0)] {
            line(&mut art, &[(hip, 215.0), (foot, 262.0)], 9.0, SKIN);
            let toe = if foot < 150.0 {
                foot - 26.0
            } else {
                foot + 26.0
            };
            line(&mut art, &[(foot, 268.0), (toe, 272.0)], 20.0, RED);
            line(&mut art, &[(foot, 280.0), (toe, 283.0)], 5.0, WHITE);
        }
    }
    if gag == Gag::Toot {
        for (x, y, r) in [
            (236.0, 196.0, 24.0),
            (264.0, 172.0, 17.0),
            (270.0, 212.0, 14.0),
        ] {
            dot(&mut art, x, y, r, (126, 170, 60));
        }
    }
    let piece = Piece {
        owner: if gag == Gag::SixSeven {
            Player::Black
        } else {
            Player::White
        },
        kind,
        promoted: false,
    };
    let image = crate::render::classic_piece_image(piece, 210.0);
    let scale = 210.0 / image.width() as f32;
    let smooth = PixmapPaint {
        quality: FilterQuality::Bicubic,
        ..Default::default()
    };
    let place = Transform::from_row(scale, 0.0, 0.0, scale, 45.0, 28.0);
    art.draw_pixmap(0, 0, image.as_ref(), &smooth, place, None);
    let (x, y) = eyes;
    // Arms and whatever they are holding.
    line(
        &mut art,
        &[(105.0, 178.0), (66.0, 196.0), (52.0, 164.0)],
        9.0,
        SKIN,
    );
    line(
        &mut art,
        &[(195.0, 178.0), (232.0, 160.0), (238.0, 122.0)],
        9.0,
        SKIN,
    );
    match gag {
        Gag::Bonk => {
            line(
                &mut art,
                &[(238.0, 126.0), (244.0, 84.0)],
                9.0,
                (176, 112, 60),
            );
            line(
                &mut art,
                &[(246.0, 74.0), (254.0, 26.0)],
                24.0,
                (206, 140, 80),
            );
        }
        Gag::Honk => {
            dot(&mut art, 246.0, 92.0, 34.0, (166, 118, 70));
            line(&mut art, &[(234.0, 58.0), (258.0, 58.0)], 8.0, RED);
            line(
                &mut art,
                &[(238.0, 82.0), (254.0, 102.0)],
                5.0,
                (255, 214, 64),
            );
            line(
                &mut art,
                &[(254.0, 82.0), (238.0, 102.0)],
                5.0,
                (255, 214, 64),
            );
        }
        Gag::Airhorn => {
            line(&mut art, &[(238.0, 118.0), (238.0, 92.0)], 26.0, RED);
            line(&mut art, &[(238.0, 72.0), (262.0, 62.0)], 10.0, WHITE);
            line(&mut art, &[(268.0, 42.0), (276.0, 80.0)], 12.0, WHITE);
        }
        Gag::Slay => {
            line(
                &mut art,
                &[(226.0, 146.0), (238.0, 122.0), (250.0, 146.0)],
                5.0,
                YELLOW,
            );
            line(&mut art, &[(222.0, 160.0), (254.0, 160.0)], 28.0, PINK);
        }
        Gag::Helicopter => {
            line(&mut art, &[(150.0, 58.0), (150.0, 26.0)], 7.0, YELLOW);
            line(&mut art, &[(92.0, 34.0), (150.0, 24.0)], 13.0, RED);
            line(&mut art, &[(150.0, 24.0), (208.0, 14.0)], 13.0, BLUE);
            dot(&mut art, 238.0, 118.0, 10.0, SKIN);
        }
        Gag::Snore => {
            line(&mut art, &[(122.0, 62.0), (178.0, 62.0)], 16.0, WHITE);
            line(
                &mut art,
                &[(142.0, 46.0), (178.0, 30.0), (204.0, 56.0)],
                20.0,
                BLUE,
            );
            dot(&mut art, 208.0, 64.0, 11.0, WHITE);
            for (x, y, s) in [(232.0, 92.0, 18.0), (258.0, 52.0, 26.0)] {
                let z = [(x, y), (x + s, y), (x, y + s), (x + s, y + s)];
                line(&mut art, &z, 5.0, WHITE);
            }
        }
        Gag::Banana => {
            banana(&mut art, 240.0, 92.0, 1.0);
            banana(&mut art, 52.0, 142.0, 1.0);
        }
        Gag::SixSeven => {
            let six = [
                (66.0, 84.0),
                (42.0, 104.0),
                (38.0, 138.0),
                (66.0, 138.0),
                (66.0, 114.0),
                (42.0, 114.0),
            ];
            line(&mut art, &six, 8.0, YELLOW);
            line(
                &mut art,
                &[(224.0, 58.0), (258.0, 58.0), (236.0, 112.0)],
                8.0,
                YELLOW,
            );
        }
        Gag::Cook => {
            line(&mut art, &[(126.0, 74.0), (174.0, 74.0)], 18.0, WHITE);
            for (x, y) in [(124.0, 48.0), (176.0, 48.0), (150.0, 38.0)] {
                dot(&mut art, x, y, 20.0, WHITE);
            }
            line(
                &mut art,
                &[(238.0, 120.0), (246.0, 96.0)],
                8.0,
                (120, 124, 140),
            );
            line(
                &mut art,
                &[(224.0, 84.0), (274.0, 84.0)],
                16.0,
                (70, 74, 90),
            );
            line(&mut art, &[(236.0, 72.0), (262.0, 72.0)], 8.0, WHITE);
            dot(&mut art, 249.0, 66.0, 7.0, (255, 190, 30));
        }
        Gag::Boing | Gag::Toot => dot(&mut art, 238.0, 118.0, 10.0, SKIN),
    }
    dot(&mut art, 52.0, 162.0, 10.0, SKIN);
    // Googly eyes that disagree about where to look, and a gormless grin.
    for (dx, r, px, py) in [(-21.0, 19.0, -6.0, 6.0), (21.0, 23.0, 8.0, -7.0)] {
        if gag == Gag::Snore {
            let lid = [(x + dx - 12.0, y), (x + dx, y + 7.0), (x + dx + 12.0, y)];
            line(&mut art, &lid, 3.0, INK);
            continue;
        }
        if gag == Gag::Slay {
            line(&mut art, &[(x, y - 4.0), (x + dx * 1.9, y - 8.0)], 5.0, INK);
            line(&mut art, &[(x + dx - 8.0, y), (x + dx + 8.0, y)], 22.0, INK);
            line(
                &mut art,
                &[(x + dx - 6.0, y - 5.0), (x + dx, y - 5.0)],
                2.0,
                PINK,
            );
            continue;
        }
        dot(&mut art, x + dx, y, r, WHITE);
        dot(&mut art, x + dx + px, y + py, 5.0, INK);
    }
    line(
        &mut art,
        &[(x - 17.0, y + 38.0), (x + 17.0, y + 38.0)],
        15.0,
        (120, 20, 40),
    );
    line(
        &mut art,
        &[(x + 5.0, y + 44.0), (x + 9.0, y + 56.0)],
        10.0,
        (255, 130, 160),
    );
    line(
        &mut art,
        &[(x - 8.0, y + 32.0), (x - 6.0, y + 34.0)],
        6.0,
        WHITE,
    );
    art
}

/// Caption strip shared by the painted band and its GDI text.
pub(crate) fn caption(board: Bounds) -> Bounds {
    Bounds {
        x: board.x + board.w * 0.14,
        y: board.y + board.h * 0.8,
        w: board.w * 0.72,
        h: 44.0,
    }
}

/// Bounce a character over the board; purely visual, so clicks still reach it.
pub(crate) fn draw(pixmap: &mut Pixmap, board: Bounds, gag: Gag, age: f32) {
    static ART: LazyLock<[Pixmap; 11]> = LazyLock::new(|| GAGS.map(character));
    if gag == Gag::Airhorn {
        // Banana rain for the big moments.
        for i in 0..16u8 {
            let i = f32::from(i);
            let fall = age * (0.7 + (i * 0.37).fract() * 0.5) - (i * 0.61).fract() * 0.5;
            if (0.0..0.94).contains(&fall) {
                let x = board.x + board.w * (0.05 + 0.06 * i);
                banana(
                    pixmap,
                    x,
                    board.y + board.h * (0.04 + fall),
                    board.w / 700.0,
                );
            }
        }
    }
    round(pixmap, caption(board), 14.0, (24, 22, 34, 235));
    let wobble = (-4.0 * age).exp() * (age * 22.0).sin();
    let leaving = ((Popup::SECONDS - age) / 0.2).clamp(0.02, 1.0);
    let scale = board.w * 0.68 / 300.0 * (age * 9.0).clamp(0.02, 1.0) * leaving;
    let place = Transform::from_translate(-150.0, -150.0)
        .post_scale(scale * (1.0 + 0.3 * wobble), scale * (1.0 - 0.3 * wobble))
        .post_rotate(7.0 * (age * 13.0).sin())
        .post_translate(board.x + board.w / 2.0, board.y + board.h * 0.45);
    let smooth = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..Default::default()
    };
    pixmap.draw_pixmap(0, 0, ART[gag as usize].as_ref(), &smooth, place, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_gag_has_its_own_character_and_a_valid_quiet_enough_sound() {
        let mut faces = std::collections::HashSet::new();
        for gag in GAGS {
            assert!(faces.insert(character(gag).data().to_vec()));
            let wav = gag.sound();
            let size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!((&wav[..4], wav.len()), (&b"RIFF"[..], 44 + size));
            let peak = wav[44..]
                .chunks_exact(2)
                .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
                .max()
                .unwrap();
            assert!((4_000..=10_000).contains(&peak), "{gag:?} peak {peak}");
        }
    }
}
