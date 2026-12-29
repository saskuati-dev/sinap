//! Tema Terminal CRT: fósforo aceso num tubo de imagem, com linhas de varredura.

use super::stage::{block, small};
use super::{App, Area, Hit, Icon, Key, Scene, View, rounded};
use crate::core::color::Rgb;
use crate::window::ink::*;

impl Scene<'_> {
    pub(super) fn tube_glass(&mut self, all: Area, c: Rgb) {
        let light = rgb(c[0], c[1], c[2]);
        self.texture(all, |x, y, _| {
            let (u, v) = (x / all.w - 0.5, y / all.h - 0.5);
            let near = 1.0 - (u * u + v * v) * 1.7;
            // Reflexo da sala no vidro, no alto à esquerda.
            let glare = (1.0 - ((u + 0.28).hypot((v + 0.40) * 1.3) / 0.42)).max(0.0).powi(2) * 0.06;
            screen(mix([0.012, 0.016, 0.014], light, 0.075 * near.max(0.0)), [glare; 3])
        });
    }

    pub(super) fn console(&mut self, app: &App, v: &View, a: Area, size: f32) {
        let c = app.accent;
        let light = rgb(c[0], c[1], c[2]);
        let part = |f: f32| c.map(|v| (f32::from(v) * f) as u8);
        let high = block(size);
        let mut x = 12.0;
        let art = Area::new(x, 9.0, high, high);
        let mark = 1 << 24 | u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2]);
        if self.art(app, high, mark, |_, _, p| {
            let grey = p[0] * 0.30 + p[1] * 0.59 + p[2] * 0.11;
            (scaled(light, 0.08 + grey.powf(0.8) * 0.95), 1.0)
        }) {
            self.stamp((art.x + high / 2.0, art.y + high / 2.0), 0.0);
            self.trace(rounded(art, 0.0), c, 0.6, 1.0);
            self.gate(v, art, 0.0, [0; 3]);
            x += high + 9.0;
        }
        self.info(app, v, Area::new(x, 9.0, a.w - x - 12.0, high), size, [c, part(0.85), part(0.66)]);

        // Barra feita de blocos entre colchetes.
        let y = 9.0 + high + 5.0;
        let h = (small(size) * 0.62).round();
        if a.h >= y + h + 2.0 {
            let rail = Area::new(12.0, y, a.w - 24.0, h);
            let one = (h * 0.62).round().max(2.0);
            let count = ((rail.w - 8.0) / (one + 2.0)) as i32;
            let done = (count as f32 * Self::part(app)).ceil() as i32;
            for i in 0..count {
                let x = rail.x + 5.0 + i as f32 * (one + 2.0);
                if i < done {
                    self.rect(Area::new(x, y + 1.0, one, h - 2.0), c, 0.92);
                } else {
                    self.rect(Area::new(x + one * 0.3, y + h * 0.5 - 0.5, one * 0.5, 1.0), c, 0.45);
                }
            }
            for (x, dir) in [(rail.x, 1.0), (rail.x + rail.w - 3.0, -1.0)] {
                self.rect(Area::new(if dir > 0.0 { x } else { x + 2.0 }, y - 1.0, 1.0, h + 2.0), c, 0.9);
                self.rect(Area::new(x, y - 1.0, 3.0, 1.0), c, 0.9);
                self.rect(Area::new(x, y + h, 3.0, 1.0), c, 0.9);
            }
            self.hits.push((super::stage::inset(rail, -2.0), Hit::Progress));
            if a.h > y + h + 5.0 {
                self.dashed(a.h - 1.5, (12.0, a.w - 12.0), part(0.42), 4.0);
            }
        }
    }

    /// Botão desenhado só com contorno; em cima dele, inverte.
    pub(super) fn bracket(&mut self, v: &View, a: Area, hit: Hit, icon: Icon) {
        let over = v.mouse.is_some_and(|m| a.has(m));
        let c = self.skin.map_or([255; 3], |k| k.base);
        if over {
            self.rect(a, c, 0.95);
        } else {
            self.trace(rounded(super::stage::inset(a, 0.5), 0.0), c, 0.55, 1.0);
        }
        let side = (a.h * 0.56).min(a.w * 0.6);
        if let Some(p) = icon.path(Area::new(a.x + (a.w - side) / 2.0, a.y + (a.h - side) / 2.0, side, side)) {
            self.fill(&p, if over { [0; 3] } else { c });
        }
        self.hits.push((a, hit));
    }

    /// Cursor em bloco no fim do verso cantado.
    pub(super) fn cursor(&mut self, k: &Key, line: Area, clip: Area) {
        let c = self.skin.map_or([255; 3], |k| k.base);
        let last = self.p.shape(k).layout_runs().last().map(|r| (r.line_w, r.line_top, r.line_height));
        let Some((w, top, high)) = last else { return };
        let x = if k.center { line.x + (line.w + w) / 2.0 } else { line.x + w };
        let b = Area::new(x + 3.0, line.y + top + high * 0.16, high * 0.40, high * 0.72).cut(&clip);
        // Acompanha o relógio, e não os quadros, para piscar sempre igual.
        let blink = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |t| t.subsec_millis()) < 550;
        if blink {
            self.rect(b, c, 0.9);
        }
        self.again = self.again.sooner(super::Again::In(std::time::Duration::from_millis(250)));
    }

    /// Brilho do fósforo, linhas de varredura e sombra nos cantos. Onde nada foi
    /// desenhado sobre o fundo, repete o fundo já pronto.
    pub(super) fn scan(&mut self, key: super::stage::StageKey, c: Rgb) {
        let Some((_, plain)) = &self.p.stage else { return };
        let (w, h) = (self.pm.width() as usize, self.pm.height() as usize);
        if self.p.tube.as_ref().is_none_or(|(k, _)| *k != key) {
            let mut done = plain.data().to_vec();
            phosphor(&mut done, (w, h), self.scale, c, None);
            self.p.tube = Some((key, done));
        }
        let Some((_, glass)) = &self.p.tube else { return };
        phosphor(self.pm.data_mut(), (w, h), self.scale, c, Some((plain.data(), glass)));
    }
}

