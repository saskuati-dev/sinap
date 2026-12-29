//! Ferramentas de desenho que os temas dividem: luz, ruído, degradês e contas por
//! ponto. Cores aqui vão de 0 a 1.

use super::draw::Area;
use crate::core::color::Rgb;
use tiny_skia::{Color, GradientStop, LinearGradient, Paint, Point, RadialGradient, Shader, SpreadMode, Transform};

pub type Light = [f32; 3];

pub fn mix(a: Light, b: Light, t: f32) -> Light {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Soma luz sem estourar, como duas projeções na mesma parede.
pub fn screen(a: Light, b: Light) -> Light {
    std::array::from_fn(|i| 1.0 - (1.0 - a[i]) * (1.0 - b[i].clamp(0.0, 1.0)))
}

pub fn scaled(a: Light, k: f32) -> Light {
    a.map(|v| v * k)
}

pub fn rgb(r: u8, g: u8, b: u8) -> Light {
    [r, g, b].map(|v| f32::from(v) / 255.0)
}

pub fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn hash(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

pub fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (step(0.0, 1.0, x - ix), step(0.0, 1.0, y - iy));
    let at = |dx: i32, dy: i32| hash(ix as i32 + dx, iy as i32 + dy);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let low = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    top + (low - top) * fy
}

/// Ruído com detalhes cada vez menores, de 0 a 1.
pub fn cloudy(mut x: f32, mut y: f32, layers: u32) -> f32 {
    let (mut sum, mut part, mut all) = (0.0, 0.5, 0.0);
    for _ in 0..layers {
        sum += noise(x, y) * part;
        all += part;
        part *= 0.5;
        (x, y) = (x * 1.6 + y * 1.2 + 7.3, y * 1.6 - x * 1.2 + 3.1);
    }
    sum / all
}

/// Distância até a borda de um retângulo redondo; negativa por dentro.
pub fn edge(a: Area, radius: f32, x: f32, y: f32) -> f32 {
    let r = radius.min(a.w / 2.0).min(a.h / 2.0);
    let qx = (x - a.x - a.w / 2.0).abs() - a.w / 2.0 + r;
    let qy = (y - a.y - a.h / 2.0).abs() - a.h / 2.0 + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// Imagem pequena e suave, lida em qualquer ponto.
pub struct Soft {
    pub w: usize,
    pub h: usize,
    pub dots: Vec<Light>,
}

impl Soft {
    pub fn at(&self, u: f32, v: f32) -> Light {
        let x = (u * self.w as f32 - 0.5).clamp(0.0, self.w as f32 - 1.001);
        let y = (v * self.h as f32 - 0.5).clamp(0.0, self.h as f32 - 1.001);
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let i = iy * self.w + ix;
        mix(mix(self.dots[i], self.dots[i + 1], fx), mix(self.dots[i + self.w], self.dots[i + self.w + 1], fx), fy)
    }
}

/// Preenche linhas de `wide` elementos, divididas entre os núcleos.
pub fn rows<T: Send>(data: &mut [T], wide: usize, line: impl Fn(usize, &mut [T]) + Sync) {
    let cores = std::thread::available_parallelism().map_or(1, usize::from).min(8);
    let part = (data.len() / wide).div_ceil(cores).max(1);
    std::thread::scope(|s| {
        for (i, block) in data.chunks_mut(part * wide).enumerate() {
            let line = &line;
            s.spawn(move || block.chunks_mut(wide).enumerate().for_each(|(y, row)| line(i * part + y, row)));
        }
    });
}

pub fn put(px: &mut [u8], c: Light) {
    for (d, v) in px.iter_mut().zip(c) {
        *d = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    px[3] = 255;
}

pub fn take(px: &[u8]) -> Light {
    std::array::from_fn(|i| f32::from(px[i]) / 255.0)
}

pub fn color((c, a): (Rgb, f32)) -> Color {
    Color::from_rgba8(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn paint(shader: Option<Shader<'static>>) -> Paint<'static> {
    Paint { shader: shader.unwrap_or(Shader::SolidColor(Color::TRANSPARENT)), anti_alias: true, ..Default::default() }
}

pub fn stops(list: &[(f32, (Rgb, f32))]) -> Vec<GradientStop> {
    list.iter().map(|(at, c)| GradientStop::new(*at, color(*c))).collect()
}

/// Degradê vertical entre `from` e `to`.
pub fn down(from: f32, to: f32, list: &[(f32, (Rgb, f32))]) -> Paint<'static> {
    let (a, b) = (Point::from_xy(0.0, from), Point::from_xy(0.0, to.max(from + 0.1)));
    paint(LinearGradient::new(a, b, stops(list), SpreadMode::Pad, Transform::identity()))
}

/// Luz redonda que some na distância `r`.
pub fn glow(x: f32, y: f32, r: f32, list: &[(f32, (Rgb, f32))]) -> Paint<'static> {
    let p = Point::from_xy(x, y);
    paint(RadialGradient::new(p, 0.0, p, r.max(0.1), stops(list), SpreadMode::Pad, Transform::identity()))
}

pub fn grown(a: Area, by: f32) -> Area {
    Area::new(a.x - by, a.y - by, a.w + by * 2.0, a.h + by * 2.0)
}
