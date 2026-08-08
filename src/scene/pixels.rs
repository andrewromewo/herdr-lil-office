use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

pub type Rgb = (u8, u8, u8);
pub const BACKGROUND: Rgb = (13, 18, 17);

#[derive(Clone)]
pub struct PixelBuf {
    pub w: usize,
    pub h: usize,
    pub data: Vec<Option<Rgb>>,
}

impl PixelBuf {
    pub fn new(w: usize, h: usize) -> PixelBuf {
        PixelBuf { w, h, data: vec![None; w * h] }
    }

    pub fn set(&mut self, x: i32, y: i32, color: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.data[y as usize * self.w + x as usize] = Some(color);
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb) {
        for py in y..y + h {
            for px in x..x + w {
                self.set(px, py, color);
            }
        }
    }

    pub fn checker(&mut self, x: i32, y: i32, w: i32, h: i32, a: Rgb, b: Rgb, s: i32) {
        for py in y..y + h {
            for px in x..x + w {
                self.set(px, py, if ((px - x) / s + (py - y) / s) % 2 == 0 { a } else { b });
            }
        }
    }

    fn get(&self, x: usize, y: usize) -> Rgb {
        self.data[y * self.w + x].unwrap_or(BACKGROUND)
    }

    pub fn to_lines(&self, cols: usize, rows: usize) -> Vec<Line<'static>> {
        let visible_w = self.w.min(cols);
        let visible_h = self.h.min(rows * 2);
        let src_x = self.w.saturating_sub(cols) / 2;
        let src_y = self.h.saturating_sub(rows * 2) / 2;
        let pad_x = cols.saturating_sub(self.w) / 2;
        let pad_y = (rows * 2).saturating_sub(self.h) / 2;
        let mut lines = Vec::with_capacity(rows);
        for row in 0..rows {
            let mut spans = Vec::new();
            let pixel_y = row * 2;
            if pixel_y < pad_y || pixel_y >= pad_y + visible_h {
                spans.push(Span::styled(" ".repeat(cols), Style::new().bg(rgb(BACKGROUND))));
            } else {
                if pad_x > 0 {
                    spans.push(Span::styled(" ".repeat(pad_x), Style::new().bg(rgb(BACKGROUND))));
                }
                let sy = src_y + pixel_y - pad_y;
                for x in 0..visible_w {
                    let top = self.get(src_x + x, sy);
                    let bottom = if sy + 1 < self.h { self.get(src_x + x, sy + 1) } else { BACKGROUND };
                    spans.push(Span::styled("▀", Style::new().fg(rgb(top)).bg(rgb(bottom))));
                }
                let right = cols.saturating_sub(pad_x + visible_w);
                if right > 0 {
                    spans.push(Span::styled(" ".repeat(right), Style::new().bg(rgb(BACKGROUND))));
                }
            }
            lines.push(Line::from(spans));
        }
        lines
    }

    pub fn ppm_bytes(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.w, self.h).into_bytes();
        for pixel in &self.data {
            let (r, g, b) = pixel.unwrap_or(BACKGROUND);
            out.extend_from_slice(&[r, g, b]);
        }
        out
    }
}

fn rgb(c: Rgb) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}