/// `still`: o fundo antes e depois deste efeito.
fn phosphor(data: &mut [u8], (w, h): (usize, usize), scale: f32, c: Rgb, still: Option<(&[u8], &[u8])>) {
    let cell = ((2.4 * scale).round() as usize).max(1);
    let (bw, bh) = ((w / cell).max(2), (h / cell).max(2));
    // Em cada faixa de células, de onde até onde há algo além do fundo.
    let mut busy = vec![(0, w); bh];
    if let Some((plain, _)) = still {
        for (by, busy) in busy.iter_mut().enumerate() {
            *busy = (w, 0);
            for y in by * h / bh..(by + 1) * h / bh {
                let (now, was) = (&data[y * w * 4..(y + 1) * w * 4], &plain[y * w * 4..(y + 1) * w * 4]);
                if now != was {
                    let same = |(a, b): (&[u8], &[u8])| a == b;
                    let from = now.chunks_exact(4).zip(was.chunks_exact(4)).take_while(|p| same(*p)).count();
                    let after = now.chunks_exact(4).zip(was.chunks_exact(4)).rev().take_while(|p| same(*p)).count();
                    *busy = (busy.0.min(from), busy.1.max(w - after));
                }
            }
        }
        // O brilho alcança cinco células para cada lado.
        let own = busy.clone();
        for (by, busy) in busy.iter_mut().enumerate() {
            let near = own[by.saturating_sub(5)..(by + 6).min(bh)].iter().filter(|r| r.0 < r.1);
            let (from, to) = near.fold((w, 0), |a, r| (a.0.min(r.0), a.1.max(r.1)));
            *busy = if from < to { (from.saturating_sub(cell * 6), (to + cell * 6).min(w)) } else { (0, 0) };
        }
    }
    let mut lit = vec![0.0f32; bw * bh];
    {
        let data = &*data;
        let line = |by: usize, row: &mut [f32]| {
            for (bx, d) in row.iter_mut().enumerate() {
                let (x0, x1) = (bx * w / bw, (bx + 1) * w / bw);
                let (y0, y1) = (by * h / bh, (by + 1) * h / bh);
                let mut sum = 0u32;
                for y in y0..y1 {
                    for px in data[(y * w + x0) * 4..(y * w + x1) * 4].chunks_exact(4) {
                        sum += u32::from(px[0].max(px[1]).max(px[2]));
                    }
                }
                *d = sum as f32 / (255 * ((x1 - x0) * (y1 - y0)).max(1)) as f32;
            }
        };
        if w * h < 300_000 {
            lit.chunks_exact_mut(bw).enumerate().for_each(|(y, row)| line(y, row));
        } else {
            rows(&mut lit, bw, line);
        }
    }
    super::stage::blur(&mut lit, bw, bh, 2);
    super::stage::blur(&mut lit, bw, bh, 2);
    let light = rgb(c[0], c[1], c[2]).map(|v| (v * 255.0 * 0.80) as u32);
    let period = ((3.0 * scale).round() as usize).max(2);
    // Sombra dos cantos, um tanto por coluna e outro por linha.
    let side: Vec<f32> = (0..w).map(|x| ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0).powi(6) * 0.30).collect();
    let ratio = bw as f32 / w as f32;
    let line = |y: usize, row: &mut [u8]| {
        let (from, to) = busy[(0..bh).position(|b| y < (b + 1) * h / bh).unwrap_or(bh - 1)];
        if let Some((_, glass)) = still {
            let ready = &glass[y * w * 4..(y + 1) * w * 4];
            row[..from * 4].copy_from_slice(&ready[..from * 4]);
            row[to * 4..].copy_from_slice(&ready[to * 4..]);
        }
        if from >= to {
            return;
        }
        let v = (y as f32 + 0.5) / h as f32;
        let dark = if y % period == period - 1 { 0.74 } else { 1.0 };
        let round = 1.0 - (v * 2.0 - 1.0).powi(6) * 0.34;
        let fy = (v * bh as f32 - 0.5).clamp(0.0, bh as f32 - 1.001);
        let (iy, fy) = (fy as usize, fy.fract());
        let near = |x: usize| {
            let (a, b) = (lit[iy * bw + x], lit[(iy + 1) * bw + x]);
            (a + (b - a) * fy - 0.03).max(0.0)
        };
        let (mut at, mut left, mut right) = (usize::MAX, near(0), near(1));
        // Contas em inteiros: são milhões de pontos por quadro em tela cheia.
        for (x, (px, side)) in row.chunks_exact_mut(4).zip(&side).enumerate().take(to).skip(from) {
            let fx = ((x as f32 + 0.5) * ratio - 0.5).max(0.0);
            let now = (fx as usize).min(bw - 2);
            if now != at {
                at = now;
                (left, right) = (near(at), near(at + 1));
            }
            let bloom = ((left + (right - left) * (fx - at as f32).min(1.0)) * 256.0) as u32;
            let k = (dark * (round - side) * 256.0) as u32;
            for (d, l) in px[..3].iter_mut().zip(light) {
                let c = u32::from(*d);
                *d = (((c << 8) + ((l * bloom * (255 - c)) >> 8)) * k >> 16) as u8;
            }
        }
    };
    // Dividir entre os núcleos só compensa em imagem grande.
    if w * h < 300_000 {
        data.chunks_exact_mut(w * 4).enumerate().for_each(|(y, row)| line(y, row));
    } else {
        rows(data, w * 4, line);
    }
}
