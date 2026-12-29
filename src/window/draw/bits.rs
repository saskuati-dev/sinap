//! Tema 8-bit: tudo em quatro tons de verde, como num videogame portátil dos anos 80,
//! com a letra numa caixa de diálogo de RPG.

use super::retro::{NEXT, PAUSE, PLAY, PREVIOUS, TUNE};
use super::{App, Area, Hit, Scene, View, clock};
use crate::core::color::Rgb;
use tiny_skia::Pixmap;

/// Do mais escuro ao mais claro.
const TONES: [Rgb; 4] = [[15, 56, 15], [48, 98, 48], [139, 172, 15], [155, 188, 15]];
const GREY: [Rgb; 4] = [[0; 3], [85; 3], [170; 3], [255; 3]];

const HAND: &[&str] = &["#     ", "###   ", "##### ", "######", "##### ", "###   ", "#     "];
const HEART: &[&str] = &[" ## ## ", "#######", "#######", " ##### ", "  ###  ", "   #   "];

/// Quantos pontos da tela viram um ponto do jogo.
pub fn zoom(size: f32, scale: f32) -> u32 {
    ((size * scale / 6.5).round() as u32).max(1)
}

pub fn head(scale: f32) -> f32 {
    50.0 / scale
}

/// Amplia ponto a ponto, na paleta de quatro tons, com a grade fina da tela de cristal.
pub fn enlarge(from: &Pixmap, (w, h): (u32, u32), zoom: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).unwrap();
    let wide = from.width();
    let line = w as usize * 4;
    let (zoom, mut tones) = (zoom as usize, Vec::with_capacity(wide as usize));
    for (y, band) in pm.data_mut().chunks_mut(line * zoom).enumerate() {
        let from = &from.pixels()[y * wide as usize..(y + 1) * wide as usize];
        tones.clear();
        tones.extend(from.iter().map(|c| {
            let grey = u32::from(c.red()) * 3 + u32::from(c.green()) * 6 + u32::from(c.blue());
            let [r, g, b] = TONES[(grey * 4 / 2551) as usize];
            let soft = |v: u8| (u32::from(v) * 15 / 16 + 8) as u8;
            ([r, g, b, 255], [soft(r), soft(g), soft(b), 255])
        }));
        // Uma linha pronta serve para o ponto inteiro; só a última é a da grade.
        let fill = |row: &mut [u8], grid: bool| {
            for (px, (tone, soft)) in row.chunks_mut(zoom * 4).zip(&tones) {
                for (x, d) in px.chunks_exact_mut(4).enumerate() {
                    d.copy_from_slice(if zoom > 1 && (grid || x == zoom - 1) { soft } else { tone });
                }
            }
        };
        let (first, rest) = band.split_at_mut(line);
        fill(first, false);
        for (i, row) in rest.chunks_exact_mut(line).enumerate() {
            if i + 2 == zoom { fill(row, true) } else { row.copy_from_slice(first) }
        }
    }
    pm
}

