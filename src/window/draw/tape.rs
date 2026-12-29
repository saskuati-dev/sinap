//! Tema Fita cassete: a fita passa de um carretel para o outro com a música, e a
//! letra vem escrita à mão no encarte.

use super::stage::{inset, small};
use super::{App, Area, Hit, Icon, Key, Scene, View, clock, rounded};
use crate::core::color::Rgb;
use crate::window::ink::*;
use tiny_skia::PathBuilder;

/// Etiqueta colada na fita e, dentro dela, a faixa da janela e dos botões.
fn sticker(a: Area, f: f32) -> (Area, Area) {
    let label = Area::new(14.0 * f, 9.0 * f, a.w - 28.0 * f, a.h - 20.0 * f);
    let band = (label.h - 34.0 * f).max(24.0 * f);
    (label, Area::new(label.x, label.y + label.h - band, label.w, band))
}

fn window(band: Area, f: f32) -> Area {
    let w = (band.w * 0.40).min(band.h * 4.0);
    Area::new(band.x + (band.w - w) / 2.0, band.y + 1.5 * f, w, band.h - 6.0 * f)
}

/// Cores da fita clara e da escura; o plástico e a mesa vêm da capa.
struct Look {
    label: [Rgb; 2],
    paper: Rgb,
    title: Rgb,
    other: Rgb,
}

const LIGHT: Look = Look {
    label: [[255, 252, 244], [238, 232, 220]],
    paper: [255, 253, 247],
    title: [26, 30, 54],
    other: [112, 112, 134],
};
const DARK: Look =
    Look { label: [[52, 50, 58], [36, 34, 41]], paper: [29, 27, 33], title: [252, 244, 228], other: [168, 160, 162] };

/// Voltas da fita, em radianos por segundo, num rolo do tamanho do miolo.
const SPEED: f32 = 4.5;

