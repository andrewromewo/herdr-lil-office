use super::pixels::{PixelBuf, Rgb};
use crate::office::Job;

pub const OUTLINE: Rgb = (0x24, 0x1f, 0x1f);
pub const GOLD: Rgb = (0xe8, 0xb2, 0x3c);
pub const SKIN: Rgb = (0xf2, 0xc9, 0x9a);
pub const PANTS: Rgb = (0x3a, 0x3f, 0x52);
pub const HAIRS: [Rgb; 3] = [
    (0x4a, 0x36, 0x27),
    (0x20, 0x24, 0x2c),
    (0x7a, 0x4a, 0x2a),
];
pub const FABLE: Rgb = (0xd1, 0x60, 0xd1);
pub const OPUS: Rgb = (0x4f, 0xc3, 0xd9);
pub const SONNET: Rgb = (0x63, 0xc5, 0x63);
pub const HAIKU: Rgb = (0x8a, 0xb4, 0xf0);
pub const FLOOR_H: i32 = 26;
pub const LOBBY_Y: i32 = 87;

pub fn blank() -> PixelBuf {
    let mut p = PixelBuf::new(140, 104);
    p.rect(0, 0, 140, 104, (0x08, 0x0d, 0x1a));
    for (x, y) in [
        (18, 7),
        (37, 20),
        (62, 5),
        (86, 15),
        (111, 8),
        (132, 25),
        (25, 42),
        (104, 37),
    ] {
        p.set(x, y, (0xa9, 0xb9, 0xd3));
    }
    p
}

pub fn shaft(p: &mut PixelBuf, top: i32) {
    p.rect(1, top, 10, 104 - top, (0x1a, 0x1f, 0x2b));
    p.rect(5, top, 1, 104 - top, (0x10, 0x14, 0x1d));
    p.rect(10, top, 1, 104 - top, OUTLINE);
}

pub fn car(p: &mut PixelBuf, y: i32) {
    p.rect(2, y, 8, 13, OUTLINE);
    p.rect(3, y + 1, 6, 11, (0xc8, 0xcf, 0xdb));
    p.rect(6, y + 1, 1, 11, (0x8f, 0x97, 0xa8));
    p.rect(4, y + 3, 4, 2, (0x5f, 0x70, 0x8c));
}

pub fn floor(
    p: &mut PixelBuf,
    y: i32,
    index: usize,
    label: &str,
    count: usize,
    jobs: &[Job],
    worker_jobs: &[Job],
) {
    let walls = [
        ((0x4d, 0x20, 0x29), (0x8a, 0x3a, 0x44), (0xa5, 0x52, 0x5c)),
        ((0x2c, 0x34, 0x46), (0x4d, 0x5a, 0x75), (0x66, 0x74, 0x8f)),
        ((0x5a, 0x46, 0x32), (0x8a, 0x6f, 0x4d), (0xa3, 0x85, 0x5e)),
        ((0x16, 0x1c, 0x2c), (0x2c, 0x38, 0x52), (0x3d, 0x4a, 0x68)),
    ];
    let (cap, face, lip) = walls[index % walls.len()];
    p.rect(12, y, 127, 2, cap);
    p.rect(12, y + 2, 127, 4, face);
    p.rect(12, y + 2, 127, 1, lip);
    p.checker(
        12,
        y + 7,
        127,
        18,
        (0xe3, 0xbd, 0x85),
        (0xd9, 0xb0, 0x76),
        4,
    );
    p.rect(12, y + 25, 127, 1, OUTLINE);
    p.rect(12, y, 72, 7, (0x22, 0x26, 0x2e));
    p.rect(12, y, 2, 7, shirt_accent(index));

    let floor_number = (index + 1).to_string();
    let label_width = 17usize.saturating_sub(floor_number.chars().count() + 1);
    let label: String = label
        .to_ascii_uppercase()
        .chars()
        .take(label_width)
        .collect();
    text(
        p,
        16,
        y + 1,
        &format!("{floor_number} {label}"),
        (0xf2, 0xf4, 0xf7),
    );
    text(p, 130, y + 1, &count.to_string(), (0xf2, 0xf4, 0xf7));
    p.rect(44, y + 7, 1, 18, OUTLINE);
    p.rect(44, y + 11, 1, 8, (0x9f, 0xd4, 0xd8));
    desk_gold(p, 27, y + 17);
    for (room_index, job) in jobs.iter().take(3).enumerate() {
        let occupants = worker_jobs.iter().filter(|worker_job| **worker_job == *job).count();
        section(p, y, 45 + room_index as i32 * 31, *job, occupants);
    }
}

