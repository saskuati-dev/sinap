//! Tema Synthwave: sol listrado, montanhas e uma grade de neon que corre com a música.

use super::stage::{block, inset};
use super::{App, Area, Hit, Icon, Scene, View, rounded};
use crate::core::color::Rgb;
use crate::window::ink::*;
use tiny_skia::PathBuilder;

const PINK: Rgb = [255, 56, 188];
const CYAN: Rgb = [72, 240, 255];
/// Onde o céu encontra a grade.
/// Onde fica o horizonte. Sem letra, ele desce para baixo dos nomes.
fn horizon(all: Area, page: Option<Area>) -> f32 {
    all.h * if page.is_some() { 0.70 } else { 0.84 }
}

impl Scene<'_> {
    /// Céu, sol e o que mais não anda. `power`: o pulso do sol, de 0 a 1.
    pub(super) fn dusk(&mut self, all: Area, page: Option<Area>, f: f32, power: f32) {
        let (w, h) = (all.w, all.h);
        let hz = horizon(all, page);
        let r = (w * 0.25).min(h * 0.36);
        let (sx, sy) = (w * 0.5, hz - r * 0.24);
        let r = r * (1.0 + 0.10 * power);
        self.texture(all, |x, y, _| {
            let mut c;
            if y > hz {
                let f = (y - hz) / (h - hz);
                c = mix(rgb(58, 10, 92), rgb(9, 3, 28), f.powf(0.42));
                // O sol se espalha no chão, logo abaixo dele.
                let near = 1.0 - ((x - sx) / (r * 1.5)).abs();
                c = screen(c, scaled(rgb(255, 60, 160), near.max(0.0) * (1.0 - f).powi(5) * (0.55 + 0.4 * power)));
            } else {
                let f = y / hz;
                c = mix(rgb(8, 4, 30), rgb(44, 12, 92), step(0.0, 0.60, f));
                c = mix(c, rgb(150, 24, 140), step(0.52, 1.0, f));
                c = mix(c, rgb(255, 84, 150), step(0.86, 1.04, f) * 0.75);
                let cell = ((x / 9.0).floor() as i32, (y / 9.0).floor() as i32);
                let s = hash(cell.0, cell.1);
                if s > 0.90 && f < 0.70 {
                    let (px, py) = ((cell.0 as f32 + hash(cell.0, 7)) * 9.0, (cell.1 as f32 + hash(7, cell.1)) * 9.0);
                    let near = 1.0 - (x - px).hypot(y - py) / (0.6 + (s - 0.90) * 9.0);
                    c = screen(c, scaled([0.95, 0.90, 1.0], near.clamp(0.0, 1.0) * (0.9 - f)));
                }
                let d = (x - sx).hypot(y - sy);
                let halo = (-(d / r - 1.0).max(0.0) * (2.6 - 1.0 * power)).exp() * (0.50 + 0.45 * power);
                c = screen(c, scaled(rgb(255, 50, 150), halo));
                // Faixas cada vez mais grossas para baixo.
                let v = (y - sy + r) / (r * 2.0);
                let slit = (v * 12.0).fract() < (v - 0.36).max(0.0) * 1.05;
                let sun = ((r - d) / (1.0 + r * 0.10 * power) + 0.5).clamp(0.0, 1.0) * if slit { 0.0 } else { 1.0 };
                let hot = mix(rgb(255, 138, 150), rgb(255, 44, 150), step(0.0, 0.46, v));
                let hot = mix(hot, rgb(146, 40, 236), step(0.42, 0.86, v));
                c = mix(c, screen(hot, [0.14 * power; 3]), sun);
            }
            // Atrás da letra tudo recua para o violeta, sem moldura e sem borda.
            let veil = page.map_or(0.0, |p| step(p.y - 10.0 * f, p.y + 26.0 * f, y)) * 0.42;
            mix(c, rgb(26, 4, 70), veil)
        });
        for i in -11..=11 {
            let x = w * 0.5 + i as f32 * w * 0.034;
            self.line((x, hz), (w * 0.5 + i as f32 * w * 0.20, h), PINK, 0.34, 0.9 * f);
        }
    }

    /// O sol pulsa com os graves: mistura o cenário calmo com o do auge.
    pub(super) fn flare(&mut self, key: super::stage::StageKey, all: Area, page: Option<Area>, f: f32) {
        let k = ((self.p.sound.bass * 0.55 + self.p.sound.beat * 0.45) * self.p.live * 256.0) as u32;
        if k == 0 {
            return;
        }
        if self.p.blaze.as_ref().is_none_or(|(b, _)| *b != key) {
            let calm = self.pm.clone();
            self.dusk(all, page, f, 1.0);
            let blaze = std::mem::replace(&mut self.pm, calm);
            self.p.blaze = Some((key, blaze));
        }
        let Some((_, blaze)) = &self.p.blaze else { return };
        // Do horizonte para baixo os dois são iguais.
        let end = ((horizon(all, page) * self.scale) as usize * self.pm.width() as usize * 4).min(self.pm.data().len());
        for (d, b) in self.pm.data_mut()[..end].iter_mut().zip(blaze.data()) {
            *d = ((u32::from(*d) * (256 - k) + u32::from(*b) * k) >> 8) as u8;
        }
    }

    /// Cidade de neon no horizonte: é o equalizador, com os graves no meio, e reflete no
    /// chão. Sem som para ouvir, fica só a silhueta.
    pub(super) fn skyline(&mut self, all: Area, page: Option<Area>, f: f32) {
        let hz = horizon(all, page);
        let (live, sound) = (self.p.live, self.p.sound);
        let half = sound.bars.len();
        let one = all.w / (half * 2) as f32;
        let veil = if page.is_some() { 0.66 } else { 0.42 };
        for i in 0..half * 2 {
            let band = if i < half { half - 1 - i } else { i - half };
            let calm = 0.25 + 0.75 * hash(i as i32, 11);
            let tall = calm * 0.10 + live * (sound.bars[band].powf(1.4) * 0.30 - calm * 0.05);
            let tall = (tall * all.h).max(1.5 * f);
            // Do rosa no meio ao ciano nas pontas.
            let k = band as f32 / half as f32;
            let c: Rgb =
                std::array::from_fn(|n| (f32::from(PINK[n]) + (f32::from(CYAN[n]) - f32::from(PINK[n])) * k) as u8);
            let b = Area::new(i as f32 * one + one * 0.12, hz - tall, one * 0.76, tall);
            self.rect(b, [30, 8, 74], 0.94);
            let shine = (0.42 + 0.40 * live) * veil;
            self.pour(rounded(b, 0.0), &down(b.y, hz, &[(0.0, (c, shine)), (1.0, (c, 0.05))]));
            self.rect(Area { h: 1.3 * f, ..b }, c, veil);
            let low = Area { y: hz, h: (tall * 0.75).min(all.h - hz), ..b };
            self.pour(rounded(low, 0.0), &down(hz, hz + low.h, &[(0.0, (c, 0.24 * veil)), (1.0, (c, 0.0))]));
        }
        let beat = sound.beat * live;
        for (h, a) in [(7.0, 0.10), (3.4, 0.22), (1.1, 0.95)] {
            let h = h * f * (1.0 + beat * 0.8);
            self.rect(Area::new(0.0, hz - h / 2.0, all.w, h), [255, 130, 214], (a * (1.0 + beat)).min(1.0) * veil);
        }
    }

    /// As linhas deitadas da grade, que vêm na direção de quem olha.
    pub(super) fn grid(&mut self, app: &App, all: Area, page: Option<Area>, f: f32, dt: f32) {
        let (live, beat) = (self.p.live, self.p.sound.beat * self.p.live);
        self.animate(app, if live > 0.0 { 30 } else { 20 });
        let hz = horizon(all, page);
        let low = all.h - hz;
        if app.playing() {
            // Com som, a estrada quase para entre as batidas e dispara em cada uma.
            let speed = 0.9 + live * (self.p.sound.beat * 3.4 - 0.45);
            self.p.road = (self.p.road + dt * speed).fract();
        }
        let run = self.p.road;
        for i in 0..14 {
            // Linhas mais juntas quanto mais longe.
            let z = i as f32 + 1.0 - run;
            let y = hz + low * 1.15 / z;
            if y >= all.h {
                continue;
            }
            let a = ((1.15 / z).clamp(0.12, 0.9) * (1.0 + beat * 0.9)).min(1.0);
            // Atrás da placa a linha fica mais fraca.
            let (from, to) = page.filter(|p| y > p.y && y < p.y + p.h).map_or((all.w, all.w), |p| (p.x, p.x + p.w));
            for (x0, x1, k) in [(0.0, from, 0.7), (from, to, 0.5), (to, all.w, 0.7)] {
                if x1 > x0 {
                    self.rect(Area::new(x0, y - 1.7 * f, x1 - x0, 3.4 * f), PINK, a * 0.25 * k);
                    self.rect(Area::new(x0, y - 0.5 * f, x1 - x0, 1.0 * f), PINK, a * k);
                }
            }
        }
    }

    pub(super) fn neon(&mut self, app: &App, v: &View, a: Area, size: f32) {
        let f = size / 13.0;
        let high = block(size);
        let mut x = 11.0;
        let art = Area::new(x, 9.0, high, high);
        if self.art(app, high, 2004, |x, y, c| {
            let d = edge(Area::new(0.0, 0.0, 1.0, 1.0), 0.12, x, y);
            (c, (-d * 60.0).clamp(0.0, 1.0))
        }) {
            let pulse = 1.0 + self.p.live * (self.p.sound.beat * 1.8 - 0.2);
            for (w, k) in [(9.0, 0.07), (6.0, 0.12), (3.2, 0.22)] {
                self.trace(rounded(art, high * 0.12), PINK, (k * pulse).min(1.0), w * f.max(0.8));
            }
            self.stamp((art.x + high / 2.0, art.y + high / 2.0), 0.0);
            self.trace(rounded(art, high * 0.12), [255, 190, 236], 0.9, 1.0);
            self.gate(v, art, high * 0.12, [30, 4, 60]);
            x += high + 10.0;
        }
        if let Some(p) = &app.player {
            let k = Self::key(&p.title, size, true);
            let room = Area::new(x - 6.0, 0.0, a.w - x - size * 5.8, a.h);
            if self.width(&k) <= room.w - 8.0 {
                let mut name = std::hash::DefaultHasher::new();
                std::hash::Hash::hash(&p.title, &mut name);
                let key = std::hash::Hasher::finish(&name) ^ size.to_bits() as u64;
                let lit = Area { w: self.width(&k) + 12.0, h: high.min(a.h), ..room };
                // Com o sol pulsando, o fundo daqui muda a cada quadro.
                if self.p.live > 0.0 {
                    self.halo(&k, (x, 9.0), room, PINK, 4.0 * f, 1.3);
                } else {
                    self.keep(key, lit, |s| s.halo(&k, (x, 9.0), room, PINK, 4.0 * f, 1.3));
                }
            }
        }
        self.info(app, v, Area::new(x, 9.0, a.w - x - 11.0, high), size, [[255, 236, 252], CYAN, [214, 186, 246]]);
        let y = 9.0 + high + 7.0 * f;
        if a.h >= y + 4.0 * f {
            let (x0, x1) = (11.0, a.w - 11.0);
            let at = x0 + (x1 - x0) * Self::part(app);
            self.line((x0, y), (x1, y), [120, 70, 180], 0.7, 1.4 * f);
            for (w, k) in [(8.0, 0.14), (4.5, 0.30)] {
                self.line((x0, y), (at, y), PINK, k, w * f);
            }
            self.line((x0, y), (at, y), [255, 196, 240], 1.0, 1.6 * f);
            self.pour(
                PathBuilder::from_circle(at, y, 6.0 * f),
                &glow(at, y, 6.0 * f, &[(0.0, ([255; 3], 1.0)), (0.35, (PINK, 0.7)), (1.0, (PINK, 0.0))]),
            );
            self.hits.push((Area::new(x0, y - 5.0 * f, x1 - x0, 10.0 * f), Hit::Progress));
        }
    }

    /// Botão de tubo de neon: só o contorno do ícone, aceso.
    pub(super) fn tubing(&mut self, v: &View, a: Area, hit: Hit, icon: Icon) {
        let over = v.mouse.is_some_and(|m| a.has(m));
        let c = if over { PINK } else { CYAN };
        let side = (a.h * 0.62).min(a.w * 0.7);
        let at = Area::new(a.x + (a.w - side) / 2.0, a.y + (a.h - side) / 2.0, side, side);
        // Ícone cheio, com a luz dele em volta.
        let (cx, cy, r) = (a.x + a.w / 2.0, a.y + a.h / 2.0, side * 1.25);
        self.pour(PathBuilder::from_circle(cx, cy, r), &glow(cx, cy, r, &[(0.0, (c, 0.42)), (1.0, (c, 0.0))]));
        if let Some(p) = icon.path(at) {
            self.fill(&p, c.map(|v| v.saturating_add(110)));
        }
        self.hits.push((inset(a, -1.0), hit));
    }
}
