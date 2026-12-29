//! Tema Player clássico: metal escuro, visor preto e letra verde, como os tocadores
//! de MP3 do começo dos anos 2000.

use super::retro::{CLOSE, GROW, NEXT, PAUSE, PLAY, PREVIOUS, Relief, TUNE, dot};
use super::stage::{inset, small};
use super::{App, Area, Hit, Scene, View};
use crate::core::color::Rgb;
use crate::window::ink::*;

const GOLD: Rgb = [214, 192, 124];
const GREEN: Rgb = [0, 232, 0];
const WELL: Relief = [([18, 18, 28], [104, 106, 134]), ([0; 3], [54, 56, 76])];
const CASE: Relief = [([132, 134, 164], [12, 12, 20]), ([78, 80, 106], [26, 26, 38])];
const KEY: Relief = [([240, 242, 250], [40, 42, 54]), ([196, 200, 214], [104, 108, 124])];

/// Segmentos acesos em cada algarismo, na ordem A B C D E F G.
const DIGITS: [u8; 10] =
    [0b1111110, 0b0110000, 0b1101101, 0b1111001, 0b0110011, 0b1011011, 0b1011111, 0b1110000, 0b1111111, 0b1111011];

pub fn head(size: f32) -> f32 {
    88.0 * dot(size)
}