pub fn lobby(p: &mut PixelBuf, elapsed_ms: u128) {
    let y = LOBBY_Y;
    p.rect(12, y, 127, 2, (0x5a, 0x46, 0x32));
    p.rect(12, y + 2, 127, 4, (0x8a, 0x6f, 0x4d));
    p.rect(12, y + 2, 127, 1, (0xa3, 0x85, 0x5e));
    p.checker(
        12,
        y + 6,
        127,
        10,
        (0xc9, 0xcc, 0xd2),
        (0xbf, 0xc3, 0xca),
        4,
    );
    p.rect(12, y + 16, 127, 1, OUTLINE);
    p.rect(68, y + 6, 14, 10, OUTLINE);
    p.rect(69, y + 7, 12, 9, (0x6a, 0x4a, 0x2f));
    p.set(79, y + 11, GOLD);
    p.rect(66, y + 12, 18, 4, (0x7f, 0x9a, 0xb0));
    p.rect(67, y + 13, 16, 2, (0x8f, 0xa8, 0xbd));
    plant(p, 122, y + 10);
    draw_juniper(p, elapsed_ms);
}

const JUNIPER: [&str; 6] = [
    "..KK........",
    ".KKKK......K",
    ".KEKK.....KK",
    ".KCKKKKKKKK.",
    "..WKKKKKKK..",
    "..WKKKKKKK..",
];

const JUNIPER_SLEEP: [&str; 5] = [
    ".KK......",
    "KKKK..KK.",
    "KEKKKKKKK",
    ".KCWKKKKK",
    "..KKKKKK.",
];

pub fn juniper_bounds(elapsed_ms: u128) -> (i32, i32, i32, i32) {
    let cycle = elapsed_ms % 28000;
    if cycle >= 20000 {
        (87, LOBBY_Y + 11, 9, 5)
    } else {
        let phase = (cycle / 300) as i32;
        let x = 18
            + if (phase / 38) % 2 == 0 {
                phase % 38
            } else {
                37 - phase % 38
            };
        (x, LOBBY_Y + 8, 12, 8)
    }
}

fn draw_juniper(p: &mut PixelBuf, elapsed_ms: u128) {
    let cycle = elapsed_ms % 28000;
    if cycle >= 20000 {
        let (x, dog_y, _, _) = juniper_bounds(elapsed_ms);
        draw_dog_rows(p, x, dog_y, &JUNIPER_SLEEP, false);
        return;
    }

    let phase = (cycle / 300) as i32;
    let moving_right = (phase / 38) % 2 == 0;
    let (x, dog_y, _, _) = juniper_bounds(elapsed_ms);
    let frame = (cycle / 400) % 2 == 1;
    draw_dog_rows(p, x, dog_y, &JUNIPER, moving_right);
    let legs = if frame {
        [(2, 6), (9, 6), (3, 7), (8, 7)]
    } else {
        [(3, 6), (8, 6), (2, 7), (9, 7)]
    };
    for (leg_x, leg_y) in legs {
        let draw_x = if moving_right { 11 - leg_x } else { leg_x };
        p.set(x + draw_x, dog_y + leg_y, (0x14, 0x14, 0x14));
    }
}

fn draw_dog_rows<const N: usize>(
    p: &mut PixelBuf,
    x: i32,
    y: i32,
    rows: &[&str; N],
    mirrored: bool,
) {
    let width = rows[0].chars().count() as i32;
    for (dy, row) in rows.iter().enumerate() {
        for (dx, pixel) in row.chars().enumerate() {
            if pixel == '.' {
                continue;
            }
            let draw_x = if mirrored {
                width - 1 - dx as i32
            } else {
                dx as i32
            };
            let color = match pixel {
                'K' => {
                    if (dx + dy) % 3 == 0 {
                        OUTLINE
                    } else {
                        (0x14, 0x14, 0x14)
                    }
                }
                'W' => (0xee, 0xee, 0xee),
                'E' => (0xff, 0xff, 0xff),
                'C' => GOLD,
                _ => OUTLINE,
            };
            p.set(x + draw_x, y + dy as i32, color);
        }
    }
}

fn section(p: &mut PixelBuf, y: i32, x: i32, job: Job, occupants: usize) {
    p.rect(x, y + 7, 1, 18, OUTLINE);
    match job {
        Job::Research => {
            bookshelf(p, x + 2, y + 9);
            reading_desk(p, x + 16, y + 18);
        }
        Job::Coding => {
            p.checker(
                x + 1,
                y + 7,
                30,
                18,
                (0x39, 0x41, 0x5a),
                (0x32, 0x3a, 0x50),
                3,
            );
            for index in 0..occupants.min(2) {
                computer_desk(p, x + 2 + index as i32 * 15, y + 18);
            }
        }
        Job::WebResearch => globe_desk(p, x + 5, y + 18),
        Job::MdUpkeep => whiteboard(p, x + 3, y + 11, 24),
        Job::Generic => plain_desk(p, x + 7, y + 18),
        Job::Boss => {}
    }
}

pub fn worker_slot(y: i32, section: Option<usize>, occupant: usize) -> (f32, f32) {
    match section {
        Some(index) => (
            48.0 + index as f32 * 31.0 + (occupant % 2) as f32 * 14.0,
            (y + 8) as f32,
        ),
        None => (
            108.0 + (occupant % 3) as f32 * 9.0,
            (y + 10) as f32,
        ),
    }
}
fn desk_gold(p: &mut PixelBuf, x: i32, y: i32) {
    furn(p, x, y, 12, 3, 3, GOLD, (0xb3, 0x80, 0x1f));
}

