use super::map::*;
use super::pixels::{PixelBuf, Rgb};
use crate::office::ModelClass;

const WORKER: [&str; 10] = [".KKKK.","KHHHHK","KSSSSK","KSESEK",".KSSK.","KBBBBK","KBBBBK","KBBBBK",".KPPK.",".K..K."];
const BOSS: [&str; 13] = ["..KKKK..",".KHHHHK.",".KSSSSK.",".KSEESK.","..KSSK..",".KBBBBK.","KBBGGBBK","KBBGGBBK",".KBBBBK.",".KBBBBK.","..KPPK..","..KPPK..","..K..K.."];

pub fn draw_sprite(p: &mut PixelBuf, x: i32, y: i32, model: &ModelClass, id: &str, boss: bool, external: bool, frame: bool, bob: bool) {
    let rows: &[&str] = if boss { &BOSS } else { &WORKER };
    let y = y - i32::from(bob);
    let hair = HAIRS[stable_hash(id) % HAIRS.len()];
    for (dy, row) in rows.iter().enumerate() {
        for (dx, mut c) in row.chars().enumerate() {
            if !boss && frame && dy == 9 { c = "..KK..".chars().nth(dx).unwrap(); }
            if c != '.' {
                p.set(x + dx as i32, y + dy as i32, color(c, model, if external { (0xe8,0x91,0x2c) } else { hair }));
            }
        }
    }
    if external {
        p.rect(x + 1, y, 4, 1, (0xe8,0x91,0x2c));
        p.rect(x, y + 1, 6, 1, (0xb0,0x6f,0x1e));
    }
}

pub fn draw_page_flip(p: &mut PixelBuf, x: i32, y: i32, frame: bool) {
    let paper = (0xf4, 0xee, 0xd8);
    let shade = (0xc9, 0xbd, 0xa0);
    p.rect(x, y, if frame { 4 } else { 3 }, 2, paper);
    p.set(x + if frame { 3 } else { 2 }, y + 1, shade);
    if frame {
        p.set(x + 1, y - 1, paper);
    }
}

pub fn draw_typing(p: &mut PixelBuf, x: i32, y: i32, frame: bool) {
    let key = (0x54, 0x60, 0x69);
    let shade = (0x32, 0x3b, 0x42);
    p.rect(x, y, 4, 1, shade);
    p.set(x + if frame { 1 } else { 2 }, y, key);
    p.set(x + if frame { 3 } else { 0 }, y - 1, SKIN);
}

pub fn draw_marker_stroke(p: &mut PixelBuf, x: i32, y: i32, frame: bool) {
    let ink = (0x4f, 0x83, 0xc2);
    let shade = (0x36, 0x61, 0x96);
    p.rect(x, y, if frame { 6 } else { 3 }, 1, ink);
    p.set(x, y + 1, shade);
    if frame {
        p.set(x + 5, y + 1, shade);
    }
}

pub fn shirt(model: &ModelClass) -> Rgb {
    match model { ModelClass::Fable=>FABLE, ModelClass::Opus=>OPUS, ModelClass::Sonnet=>SONNET, ModelClass::Haiku=>HAIKU, ModelClass::External=>(0xaa,0xb2,0xbd), _=>(0x9a,0xa0,0xa8) }
}

fn color(c: char, model: &ModelClass, hair: Rgb) -> Rgb {
    match c { 'K'|'E'=>OUTLINE, 'H'=>hair, 'S'=>SKIN, 'B'=>shirt(model), 'P'=>PANTS, 'G'=>GOLD, _=>OUTLINE }
}

fn stable_hash(s: &str) -> usize {
    s.bytes().fold(2166136261usize, |h, b| h.wrapping_mul(16777619) ^ b as usize)
}