impl Scene<'_> {
    fn look(&self) -> &'static Look {
        if self.tema == super::Tema::FitaEscura { &DARK } else { &LIGHT }
    }

    /// Mesa, carcaça da fita com a etiqueta, e o encarte.
    pub(super) fn desk(&mut self, app: &App, all: Area, head: f32, page: Option<Area>, f: f32) {
        let look = self.look();
        let dark = self.tema == super::Tema::FitaEscura;
        let of = |c: Rgb| rgb(c[0], c[1], c[2]);
        let own = of(app.accent);
        let (high, low) = if dark {
            (mix(scaled(own, 0.20), [0.05; 3], 0.45), mix(scaled(own, 0.08), [0.02; 3], 0.5))
        } else {
            (mix(own, [0.97, 0.95, 0.92], 0.66), mix(own, [0.80, 0.77, 0.75], 0.46))
        };
        self.texture(all, |x, y, _| {
            let grain = hash((x * 2.0) as i32, (y * 2.0) as i32) * 0.014 - 0.007;
            mix(high, low, step(0.0, 1.0, (y / all.h * 0.8 + x / all.w * 0.2).min(1.0))).map(|v| v + grain)
        });
        if head > 0.0 {
            // Plástico na cor da capa, com luz no alto e a borda arredondada.
            let a = Area::new(5.0, 4.0, all.w - 10.0, head - 5.0);
            let r = 7.0 * f;
            let (top, base) = if dark {
                (mix(scaled(own, 0.42), [0.12; 3], 0.45), mix(scaled(own, 0.20), [0.05; 3], 0.45))
            } else {
                (mix(own, [1.0; 3], 0.10), scaled(own, 0.62))
            };
            self.drop(a, r, if dark { 0.42 } else { 0.24 }, 6);
            self.pour(rounded(a, r), &down(0.0, 1.0, &[(0.0, ([90; 3], 1.0)), (1.0, ([90; 3], 1.0))]));
            self.texture(a, |x, y, was| {
                let d = edge(a, r, x, y);
                if d > 0.5 {
                    return was;
                }
                let v = (y - a.y) / a.h;
                let c = mix(top, base, step(0.0, 1.0, v));
                let rim = (1.0 - (d + 1.2).abs()).clamp(0.0, 1.0) * (0.55 - 0.45 * v);
                let sweep = step(0.16, 0.0, ((x - a.x) / a.w - 0.80 - v * 0.12).abs()) * 0.07;
                mix(was, screen(c, [rim + sweep; 3]), (0.5 - d).clamp(0.0, 1.0))
            });
            let ink = |c: Light, k: f32| -> Rgb { c.map(|v| (v * k * 255.0).clamp(0.0, 255.0) as u8) };
            for (x, y) in [(6.0, 6.0), (a.w - 6.0 * f, 6.0), (6.0, a.h - 5.5 * f), (a.w - 6.0 * f, a.h - 5.5 * f)] {
                let at = |v: f32| if v == 6.0 { 6.0 * f } else { v };
                let (x, y, r) = (a.x + at(x), a.y + at(y), 2.4 * f);
                self.pour(
                    PathBuilder::from_circle(x, y, r),
                    &down(y - r, y + r, &[(0.0, (ink(base, 0.45), 1.0)), (1.0, (ink(top, 1.0), 1.0))]),
                );
                self.line((x - r * 0.5, y), (x + r * 0.5, y), ink(base, 0.35), 1.0, 0.8 * f);
            }
            // Base em trapézio, um degrau acima do plástico.
            let (label, band) = sticker(Area { h: head, ..all }, f);
            let (y0, y1) = (label.y + label.h + 2.5 * f, a.y + a.h);
            let mut p = PathBuilder::new();
            p.move_to(all.w * 0.22, y1);
            p.line_to(all.w * 0.245, y0);
            p.line_to(all.w * 0.755, y0);
            p.line_to(all.w * 0.78, y1);
            p.close();
            self.pour(p.finish(), &down(y0, y1, &[(0.0, (ink(top, 0.92), 1.0)), (1.0, (ink(base, 0.92), 1.0))]));
            for x in [0.32, 0.41, 0.59, 0.68] {
                let c = ink(base, 0.30);
                self.pour(
                    PathBuilder::from_circle(all.w * x, (y0 + y1) / 2.0, 1.9 * f),
                    &down(0.0, 1.0, &[(0.0, (c, 1.0)), (1.0, (c, 1.0))]),
                );
            }
            self.pour(
                rounded(label, 4.0 * f),
                &down(label.y, label.y + label.h, &[(0.0, (look.label[0], 1.0)), (1.0, (look.label[1], 1.0))]),
            );
            // Três filetes que atravessam a etiqueta por trás da janela.
            let hole = window(band, f);
            let warm = mix(own, rgb(255, 120, 60), 0.55);
            for (i, c) in [own, warm, scaled(own, 0.55)].into_iter().enumerate() {
                let y = hole.y + hole.h / 2.0 + (i as f32 - 1.0) * 4.6 * f - 1.3 * f;
                self.rect(Area::new(label.x, y, label.w, 2.6 * f), ink(c, 1.0), if dark { 0.75 } else { 0.90 });
            }
            self.pour(
                rounded(inset(hole, -1.6 * f), 7.0 * f),
                &down(hole.y, hole.y + hole.h, &[(0.0, ([20, 20, 24], 1.0)), (1.0, ([88, 88, 98], 1.0))]),
            );
        }
        if let Some(a) = page {
            self.drop(a, 7.0, if dark { 0.30 } else { 0.14 }, 6);
            let paper = of(look.paper);
            self.pour(rounded(a, 7.0), &down(0.0, 1.0, &[(0.0, (look.paper, 1.0)), (1.0, (look.paper, 1.0))]));
            self.texture(inset(a, 1.0), |x, y, was| {
                if edge(a, 7.0, x, y) > -1.0 {
                    return was;
                }
                scaled(paper, 1.0 - noise(x * 1.1, y * 1.1) * 0.025)
            });
        }
    }

    pub(super) fn cassette(&mut self, app: &App, v: &View, a: Area, size: f32, dt: f32) {
        let Some(p) = &app.player else { return };
        let look = self.look();
        let dark = self.tema == super::Tema::FitaEscura;
        // No papel claro, a cor da capa precisa escurecer para se ler.
        let pen: Rgb = if dark { app.accent } else { app.accent.map(|v| (f32::from(v) * 0.56) as u8) };
        let f = size / 13.0;
        let small = small(size);
        let (label, band) = sticker(a, f);
        let part = Self::part(app);

        // Capa como um adesivo na etiqueta.
        let top = band.y - label.y;
        let mut x = label.x + 4.0 * f;
        let side = (top - 5.0 * f).max(8.0);
        let photo = Area::new(x, label.y + 3.0 * f, side, side);
        if self.art(app, side, 2003, |x, y, c| {
            let d = edge(Area::new(0.0, 0.0, 1.0, 1.0), 0.10, x, y);
            (c, (0.5 - d * 28.0).clamp(0.0, 1.0))
        }) {
            self.stamp((photo.x + side / 2.0, photo.y + side / 2.0), 0.0);
            self.gate(v, photo, side * 0.10, [20, 24, 40]);
            x += side + 6.0 * f;
        }
        let end = label.x + label.w - 6.0 * f;
        let (big_h, small_h) = ((size * 1.32).round(), (small * 1.32).round());
        let y = label.y + ((top - big_h - small_h) / 2.0).max(0.0);
        self.label(v, &p.title, size * 1.06, false, Area::new(x, y, end - x, big_h + 2.0), look.title);
        let y = y + big_h;
        let left = self.tag(app, v, end, (y, small_h), small, (end - x) * 0.4, look.other);
        let who = if p.album.is_empty() { p.artist.clone() } else { format!("{} · {}", p.artist, p.album) };
        self.label(v, &who, small, false, Area::new(x, y, left - x - 6.0, small_h + 2.0), pen);

        let hole = window(band, f);
        // Os rolos têm o próprio ritmo de quadros, mesmo com a letra a 60.
        self.animate(app, 24);
        let sizes = Self::rolls(hole, part);
        if app.playing() {
            self.p.wait += dt;
            if self.p.wait >= 0.030 {
                for (angle, r) in self.p.spin.iter_mut().zip(sizes) {
                    // A fita corre sempre igual; o rolo mais vazio gira mais depressa.
                    *angle = (*angle + self.p.wait * SPEED * sizes[2] / r) % std::f32::consts::TAU;
                }
                self.p.wait = 0.0;
                self.p.steps += 1;
            }
        }
        let place = (part * 4000.0) as u64;
        let key = self.p.steps << 16 | place << 1 | u64::from(app.length().is_some());
        self.keep(key, hole, |s| s.reels(hole, part, f));
        self.hits.push((hole, Hit::Progress));

        // Tempo de um lado, teclas do outro.
        let now = clock(app.position());
        let time = app.length().map_or(now.clone(), |len| format!("{now} / {}", clock(len)));
        let mut k = Self::key(&time, small, false);
        if self.width(&k) + 14.0 * f > hole.x - band.x {
            k = Self::key(&now, small, false);
        }
        let w = self.width(&k);
        let room = Area::new(band.x, band.y, hole.x - band.x - 3.0 * f, band.h);
        // Um pedaço liso da etiqueta sob o tempo e os botões, para os filetes não atrapalharem.
        let plain = |s: &mut Self, x: f32, w: f32| {
            let b = Area::new(x, hole.y + 1.0, w, hole.h - 2.0);
            let c = look.label[1];
            s.pour(rounded(b, 4.0 * f), &down(0.0, 1.0, &[(0.0, (c, 1.0)), (1.0, (c, 1.0))]));
        };
        let x = room.x + (room.w - w) / 2.0;
        plain(self, x - 5.0 * f, w + 10.0 * f);
        self.write(&k, (x, hole.y + ((hole.h - small_h) / 2.0).round()), room, (0.0, 0.0), |_| look.title);

        let bw = (size * 1.75).min((band.x + band.w - hole.x - hole.w - 8.0 * f) / 3.0);
        let x = hole.x + hole.w + (band.x + band.w - hole.x - hole.w - bw * 3.0) / 2.0;
        plain(self, x - 3.0 * f, bw * 3.0 + 6.0 * f);
        let toggle = if p.playing { Icon::Pause } else { Icon::Play };
        let keys = [(Hit::Previous, Icon::Previous), (Hit::Toggle, toggle), (Hit::Next, Icon::Next)];
        for (i, (hit, icon)) in keys.into_iter().enumerate() {
            let b = Area::new(x + i as f32 * bw, hole.y + (hole.h - bw) / 2.0, bw, bw);
            self.solid(v, b, hit, icon, pen, look.title);
        }
    }

    /// Raio dos dois rolos e do miolo, com `part` da música já tocada.
    fn rolls(a: Area, part: f32) -> [f32; 3] {
        let hub = (a.h * 0.36).min(a.w * 0.15);
        let full = (a.w * 0.44).max(hub * 1.7);
        // A área de fita é a mesma: o que sai de um lado entra no outro.
        let size = |k: f32| (hub * hub * 1.25 + (full * full - hub * hub * 1.25) * k).sqrt();
        [size(1.0 - part), size(part), hub]
    }

    /// Janela da fita: os dois rolos, um esvaziando e o outro enchendo.
    fn reels(&mut self, a: Area, part: f32, f: f32) {
        let [r1, r2, hub] = Self::rolls(a, part);
        let (y, left, right) = (a.y + a.h / 2.0, a.x + a.w * 0.24, a.x + a.w * 0.76);
        let both = [(left, (r1, self.p.spin[0])), (right, (r2, self.p.spin[1]))];
        self.texture(a, |x, yy, was| {
            let d = edge(a, 5.0 * f, x, yy);
            if d > 0.5 {
                return was;
            }
            let mut c = mix(rgb(120, 116, 122), rgb(78, 76, 84), (yy - a.y) / a.h);
            for (cx, (r, turn)) in both {
                let (dx, dy) = (x - cx, yy - y);
                let far = dx * dx + dy * dy;
                if far > (r + 1.0) * (r + 1.0) {
                    continue;
                }
                let far = far.sqrt();
                let brown = 0.92 + 0.10 * (far * 2.3).sin();
                c = mix(c, scaled(rgb(52, 36, 34), brown), (r - far + 0.5).clamp(0.0, 1.0));
                // Miolo branco com seis dentes para dentro.
                let ring = (hub - far + 0.5).clamp(0.0, 1.0);
                if ring == 0.0 {
                    continue;
                }
                c = mix(c, scaled(rgb(250, 248, 242), 1.0 - 0.16 * (dy / hub).max(0.0)), ring);
                let angle =
                    (dy.atan2(dx) + turn).rem_euclid(std::f32::consts::TAU / 6.0) - std::f32::consts::TAU / 12.0;
                let tooth = (angle.abs() * far) < hub * 0.13 && far > hub * 0.36;
                let hole = (hub * 0.66 - far + 0.5).clamp(0.0, 1.0);
                c = mix(c, if tooth { rgb(236, 234, 226) } else { rgb(34, 32, 36) }, hole);
            }
            // Vidro: sombra no alto e um risco de luz.
            let v = (yy - a.y) / a.h;
            c = scaled(c, 0.72 + 0.28 * step(0.0, 0.25, v));
            let shine = step(0.10, 0.0, ((x - a.x) / a.w - 0.36 - v * 0.10).abs()) * 0.16;
            mix(was, screen(c, [shine; 3]), (0.5 - d).clamp(0.0, 1.0))
        });
        // Escala e ponteiro.
        for i in 0..=10 {
            let x = a.x + a.w * (0.06 + 0.088 * i as f32);
            let h = if i % 5 == 0 { 4.0 } else { 2.2 } * f;
            self.line((x, a.y + a.h - 1.0), (x, a.y + a.h - 1.0 - h), [250, 246, 232], 0.75, 0.8);
        }
        let x = a.x + a.w * (0.02 + 0.96 * part);
        self.line((x, a.y + 1.0), (x, a.y + a.h - 1.0), [255, 70, 60], 0.95, 1.5 * f);
    }

    /// Marca-texto um pouco torto por trás do verso, até o byte `sung`: cada linha do
    /// verso tem o seu traço, que cresce com a voz.
    pub(super) fn marker(&mut self, k: &Key, (x, y): (f32, f32), clip: Area, sung: f32) {
        let mut rows = vec![];
        for run in self.p.shape(k).layout_runs() {
            let Some(first) = run.glyphs.first() else { continue };
            let mut tip = first.x;
            for g in run.glyphs {
                let part = (sung - g.start as f32) / (g.end - g.start).max(1) as f32;
                if part > 0.0 {
                    tip = tip.max(g.x + g.w * part.min(1.0));
                }
            }
            if tip > first.x {
                let done = (tip - first.x) / run.line_w.max(1.0);
                rows.push((x + first.x, x + tip, run.line_w, done.min(1.0), y + run.line_top, run.line_height));
            }
        }
        let c = self.skin.map_or([255, 224, 60], |k| k.row.0);
        let alpha = if self.tema == super::Tema::FitaEscura { 0.36 } else { 0.42 };
        for (from, tip, wide, done, top, high) in rows {
            let (top, high) = (top + high * 0.04, high * 0.94);
            if top < clip.y || top + high > clip.y + clip.h {
                continue;
            }
            // Passa um pouco da letra dos dois lados; a ponta só no fim da linha.
            let (from, tip) = (from - 7.0, tip + 7.0 * done);
            let step = (wide + 14.0) / 7.0;
            // A ondulação é presa ao papel: a ponta avança sem mexer no que já foi pintado.
            let wave = |x: f32, seed: i32| {
                let at = (x - from) / step;
                let one = |i: i32| (hash(i + seed, wide as i32) - 0.5) * 3.0;
                one(at as i32) + (one(at as i32 + 1) - one(at as i32)) * at.fract()
            };
            let mut xs: Vec<f32> = (0..8).map(|i| from + step * i as f32).take_while(|x| *x < tip).collect();
            xs.push(tip);
            let mut p = PathBuilder::new();
            p.move_to(from + 1.2, top + wave(from, 0));
            for x in &xs[1..] {
                p.line_to(*x, top + wave(*x, 0));
            }
            for x in xs[1..].iter().rev() {
                p.line_to(*x - 1.6, top + high + wave(*x, 40));
            }
            p.line_to(from - 0.8, top + high + wave(from, 40));
            p.close();
            self.pour(p.finish(), &down(top, top + high, &[(0.0, (c, alpha)), (1.0, (c, alpha + 0.08))]));
        }
    }
}
