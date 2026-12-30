//! Hệ tọa độ 432 x 768; tự co theo màn hình và giữ đúng tỷ lệ.
use macroquad::prelude::*;
use crate::model::{Area, Point};

pub const WIDTH: f32 = 432.0;
pub const HEIGHT: f32 = 768.0;
pub const INK: Color = Color::new(0.15, 0.20, 0.20, 1.0);
pub const PAPER: Color = Color::new(1.0, 0.965, 0.875, 1.0);
pub const CREAM: Color = Color::new(1.0, 0.99, 0.95, 1.0);
pub const GREEN: Color = Color::new(0.10, 0.40, 0.32, 1.0);
pub const MINT: Color = Color::new(0.72, 0.90, 0.78, 1.0);
pub const ORANGE: Color = Color::new(0.98, 0.44, 0.26, 1.0);
pub const YELLOW: Color = Color::new(1.0, 0.80, 0.28, 1.0);
pub const MUTED: Color = Color::new(0.34, 0.43, 0.40, 1.0);
pub const SKY: Color = Color::new(0.79, 0.92, 0.94, 1.0);

pub struct Fonts { pub regular: Font, pub bold: Font }
impl Fonts {
    pub fn load() -> Self {
        Self {
            regular: load_ttf_font_from_bytes(include_bytes!("../assets/fonts/NotoSans-Regular.ttf"))
                .expect("Noto Sans Regular"),
            bold: load_ttf_font_from_bytes(include_bytes!("../assets/fonts/NotoSans-Bold.ttf"))
                .expect("Noto Sans Bold"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct View { scale: f32, origin: Vec2 }
impl View {
    pub fn new() -> Self {
        let s = (screen_width() / WIDTH).min(screen_height() / HEIGHT).max(0.001);
        Self {
            scale: s,
            origin: vec2((screen_width() - WIDTH * s) / 2.0,
                         (screen_height() - HEIGHT * s) / 2.0),
        }
    }
    pub fn world(self, pos: Vec2) -> Point {
        Point::new((pos.x - self.origin.x) / self.scale, (pos.y - self.origin.y) / self.scale)
    }
    fn screen(self, x: f32, y: f32) -> Vec2 { self.origin + vec2(x, y) * self.scale }
}

pub struct Canvas<'a> { pub view: View, pub fonts: &'a Fonts }
impl<'a> Canvas<'a> {
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        let p = self.view.screen(x, y);
        draw_rectangle(p.x, p.y, w * self.view.scale, h * self.view.scale, col);
    }
    pub fn circle(&self, x: f32, y: f32, r: f32, col: Color) {
        let p = self.view.screen(x, y);
        draw_circle(p.x, p.y, r * self.view.scale, col);
    }
    pub fn line(&self, x: f32, y: f32, bx: f32, by: f32, w: f32, col: Color) {
        let p = self.view.screen(x, y);
        let q = self.view.screen(bx, by);
        draw_line(p.x, p.y, q.x, q.y, w * self.view.scale, col);
    }
    pub fn triangle(&self, a: (f32,f32), b: (f32,f32), c: (f32,f32), col: Color) {
        draw_triangle(self.view.screen(a.0,a.1), self.view.screen(b.0,b.1),
                      self.view.screen(c.0,c.1), col);
    }
    pub fn rounded(&self, a: Area, radius: f32, col: Color) {
        let Area {x,y,w,h} = a;
        let r = radius.min(w/2.0).min(h/2.0);
        self.rect(x+r, y, w-2.0*r, h, col);
        self.rect(x, y+r, w, h-2.0*r, col);
        for (cx,cy) in [(x+r,y+r),(x+w-r,y+r),(x+r,y+h-r),(x+w-r,y+h-r)] {
            self.circle(cx,cy,r,col);
        }
    }
    pub fn panel(&self, area: Area, color: Color, radius: f32) {
        self.rounded(Area::new(area.x,area.y+4.0,area.w,area.h), radius, INK);
        self.rounded(area, radius, INK);
        self.rounded(Area::new(area.x+2.0,area.y+2.0,area.w-4.0,area.h-4.0), (radius-2.0).max(0.0), color);
    }
    fn font(&self, bold: bool) -> &Font { if bold { &self.fonts.bold } else { &self.fonts.regular } }
    fn font_size(&self, size: f32) -> u16 { (size * self.view.scale).round().clamp(1.0, 1024.0) as u16 }
    pub fn label(&self, s: &str, x: f32, baseline: f32, size: f32, color: Color, bold: bool) {
        let p = self.view.screen(x, baseline);
        draw_text_ex(s, p.x, p.y, TextParams {
            font: Some(self.font(bold)), font_size: self.font_size(size), color,
            ..Default::default()
        });
    }
    pub fn width(&self, s: &str, size: f32, bold: bool) -> f32 {
        measure_text(s, Some(self.font(bold)), self.font_size(size), 1.0).width / self.view.scale
    }
    pub fn centered(&self, s: &str, cx: f32, baseline: f32, size: f32, color: Color, bold: bool) {
        self.label(s, cx - self.width(s, size, bold)/2.0, baseline, size, color, bold);
    }
    pub fn fit(&self, s: &str, cx: f32, baseline: f32, max_w: f32, size: f32, color: Color, bold: bool) {
        let width = self.width(s,size,bold);
        let size = if width > max_w { size * max_w/width } else { size };
        self.centered(s,cx,baseline,size,color,bold);
    }
    pub fn button(&self, area: Area, text: &str, color: Color, text_color: Color) {
        self.panel(area, color, 15.0);
        self.fit(text,area.x+area.w/2.0,area.y+area.h/2.0+7.0,area.w-20.0,20.0,text_color,true);
    }
}

