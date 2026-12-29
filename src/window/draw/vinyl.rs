//! Tema Vinil: a capa é o encarte e o disco sai de trás dela enquanto a música toca,
//! sobre um fundo com as cores da própria capa.

use super::stage::{block, inset};
use super::{App, Area, Hit, Icon, Scene, View, approach, rounded};
use crate::core::color::Rgb;
use crate::window::ink::*;
use tiny_skia::PathBuilder;

const CREAM: Rgb = [255, 248, 236];
/// Raio do disco e quanto ele sai, em partes do encarte.
const DISC: f32 = 0.47;
const OUT: f32 = 0.56;

pub fn head(size: f32, all: Area) -> f32 {
    (all.h * 0.34).min(all.w * 0.30).max(8.0 + block(size) + 14.0 * size / 13.0)
}

/// Brilho de um disco visto de cima, num ponto a `(dx, dy)` do centro, com raio 1.
/// `shift` balança o reflexo, como num prato que nunca é perfeitamente plano.
fn grooves(dx: f32, dy: f32, r: f32, shift: f32) -> (f32, f32) {
    let d = dx.hypot(dy).max(0.001);
    let (sin, cos) = (0.95 + shift).sin_cos();
    let along = ((dx * cos + dy * sin) / d).abs();
    let across = ((dx * sin - dy * cos) / d).abs();
    let fine = (d * r * 2.9).sin() * 0.5 + 0.5;
    let gap = [0.52, 0.66, 0.79, 0.90].iter().any(|g| (d - g).abs() < 0.007);
    let shine = along.powi(18) * 0.50 + across.powi(40) * 0.22;
    let shine = shine * (0.62 + 0.38 * fine) * if gap { 0.35 } else { 1.0 };
    (0.040 + 0.022 * fine, shine * step(1.0, 0.94, d))
}