impl Scene<'_> {
    /// Gabinete e o poço da lista de versos.
    pub(super) fn metal(&mut self, all: Area, page: Option<Area>, size: f32) {
        let u = dot(size);
        self.texture(all, |x, y, _| {
            let f = y / all.h;
            // Escovado na horizontal.
            let brush = noise(x * 0.035, y * 1.7) * 0.6 + noise(x * 0.16 + 9.0, y * 2.3) * 0.4;
            scaled(mix(rgb(72, 74, 98), rgb(38, 39, 56), f.powf(0.7)), 0.86 + brush * 0.28)
        });
        self.relief(all, CASE, u);
        if let Some(a) = page {
            self.block(a, [0; 3]);
            self.relief(a, WELL, u);
        }
    }

    /// Faixa do alto: filetes dourados, o nome e os botões da janela.
    pub(super) fn strip(&mut self, _app: &App, v: &View, all: Area, size: f32) {
        let u = dot(size);
        let (y, h) = (3.0 * u, 15.0 * u);
        let k = Self::key("VERSO", small(size), true);
        let w = self.width(&k);
        let mid = (all.w / 2.0).round();
        let buttons = all.w - 48.0 * u;
        for (from, to) in [(7.0 * u, mid - w / 2.0 - 8.0 * u), (mid + w / 2.0 + 8.0 * u, buttons - 4.0 * u)] {
            for i in [4.0, 8.0] {
                self.block(Area::new(from, y + i * u, to - from, u), GOLD);
                self.block(Area::new(from, y + (i + 1.0) * u, to - from, u), [86, 74, 46]);
            }
        }
        let ty = y + ((h - self.height(&k)) / 2.0).round();
        self.write(&k, ((mid - w / 2.0).round(), ty), all, (0.0, 0.0), |_| [236, 236, 246]);
        for (i, (hit, rows)) in [(Hit::Settings, TUNE), (Hit::Full, GROW), (Hit::Quit, CLOSE)].into_iter().enumerate() {
            let a = Area::new(buttons + i as f32 * 14.0 * u, y + u, 13.0 * u, 12.0 * u);
            let over = v.mouse.is_some_and(|m| a.has(m));
            self.pixels_in(rows, a, if over { [255; 3] } else { GOLD }, u);
            self.hits.push((a, hit));
        }
    }

    pub(super) fn deck(&mut self, app: &App, v: &View, a: Area, size: f32) {
        let Some(p) = &app.player else { return };
        let u = dot(size);
        // Sem altura para tudo, a faixa do alto some primeiro.
        let whole = a.h >= 84.0 * u;
        if whole {
            self.strip(app, v, a, size);
        }
        let (h, y) = (44.0 * u, if whole { 19.0 * u } else { 4.0 * u });
        let mut x = 7.0 * u;
        let end = a.w - 7.0 * u;
        if a.w >= 260.0 * u && app.cover.is_some() {
            let frame = Area::new(x, y, h, h);
            let art = inset(frame, 2.0 * u);
            if self.art(app, art.w, 2000, |_, _, c| (c, 1.0)) {
                self.stamp((art.x + art.w / 2.0, art.y + art.h / 2.0), 0.0);
                self.relief(frame, WELL, u);
                self.gate(v, art, 0.0, [0; 3]);
                x += h + 4.0 * u;
            }
        }

        // Visor: tempo em algarismos de segmento e o analisador.
        let screen = Area::new(x, y, 88.0 * u, h);
        self.block(screen, [0; 3]);
        self.relief(screen, WELL, u);
        self.pixels(if p.playing { PLAY } else { PAUSE }, (screen.x + 5.0 * u, screen.y + 8.0 * u), GREEN, u);
        self.seconds(app.position(), screen.x + screen.w - 5.0 * u, screen.y + 5.0 * u, u);
        self.bars(app, Area::new(screen.x + 5.0 * u, screen.y + 22.0 * u, 78.0 * u, h - 27.0 * u), u);
        x += screen.w + 4.0 * u;

        // Letreiro que corre enquanto toca.
        let sign = Area::new(x, y, end - x, 18.0 * u);
        self.block(sign, [0; 3]);
        self.relief(sign, WELL, u);
        let len = app.length().map_or(String::new(), |l| format!(" ({})", super::clock(l)));
        let name = if p.artist.is_empty() { p.title.clone() } else { format!("{} - {}", p.artist, p.title) };
        let k = Self::key(&format!("{name}{len}  ***  "), small(size), false);
        let (w, room) = (self.width(&k), inset(sign, 3.0 * u));
        let ty = sign.y + ((sign.h - self.height(&k)) / 2.0).round();
        let run = if w > room.w + 24.0 * u { ((app.position() as f32 * 12.0).floor() * 2.0 * u) % w } else { 0.0 };
        self.write(&k, (room.x - run, ty), room, (0.0, 0.0), |_| GREEN);
        if run > 0.0 {
            self.write(&k, (room.x - run + w, ty), room, (0.0, 0.0), |_| GREEN);
        }

        let toggle = if p.playing { PAUSE } else { PLAY };
        let (bw, by, bh) = (23.0 * u, y + 23.0 * u, 20.0 * u);
        for (i, (hit, rows)) in
            [(Hit::Previous, PREVIOUS), (Hit::Toggle, toggle), (Hit::Next, NEXT)].into_iter().enumerate()
        {
            let b = Area::new(x + i as f32 * bw, by, bw - u, bh);
            let over = v.mouse.is_some_and(|m| b.has(m));
            self.texture(b, |_, y, _| {
                let f = (y - b.y) / b.h;
                scaled(mix(rgb(222, 224, 234), rgb(134, 138, 156), f), if over { 1.12 } else { 1.0 })
            });
            self.relief(b, KEY, u);
            self.pixels_in(rows, b, [24, 24, 36], u);
            self.hits.push((b, hit));
        }
        let left = x + bw * 3.0 + 4.0 * u;
        if end - left > 46.0 * u {
            self.tag(app, v, end, (by, bh), small(size), end - left - 36.0 * u, [150, 214, 150]);
        }

        // Linha do tempo com cursor dourado.
        let y = y + h + if whole { 5.0 } else { 4.0 } * u;
        if a.h >= y + 14.0 * u {
            let rail = Area::new(7.0 * u, y, a.w - 14.0 * u, 11.0 * u);
            let groove = Area { y: rail.y + 3.0 * u, h: 5.0 * u, ..rail };
            self.block(groove, [8, 8, 14]);
            self.relief(groove, WELL, u);
            let w = 28.0 * u;
            let thumb = Area { x: (rail.x + (rail.w - w) * Self::part(app)).round(), w, ..rail };
            self.texture(thumb, |_, y, _| mix(rgb(250, 232, 170), rgb(142, 112, 52), (y - thumb.y) / thumb.h));
            self.relief(thumb, [([255, 248, 214], [48, 36, 14]), ([226, 204, 138], [112, 86, 38])], u);
            for i in 0..3 {
                let x = thumb.x + (10.0 + i as f32 * 3.0) * u;
                self.block(Area::new(x, thumb.y + 3.0 * u, u, 5.0 * u), [84, 62, 24]);
            }
            self.hits.push((rail, Hit::Progress));
        }
    }

    /// m:ss alinhado à direita, com os segmentos apagados aparecendo ao fundo.
    fn seconds(&mut self, at: f64, right: f32, y: f32, u: f32) {
        let s = at.max(0.0) as u32;
        let (m, s) = ((s / 60).min(99), s % 60);
        let mut x = right;
        for (i, d) in [Some(s % 10), Some(s / 10), None, Some(m % 10), Some(m / 10)].into_iter().enumerate() {
            let Some(d) = d else {
                x -= 4.0 * u;
                for y in [y + 4.0 * u, y + 8.0 * u] {
                    self.block(Area::new(x, y, 2.0 * u, 2.0 * u), GREEN);
                }
                continue;
            };
            x -= 11.0 * u;
            let on = if i == 4 && m < 10 { 0 } else { DIGITS[d as usize] };
            let bits = [
                (1.0, 0.0, 7.0, 2.0),
                (7.0, 1.0, 2.0, 5.0),
                (7.0, 7.0, 2.0, 5.0),
                (1.0, 11.0, 7.0, 2.0),
                (0.0, 7.0, 2.0, 5.0),
                (0.0, 1.0, 2.0, 5.0),
                (1.0, 5.5, 7.0, 2.0),
            ];
            for (j, (dx, dy, w, h)) in bits.into_iter().enumerate() {
                let c = if on >> (6 - j) & 1 == 1 { GREEN } else { [0, 44, 0] };
                self.block(Area::new(x + dx * u, y + dy * u, w * u, h * u), c);
            }
        }
    }

    /// Analisador: mostra o som que toca ou, sem poder ouvir, barras que acompanham o tempo.
    fn bars(&mut self, app: &App, a: Area, u: f32) {
        let (live, sound) = (self.p.live, self.p.sound);
        self.animate(app, if live > 0.0 { 25 } else { 12 });
        let time = app.position() as f32;
        let level = |i: i32, t: f32| {
            let beat = (1.0 - (t * 2.05).fract()).powi(2);
            let shape = 1.0 - (i as f32 / 26.0);
            let v =
                noise(i as f32 * 0.9, t * 7.0) * 0.75 + beat * 0.45 * noise(i as f32 * 0.35 + 40.0, (t * 2.05).floor());
            (v * (0.55 + 0.6 * shape)).clamp(0.05, 1.0)
        };
        let steps = (a.h / u) as i32;
        for i in 0..(a.w / (4.0 * u)) as i32 {
            let x = a.x + i as f32 * 4.0 * u;
            let band = (i as usize).min(sound.bars.len() - 1);
            let blend = |made: f32, real: f32| made + (real - made) * live;
            let now = (blend(level(i, time), sound.bars[band]) * steps as f32).round() as i32;
            for j in 0..now {
                let f = j as f32 / steps as f32;
                let c = mix(
                    mix(rgb(20, 190, 20), rgb(236, 214, 32), step(0.2, 0.6, f)),
                    rgb(238, 48, 24),
                    step(0.6, 0.95, f),
                );
                self.block(Area::new(x, a.y + a.h - (j + 1) as f32 * u, 3.0 * u, u), c.map(|v| (v * 255.0) as u8));
            }
            // O pico cai devagar.
            let peak = (0..8).map(|k| level(i, time - k as f32 * 0.09) - k as f32 * 0.05).fold(0.0, f32::max);
            let peak = blend(peak, sound.peaks[band]);
            let y = a.y + a.h - ((peak * steps as f32) as i32 + 1) as f32 * u;
            self.block(Area::new(x, y.max(a.y), 3.0 * u, u), [176, 178, 190]);
        }
    }
}