impl Scene<'_> {
    /// Moldura dupla de cantos cortados.
    fn frame(&mut self, a: Area) {
        let g = 1.0 / self.scale;
        self.block(a, GREY[3]);
        for (by, c) in [(0.0, GREY[0]), (1.0, GREY[2]), (2.0, GREY[0])] {
            let b = Area::new(a.x + by * g, a.y + by * g, a.w - by * 2.0 * g, a.h - by * 2.0 * g);
            self.block(Area { x: b.x + g, w: b.w - 2.0 * g, h: g, ..b }, c);
            self.block(Area { x: b.x + g, w: b.w - 2.0 * g, y: b.y + b.h - g, h: g }, c);
            self.block(Area { y: b.y + g, h: b.h - 2.0 * g, w: g, ..b }, c);
            self.block(Area { x: b.x + b.w - g, y: b.y + g, w: g, h: b.h - 2.0 * g }, c);
        }
    }

    pub(super) fn paper(&mut self, all: Area, page: Option<Area>) {
        let g = 1.0 / self.scale;
        self.block(all, GREY[3]);
        // Xadrez claro ao fundo, para as caixas se destacarem.
        for j in 0..(all.h / (4.0 * g)) as i32 + 1 {
            for i in (j % 2..(all.w / (4.0 * g)) as i32 + 1).step_by(2) {
                self.block(Area::new(i as f32 * 4.0 * g, j as f32 * 4.0 * g, 4.0 * g, 4.0 * g), GREY[2]);
            }
        }
        if let Some(a) = page {
            self.frame(a);
        }
    }

    pub(super) fn cartridge(&mut self, app: &App, v: &View, a: Area, size: f32) {
        const BAYER: [[f32; 4]; 4] =
            [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
        let Some(p) = &app.player else { return };
        let g = 1.0 / self.scale;
        // Tudo em pontos inteiros do jogo.
        let whole = Area::new(3.0 * g, 3.0 * g, ((a.w / g).floor() - 6.0) * g, (a.h - 4.0 * g).min(46.0 * g));
        self.frame(whole);
        let mut x = whole.x + 5.0 * g;
        let art = Area::new(x, whole.y + 5.0 * g, 36.0 * g, 36.0 * g);
        if whole.h >= 44.0 * g
            && self.art(app, art.w, 2005, |x, y, c| {
                let (i, j) = ((x * 36.0) as usize, (y * 36.0) as usize);
                let grey = (c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11).powf(0.75);
                let lift = (BAYER[j % 4][i % 4] + 0.5) / 16.0 - 0.5;
                ([((grey * 3.0 + lift).round() / 3.0).clamp(0.0, 1.0); 3], 1.0)
            })
        {
            self.stamp((art.x + art.w / 2.0, art.y + art.h / 2.0), 0.0);
            let rim = Area::new(art.x - g, art.y - g, art.w + 2.0 * g, art.h + 2.0 * g);
            self.relief(rim, [(GREY[0], GREY[0]), (GREY[0], GREY[0])], g);
            self.gate(v, art, 0.0, GREY[0]);
            x += art.w + 5.0 * g;
        }
        let end = whole.x + whole.w - 5.0 * g;
        // Janela baixa: as linhas se apertam para os botões caberem.
        let tight = whole.h < 45.5 * g;
        let row = |i: f32| whole.y + if tight { (i * 0.86).round() } else { i } * g;
        self.label(v, &p.title, size, false, Area::new(x, row(5.0), end - x, 10.0 * g), GREY[0]);
        self.label(v, &p.artist, size, false, Area::new(x, row(15.0), end - x, 10.0 * g), GREY[1]);

        // Barra de vida com o tempo.
        let bar = Area::new(x + 9.0 * g, row(27.0), end - x - 9.0 * g, 5.0 * g);
        self.pixels(HEART, (x, row(26.0)), GREY[0], g);
        self.block(bar, GREY[0]);
        let room = Area::new(bar.x + g, bar.y + g, bar.w - 2.0 * g, bar.h - 2.0 * g);
        self.block(room, GREY[3]);
        self.block(Area { w: (room.w * Self::part(app) / g).ceil() * g, ..room }, GREY[1]);
        self.hits.push((Area::new(bar.x, bar.y - 2.0 * g, bar.w, bar.h + 4.0 * g), Hit::Progress));

        let toggle = if p.playing { PAUSE } else { PLAY };
        let y = row(34.0);
        for (i, (hit, icon)) in
            [(Hit::Previous, PREVIOUS), (Hit::Toggle, toggle), (Hit::Next, NEXT), (Hit::Settings, TUNE)]
                .into_iter()
                .enumerate()
        {
            let b = Area::new(x + i as f32 * 14.0 * g, y - g, 13.0 * g, 10.0 * g);
            if b.x + b.w > end + g {
                break;
            }
            let over = v.mouse.is_some_and(|m| b.has(m));
            if over {
                self.block(b, GREY[0]);
            }
            self.pixels_in(icon, b, if over { GREY[3] } else { GREY[0] }, g);
            self.hits.push((b, hit));
        }
        // Só cabe um: o tempo, ou a fonte da letra com o mouse na janela.
        let tag = app.source_tag().map(|(_, i, n)| format!("{i}/{n}"));
        let text = match &tag {
            Some(tag) if v.mouse.is_some() => tag.clone(),
            _ => clock(app.position()),
        };
        let k = Self::key(&text, size, false);
        let w = self.width(&k);
        let spot = Area::new(end - w, y, w, 10.0 * g);
        if spot.x > x + 56.0 * g {
            self.write(&k, (spot.x, spot.y - g), whole, (0.0, 0.0), |_| GREY[0]);
            if tag.is_some() && v.mouse.is_some() {
                self.hits.push((spot, Hit::Source));
            }
        }
    }

    /// Mãozinha que aponta o verso atual, piscando.
    pub(super) fn pointer(&mut self, line: Area, clip: Area) {
        let g = 1.0 / self.scale;
        let blink = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |t| t.subsec_millis()) < 780;
        self.again = self.again.sooner(super::Again::In(std::time::Duration::from_millis(300)));
        let at = (((line.x / g).round() - 8.0).max((clip.x / g).ceil()) * g, ((line.y / g).round() + 1.0) * g);
        let seen = at.1 >= clip.y && at.1 + 7.0 * g <= clip.y + clip.h;
        if blink && seen {
            self.pixels(HAND, at, GREY[0], g);
        }
    }
}