impl Scene<'_> {
    /// Fundo com as cores da capa, escuras, e um disco enorme quase apagado no canto.
    pub(super) fn mood(&mut self, app: &App, all: Area, f: f32) {
        const N: usize = 16;
        let tint = app.accent;
        let mut soft = vec![scaled(rgb(tint[0], tint[1], tint[2]), 0.5); N * N];
        if let Some(img) = &app.cover {
            use image::imageops;
            let small = imageops::blur(&imageops::resize(img, N as u32, N as u32, imageops::FilterType::Triangle), 2.6);
            soft.iter_mut().zip(small.pixels()).for_each(|(d, p)| *d = rgb(p[0], p[1], p[2]));
        }
        let light = |c: Light| c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11;
        let mean = soft.iter().map(|c| light(*c)).sum::<f32>() / soft.len() as f32;
        // Capa clara ou escura, o fundo fica igualmente escuro; e um pouco mais colorido.
        let power = (0.28 / (mean + 0.05)).clamp(0.3, 1.8);
        for c in &mut soft {
            let l = light(*c);
            *c = c.map(|v| ((l + (v - l) * 1.7) * power).clamp(0.0, 0.44));
        }
        let at = |u: f32, v: f32| {
            let (x, y) = (u.clamp(0.0, 0.999) * (N - 1) as f32, v.clamp(0.0, 0.999) * (N - 1) as f32);
            let (i, j) = (x as usize, y as usize);
            let (a, b) = (step(0.0, 1.0, x.fract()), step(0.0, 1.0, y.fract()));
            let row = |j: usize| mix(soft[j * N + i], soft[j * N + i + 1], a);
            mix(row(j), row(j + 1), b)
        };
        let (cx, cy, r) = (all.w * 0.84, all.h * 1.04, (all.h * 0.92).max(all.w * 0.40));
        self.texture(all, |x, y, _| {
            let (u, v) = (x / all.w, y / all.h);
            let mut c = scaled(at(u, v), 1.12 - v * 0.55);
            let (dx, dy) = ((x - cx) / r, (y - cy) / r);
            let d = dx.hypot(dy);
            if d < 1.0 {
                let (_, shine) = grooves(dx, dy, r / f, 0.0);
                let label = step(0.36, 0.35, d);
                let ring = 0.80 + 0.05 * (d * r / f * 1.3).sin() + label * 0.24;
                c = mix(c, screen(scaled(c, ring), [shine * 0.13 * (1.0 - label); 3]), ((1.0 - d) * r).min(1.0));
            }
            // Grão fino, para o degradê não formar faixas.
            let grain = hash((x * 2.0) as i32, (y * 2.0) as i32) * 0.016 - 0.008;
            let rim = (1.0 - (edge(all, 12.0, x, y) + 1.0).abs()).clamp(0.0, 1.0) * (1.0 - v) * 0.13;
            c.map(|k| (k + grain + rim).max(0.0))
        });
    }

    pub(super) fn turntable(&mut self, app: &App, v: &View, a: Area, size: f32, dt: f32) {
        let f = size / 13.0;
        let accent = app.accent;
        let side = (a.h - 9.0 - 9.0 * f).max(12.0);
        let art = Area::new(10.0, 8.0, side, side);
        let goal = if app.playing() { 1.0 } else { 0.16 };
        self.p.slide = approach(self.p.slide, goal, dt * 5.0, 0.004);
        if self.p.slide != goal {
            self.again = super::Again::Now;
        }
        self.animate(app, 24);

        let r = side * DISC;
        let (cx, cy) = (art.x + side * (0.5 + OUT * self.p.slide), art.y + side / 2.0);
        if app.playing() {
            self.p.spin[0] = (self.p.spin[0] + dt * 1.9) % std::f32::consts::TAU;
        }
        let turn = self.p.spin[0];
        self.pour(
            PathBuilder::from_circle(cx, cy + 2.0 * f, r * 1.16),
            &glow(cx, cy + 2.0 * f, r * 1.16, &[(0.80, ([0; 3], 0.55)), (1.0, ([0; 3], 0.0))]),
        );
        let seen = Area::new(cx - r - 1.0, cy - r - 1.0, r * 2.0 + 2.0, r * 2.0 + 2.0);
        let seen = if app.cover.is_some() {
            Area { x: seen.x.max(art.x + side - 2.0), w: seen.x + seen.w - seen.x.max(art.x + side - 2.0), ..seen }
        } else {
            seen
        };
        let own = rgb(accent[0], accent[1], accent[2]);
        let (sin, cos) = turn.sin_cos();
        let shift = turn.sin() * 0.07;
        self.texture(seen, |x, y, was| {
            let (dx, dy) = ((x - cx) / r, (y - cy) / r);
            let d = dx.hypot(dy);
            let cover = ((1.0 - d) * r + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                return was;
            }
            let (base, shine) = grooves(dx, dy, r / f, shift);
            let mut c = screen([base; 3], scaled(mix([1.0; 3], own, 0.35), shine));
            c = screen(c, [(1.0 - ((d - 0.975) * r).abs()).max(0.0) * 0.22; 3]);
            // Selo na cor da capa, com marcas que mostram o giro.
            let label = ((0.40 - d) * r + 0.5).clamp(0.0, 1.0);
            if label > 0.0 {
                let (lx, ly) = (dx * cos + dy * sin, dy * cos - dx * sin);
                let half = if ly > 0.0 { 0.80 } else { 0.94 };
                let mark = (lx.abs() < 0.17 && (ly.abs() - 0.21).abs() < 0.028) || (d - 0.33).abs() < 0.010;
                let paper = scaled(own, if mark { 0.42 } else { half });
                c = mix(c, paper, label);
                c = mix(c, [0.03; 3], ((0.055 - d) * r + 0.5).clamp(0.0, 1.0));
            }
            mix(was, c, cover)
        });

        let round = 0.045;
        if self.art(app, side, 2001, |x, y, c| {
            let d = edge(Area::new(0.0, 0.0, 1.0, 1.0), round, x, y);
            // Um fio de luz no alto e a dobra do papelão do lado da abertura.
            let lit = (1.0 - y * 60.0).max(0.0) * 0.25;
            let fold = step(0.955, 0.985, x) * 0.28;
            (scaled(screen(c, [lit; 3]), 1.0 - fold), (0.5 - d * side * 1.0).clamp(0.0, 1.0))
        }) {
            self.drop(art, side * round, 0.34, 5);
            self.stamp((art.x + side / 2.0, art.y + side / 2.0), 0.0);
            self.gate(v, art, side * round, [12, 8, 8]);
        } else {
            self.hits.push((art, Hit::Full));
        }

        let x = art.x + side * (0.5 + OUT + DISC) + 9.0 * f.max(0.8);
        let right = Area::new(x, 6.0, a.w - x - 10.0, side + 4.0);
        self.info(app, v, right, size, [CREAM, accent, [190, 180, 170]]);
        let y = a.h - 5.5 * f;
        if a.h > side + 9.0 + 5.0 * f {
            let (x0, x1) = (art.x, a.w - 10.0);
            let at = x0 + (x1 - x0) * Self::part(app);
            self.line((x0, y), (x1, y), CREAM, 0.16, 1.8 * f);
            self.line((x0, y), (at, y), accent, 1.0, 1.8 * f);
            self.pour(
                PathBuilder::from_circle(at, y, 3.2 * f),
                &down(0.0, 1.0, &[(0.0, (CREAM, 1.0)), (1.0, (CREAM, 1.0))]),
            );
            self.hits.push((Area::new(x0, y - 5.0 * f, x1 - x0, 9.0 * f), Hit::Progress));
        }
    }

    /// Tocar e pausar num círculo cheio; os outros, só o ícone.
    pub(super) fn solid(&mut self, v: &View, a: Area, hit: Hit, icon: Icon, accent: Rgb, ink: Rgb) {
        let over = v.mouse.is_some_and(|m| a.has(m));
        let r = a.w.min(a.h) / 2.0;
        let (cx, cy) = (a.x + a.w / 2.0, a.y + a.h / 2.0);
        let main = hit == Hit::Toggle;
        let light = u32::from(accent[0]) * 3 + u32::from(accent[1]) * 6 + u32::from(accent[2]);
        let inside = if light > 1250 { [20, 14, 14] } else { CREAM };
        if main {
            let c = if over { ink } else { accent };
            self.pour(PathBuilder::from_circle(cx, cy, r), &down(0.0, 1.0, &[(0.0, (c, 1.0)), (1.0, (c, 1.0))]));
        }
        let side = r * if main { 1.02 } else { 1.12 };
        if let Some(p) = icon.path(Area::new(cx - side / 2.0, cy - side / 2.0, side, side)) {
            self.fill(
                &p,
                if main {
                    inside
                } else if over {
                    accent
                } else {
                    ink
                },
            );
        }
        self.hits.push((inset(a, -1.0), hit));
    }

    /// Placa macia sob os ajustes, sem borda.
    pub(super) fn plate(&mut self, a: Area) {
        self.pour(rounded(a, 7.0), &down(0.0, 1.0, &[(0.0, ([0; 3], 0.30)), (1.0, ([0; 3], 0.30))]));
    }
}