fn bookshelf(p: &mut PixelBuf, x: i32, y: i32) {
    furn(
        p,
        x,
        y,
        10,
        2,
        9,
        (0xa8, 0x74, 0x3f),
        (0x8a, 0x5a, 0x30),
    );
    let books = [FABLE, (0xc9, 0x8d, 0x3f), (0x2f, 0x8a, 0x8a), SONNET];
    for row in 0..3 {
        for index in 0..4 {
            p.rect(x + 1 + index * 2, y + 2 + row * 3, 1, 2, books[index as usize]);
        }
        p.rect(x, y + 4 + row * 3, 10, 1, (0x6e, 0x45, 0x23));
    }
}

fn reading_desk(p: &mut PixelBuf, x: i32, y: i32) {
    furn(p, x, y, 12, 3, 3, (0xc0, 0x8a, 0x4e), (0xa6, 0x71, 0x3d));
    p.rect(x + 3, y, 3, 2, (0xf4, 0xee, 0xd8));
    p.rect(x + 6, y, 3, 2, (0xc9, 0xbd, 0xa0));
}

fn computer_desk(p: &mut PixelBuf, x: i32, y: i32) {
    furn(p, x, y, 14, 3, 3, (0x8f, 0x97, 0xa8), (0x6b, 0x73, 0x86));
    p.rect(x + 1, y - 6, 7, 6, OUTLINE);
    p.rect(x + 2, y - 5, 5, 4, (0x14, 0x1b, 0x2a));
    p.rect(x + 2, y - 5, 5, 1, (0x8f, 0xe0, 0xff));
    p.rect(x + 3, y - 3, 3, 1, (0x4f, 0xe0, 0x89));
}

fn globe_desk(p: &mut PixelBuf, x: i32, y: i32) {
    plain_desk_color(p, x, y, (0x57, 0xb0, 0xab), (0x2f, 0x8a, 0x8a));
    p.rect(x + 10, y - 4, 3, 3, (0x2f, 0x6f, 0x8f));
    p.set(x + 11, y - 5, OUTLINE);
}

fn whiteboard(p: &mut PixelBuf, x: i32, y: i32, w: i32) {
    p.rect(x - 1, y - 1, w + 2, 8, OUTLINE);
    p.rect(x, y, w, 6, (0xee, 0xf1, 0xee));
    p.rect(x + 2, y + 1, w - 8, 1, (0x8a, 0x94, 0xb0));
    p.rect(x + 2, y + 3, w - 5, 1, (0xb0, 0x6a, 0x6a));
}

fn plain_desk(p: &mut PixelBuf, x: i32, y: i32) {
    plain_desk_color(p, x, y, (0xb9, 0xdc, 0xb2), (0x37, 0x7a, 0x3e));
}

fn plain_desk_color(p: &mut PixelBuf, x: i32, y: i32, top: Rgb, front: Rgb) {
    furn(p, x, y, 12, 3, 3, top, front);
    p.rect(x + 4, y - 4, 5, 4, OUTLINE);
    p.rect(x + 5, y - 3, 3, 2, (0xbf, 0xe3, 0xef));
}

fn furn(p: &mut PixelBuf, x: i32, y: i32, w: i32, top_h: i32, front_h: i32, top: Rgb, front: Rgb) {
    p.rect(x - 1, y - 1, w + 2, top_h + front_h + 2, OUTLINE);
    p.rect(x, y, w, top_h, top);
    p.rect(x, y + top_h, w, front_h, front);
}

fn plant(p: &mut PixelBuf, x: i32, y: i32) {
    for (dy, row) in [".LL.", "LDLL", ".LD.", "KPPK", ".PP."]
        .iter()
        .enumerate()
    {
        for (dx, pixel) in row.chars().enumerate() {
            if pixel != '.' {
                let color = match pixel {
                    'L' => (0x3f, 0x91, 0x45),
                    'D' => (0x2c, 0x6e, 0x33),
                    'P' => (0xa8, 0x50, 0x2e),
                    _ => OUTLINE,
                };
                p.set(x + dx as i32, y + dy as i32, color);
            }
        }
    }
}

fn shirt_accent(index: usize) -> Rgb {
    [FABLE, OPUS, SONNET, HAIKU][index % 4]
}

fn text(p: &mut PixelBuf, x: i32, y: i32, value: &str, color: Rgb) {
    let mut pixel_x = x;
    for character in value.chars() {
        if character == ' ' {
            pixel_x += 4;
            continue;
        }
        let rows = glyph(character);
        for (dy, row) in rows.iter().enumerate() {
            for dx in 0..3 {
                if row & (1 << (2 - dx)) != 0 {
                    p.set(pixel_x + dx, y + dy as i32, color);
                }
            }
        }
        pixel_x += 4;
    }
}
fn glyph(character: char) -> [u8; 5] {
    match character.to_ascii_uppercase() {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [5, 7, 7, 7, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 3, 1],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 7, 4, 7],
        '3' => [6, 1, 3, 1, 6],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 7, 5, 7],
        '7' => [7, 1, 2, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 6],
        _ => [0; 5],
    }
}
