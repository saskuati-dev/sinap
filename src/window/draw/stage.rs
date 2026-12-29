//! O que os temas de cenário têm em comum: cores da letra e dos ajustes, o fundo
//! parado (guardado entre um quadro e outro) e as peças que todos usam.

use super::{Again, App, Area, DIM, FAINT, Hit, Icon, Key, PAD, Painter, Scene, TEXT, Tema, View, clock, rounded, t};
use crate::core::color::Rgb;
use crate::window::ink::*;
use cosmic_text::{Color as Ink, FontSystem};
use std::time::Duration;
use tiny_skia::{
    FillRule, FilterQuality, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Shader, Stroke, StrokeDash, Transform,
};

/// Tema, largura, altura, escala, altura do cabeçalho, tamanho da letra e cor.
pub type StageKey = (Tema, u32, u32, u32, i32, i32, Rgb);

/// Cores da letra e dos ajustes num tema.
#[derive(Debug, Clone, Copy)]
pub struct Skin {
    pub text: Rgb,
    pub dim: Rgb,
    pub faint: Rgb,
    /// Verso atual: o que falta cantar e o que já foi.
    pub base: Rgb,
    pub sung: Rgb,
    /// Linha dos ajustes sob o mouse, e a opacidade dela.
    pub row: (Rgb, f32),
    /// Fundo e letra dos avisos.
    pub toast: (Rgb, Rgb),
    /// Força da sombra atrás da letra.
    pub shade: f32,
}

impl Skin {
    pub fn shown(&self, c: Rgb) -> Rgb {
        match c {
            TEXT => self.text,
            DIM => self.dim,
            FAINT => self.faint,
            c => c,
        }
    }
}

pub fn skin(tema: Tema, accent: Rgb) -> Option<Skin> {
    let part = |f: f32| accent.map(|v| (f32::from(v) * f) as u8);
    let pale = accent.map(|v| v.saturating_add(((255 - u16::from(v)) * 3 / 4) as u8));
    Some(match tema {
        Tema::Padrao | Tema::LiquidGlass | Tema::FrutigerAero | Tema::Retro => return None,
        Tema::Classico => Skin {
            text: [0, 255, 0],
            dim: [0, 206, 0],
            faint: [0, 132, 0],
            base: [255; 3],
            sung: [255, 226, 80],
            row: ([0, 0, 198], 1.0),
            toast: ([20, 20, 32], [0, 255, 0]),
            shade: 0.0,
        },
        Tema::Vinil => Skin {
            text: [255, 248, 236],
            dim: [196, 187, 177],
            faint: [140, 132, 124],
            base: [255, 250, 242],
            sung: accent,
            row: (accent, 0.20),
            toast: ([22, 18, 18], [255, 248, 236]),
            shade: 0.40,
        },
        Tema::Crt => Skin {
            text: pale,
            dim: part(0.80),
            faint: part(0.56),
            base: accent,
            sung: pale,
            row: (accent, 0.26),
            toast: (part(0.18), accent),
            shade: 0.0,
        },
        Tema::Fita => Skin {
            text: [26, 30, 54],
            dim: [98, 98, 120],
            faint: [150, 148, 160],
            base: [20, 22, 40],
            sung: part(0.56),
            row: (accent, 0.30),
            toast: ([38, 40, 52], [255, 250, 240]),
            shade: 0.0,
        },
        Tema::FitaEscura => Skin {
            text: [252, 244, 228],
            dim: [182, 174, 172],
            faint: [128, 122, 124],
            base: [255, 250, 240],
            sung: accent,
            row: (accent, 0.20),
            toast: ([60, 56, 66], [255, 246, 230]),
            shade: 0.0,
        },
        Tema::Synthwave => Skin {
            text: [255, 246, 255],
            dim: [202, 178, 240],
            faint: [152, 128, 204],
            base: [255, 240, 255],
            sung: [104, 240, 255],
            row: ([255, 60, 190], 0.30),
            toast: ([48, 12, 84], [120, 246, 255]),
            shade: 0.34,
        },
        Tema::OitoBits => Skin {
            text: [0; 3],
            dim: [85; 3],
            faint: [85; 3],
            base: [0; 3],
            sung: [0; 3],
            row: ([170; 3], 1.0),
            toast: ([255; 3], [0; 3]),
            shade: 0.0,
        },
    })
}

/// Letra que vem com o programa, para os temas que dependem dela.
pub fn font(tema: Tema) -> Option<(&'static str, &'static [u8])> {
    match tema {
        Tema::Crt => Some(("VT323", include_bytes!("../../../assets/fonts/VT323-Regular.ttf"))),
        Tema::Fita | Tema::FitaEscura => {
            Some(("Patrick Hand", include_bytes!("../../../assets/fonts/PatrickHand-Regular.ttf")))
        }
        Tema::OitoBits => Some(("Press Start 2P", include_bytes!("../../../assets/fonts/PressStart2P-Regular.ttf"))),
        _ => None,
    }
}

/// Carrega a letra do tema na primeira vez que ele é usado.
pub fn load_font(fonts: &mut FontSystem, tema: Tema) {
    let Some((name, data)) = font(tema) else { return };
    if !fonts.db().faces().any(|f| f.families.iter().any(|(n, _)| n == name)) {
        fonts.db_mut().load_font_data(data.to_vec());
    }
}

pub fn small(size: f32) -> f32 {
    (size * 0.84).max(6.0)
}

/// Altura de título, artista e álbum juntos.
pub fn block(size: f32) -> f32 {
    (size * 1.32).round() + (small(size) * 1.32).round() * 2.0
}

/// Tamanho da letra do tema: a dele pode ser mais miúda que a do sistema.
pub fn text(tema: Tema, size: f32) -> f32 {
    match tema {
        Tema::Crt => (size * 1.24).round(),
        Tema::Fita | Tema::FitaEscura => size * 1.14,
        _ => size,
    }
}

/// Altura do cabeçalho inteiro.
pub fn least(tema: Tema, size: f32) -> f32 {
    let f = size / 13.0;
    match tema {
        Tema::Fita | Tema::FitaEscura => 84.0 * f,
        _ => 8.0 + block(size) + 16.0 * f,
    }
}

pub fn inset(a: Area, by: f32) -> Area {
    grown(a, -by)
}

impl Scene<'_> {
    /// Altura do cabeçalho; 0 quando, com ele, não sobraria nem uma linha de letra.
    fn head(&self, size: f32, all: Area) -> f32 {
        let room = all.h - self.line_room(size);
        let tall = match self.tema {
            Tema::Classico => super::classic::head(size),
            Tema::Vinil => super::vinyl::head(size, all),
            Tema::Fita | Tema::FitaEscura => (all.h * 0.36).min(all.w * 0.50).max(least(self.tema, size)),
            Tema::OitoBits => super::bits::head(self.scale),
            _ => least(self.tema, size),
        };
        if tall > room { 0.0 } else { tall.round() }
    }

    /// O que uma linha de letra ocupa, com a moldura em volta apertada.
    fn line_room(&self, size: f32) -> f32 {
        let frame = match self.tema {
            Tema::OitoBits => 15.0 / self.scale,
            Tema::Vinil => 7.0,
            Tema::Classico => 9.0,
            _ => 11.0,
        };
        (size * 1.32).round() + frame
    }

    pub(super) fn stage(&mut self, app: &App, v: &View, all: Area, dt: f32) {
        let base = v.big.unwrap_or(app.settings.now.tamanho() as f32);
        let size = if self.tema == Tema::OitoBits { 8.0 / self.scale } else { text(self.tema, base) };
        let full = if app.player.is_some() { self.head(size, all) } else { 0.0 };
        // Janela baixa: só o cabeçalho, sem letra.
        let full = if app.player.is_some() && full == 0.0 { all.h } else { full };
        // Janela baixa: os ajustes tomam o lugar do cabeçalho também.
        let head = if app.menu.is_some() && all.h - full < size * 13.0 { 0.0 } else { full };
        let tint = match self.tema {
            Tema::Crt | Tema::Fita | Tema::FitaEscura => app.accent,
            Tema::Vinil => [app.cover_id as u8, (app.cover_id >> 8) as u8, app.accent[0]],
            _ => [0; 3],
        };
        let f = size / 13.0;
        // Janela baixa: molduras mais finas.
        let slim = all.h - head < self.line_room(size) + 14.0;
        let page = {
            let (side, top, low) = match self.tema {
                Tema::OitoBits => (3.0 / self.scale, 3.0 / self.scale, 3.0 / self.scale),
                Tema::Classico if slim => (5.0, 0.0, 5.0),
                _ if slim => (6.0, if head > 0.0 { 2.0 } else { 5.0 }, 5.0),
                Tema::Classico => (7.0, if head > 0.0 { 0.0 } else { 20.0 * super::retro::dot(size) }, 7.0),
                Tema::Vinil => (4.0, if head > 0.0 { 1.0 } else { 4.0 }, 4.0),
                Tema::Fita | Tema::FitaEscura => (7.0, if head > 0.0 { 3.0 } else { 7.0 }, 7.0),
                _ => (8.0, if head > 0.0 { 1.0 } else { 8.0 }, 8.0),
            };
            Area::new(side, head + top, all.w - side * 2.0, all.h - head - top - low)
        };
        let page = (page.h > size * 1.3).then_some(page);

        let key = (
            self.tema,
            self.pm.width(),
            self.pm.height(),
            (self.scale * 64.0) as u32,
            (head * 8.0) as i32,
            (size * 8.0) as i32,
            tint,
        );
        let known = self.p.stage.as_ref().is_some_and(|(k, _)| *k == key);
        match &self.p.stage {
            Some((_, pm)) if known => self.pm.data_mut().copy_from_slice(pm.data()),
            _ => {
                match self.tema {
                    Tema::Vinil => self.mood(app, all, f),
                    Tema::Crt => self.tube_glass(all, tint),
                    Tema::Fita | Tema::FitaEscura => self.desk(app, all, head, page, f),
                    Tema::Synthwave => self.dusk(all, page, f, 0.0),
                    Tema::OitoBits => self.paper(all, page),
                    _ => self.metal(all, page, size),
                }
                self.p.stage = Some((key, self.pm.clone()));
            }
        }
        if app.playing() {
            self.again = self.again.sooner(Again::In(Duration::from_millis(250)));
        }
        self.listen(app, dt);
        if self.tema == Tema::Synthwave {
            // Enquanto a janela muda de tamanho, o sol fica quieto: refazer os dois pesa.
            if known {
                self.flare(key, all, page, f);
            }
            self.grid(app, all, page, f, dt);
            self.skyline(all, page, f);
        }
        if head > 0.0 {
            let a = Area { h: head, ..all };
            match self.tema {
                Tema::Vinil => self.turntable(app, v, a, size, dt),
                Tema::Crt => self.console(app, v, a, size),
                Tema::Fita | Tema::FitaEscura => self.cassette(app, v, a, size, dt),
                Tema::Synthwave => self.neon(app, v, a, size),
                Tema::OitoBits => self.cartridge(app, v, a, size),
                _ => self.deck(app, v, a, size),
            }
        } else if self.tema == Tema::Classico {
            self.strip(app, v, all, size);
        }

        let room = page.map(|p| {
            inset(
                p,
                if self.tema == Tema::OitoBits {
                    4.0 / self.scale
                } else if slim {
                    2.0
                } else {
                    4.0
                },
            )
        });
        if app.menu.is_some() {
            if let (Tema::Vinil | Tema::Synthwave, Some(a)) = (self.tema, page) {
                self.plate(a);
            }
            self.menu(app, v, room.unwrap_or(all), size);
        } else if app.player.is_none() {
            let a = room.unwrap_or(all);
            self.center(t("Nada tocando"), size, a, DIM);
            // O player clássico já tem este botão na faixa do alto.
            if self.tema != Tema::Classico {
                let b = Area::new(a.x + a.w - size * 1.7, a.y + 2.0, size * 1.5, size * 1.4);
                self.button(v, b, Hit::Settings, Icon::Sliders);
            }
        } else if let Some(a) = room {
            self.lyrics(app, v, a, size, dt);
        }
        self.notice(app, all, small(size));
        if v.big.is_some() && v.mouse.is_some() {
            let side = size * 1.6;
            let a = Area::new(all.w - side - PAD * 2.0, all.h - side - PAD * 2.0, side, side);
            self.button(v, a, Hit::Full, Icon::Close);
        }
        if self.tema == Tema::Crt {
            self.scan(key, app.accent);
        }
        // Tela cheia nestes dois refaz todos os pontos: metade dos quadros basta.
        let points = self.pm.width() * self.pm.height();
        if self.tema == Tema::Crt && points > 500_000 || self.tema == Tema::OitoBits && points > 60_000 {
            let least = Duration::from_millis(30);
            self.again = match self.again {
                Again::Now => Again::In(least),
                Again::In(d) => Again::In(d.max(least)),
                Again::Never => Again::Never,
            };
        }
    }

    /// Atualiza o som para os temas que se mexem com ele. Pausado ou sem ter o que
    /// ouvir, `live` desce a zero e fica a animação de sempre.
    fn listen(&mut self, app: &App, dt: f32) {
        let on = self.tema.ouve() && app.settings.now.janela.ritmo && app.playing();
        let heard = on.then(|| self.p.ear.hear()).flatten();
        if let Some(s) = heard {
            self.p.sound = s;
        }
        let goal = if heard.is_some() { 1.0 } else { 0.0 };
        self.p.live = super::approach(self.p.live, goal, dt * 6.0, 0.01);
        if self.p.live != goal {
            self.again = self.again.sooner(Again::In(Duration::from_millis(33)));
        }
    }

    /// Enfeite do verso atual, desenhado antes da letra dele.
    pub(super) fn mark(&mut self, v: &View, k: &Key, a: Area, clip: Area, gap: f32) {
        let (w, h) = (self.width(k), self.height(k));
        let x = if k.center { a.x + (a.w - w) / 2.0 } else { a.x };
        let line = Area::new(x, a.y, w, h);
        match self.tema {
            Tema::Classico => {
                let row = Area::new(clip.x, a.y - 1.0, clip.w, a.h - gap + 2.0).cut(&clip);
                self.block(row, [0, 0, 198]);
            }
            Tema::Crt => self.cursor(k, line, clip),
            Tema::OitoBits => self.pointer(line, clip),
            Tema::Synthwave => {
                let strength = 1.5 + self.p.live * (self.p.sound.beat * 1.3 - 0.35);
                self.halo(k, (a.x, a.y), clip, [255, 60, 200], 5.0 * (v.big.unwrap_or(13.0) / 13.0), strength)
            }
            _ => {}
        }
    }

    // ---- peças ----

    pub(super) fn pour(&mut self, p: Option<Path>, paint: &Paint) {
        if let Some(p) = p {
            let t = Transform::from_scale(self.scale, self.scale);
            self.pm.fill_path(&p, paint, FillRule::Winding, t, None);
        }
    }

    pub(super) fn trace(&mut self, p: Option<Path>, c: Rgb, a: f32, width: f32) {
        if let Some(p) = p {
            let s = Stroke { width, line_cap: tiny_skia::LineCap::Round, ..Default::default() };
            let t = Transform::from_scale(self.scale, self.scale);
            self.pm.stroke_path(&p, &paint(Some(Shader::SolidColor(color((c, a))))), &s, t, None);
        }
    }

    pub(super) fn line(&mut self, from: (f32, f32), to: (f32, f32), c: Rgb, a: f32, width: f32) {
        let mut p = PathBuilder::new();
        p.move_to(from.0, from.1);
        p.line_to(to.0, to.1);
        self.trace(p.finish(), c, a, width);
    }

    pub(super) fn dashed(&mut self, y: f32, x: (f32, f32), c: Rgb, step: f32) {
        let mut p = PathBuilder::new();
        p.move_to(x.0, y);
        p.line_to(x.1, y);
        if let Some(p) = p.finish() {
            let s = Stroke { width: 1.0, dash: StrokeDash::new(vec![step, step * 0.7], 0.0), ..Default::default() };
            let t = Transform::from_scale(self.scale, self.scale);
            self.pm.stroke_path(&p, &paint(Some(Shader::SolidColor(color((c, 1.0))))), &s, t, None);
        }
    }

    /// Sombra macia em volta de uma peça, um pouco para baixo.
    pub(super) fn drop(&mut self, a: Area, r: f32, strength: f32, spread: i32) {
        for i in 0..spread {
            let f = 1.0 - i as f32 / spread as f32;
            let b = Area { y: a.y + 1.5, ..grown(a, i as f32) };
            self.trace(rounded(b, r + i as f32), [0; 3], strength * f * f, 1.6);
        }
    }

    /// Recalcula cada ponto de uma área; `f` recebe a posição e a cor que havia.
    pub(super) fn texture(&mut self, a: Area, f: impl Fn(f32, f32, Light) -> Light + Sync) {
        let (w, h) = (self.pm.width() as usize, self.pm.height() as usize);
        let s = self.scale;
        let at = |v: f32, max: usize| ((v * s).round().max(0.0) as usize).min(max);
        let (x0, x1, y0, y1) = (at(a.x, w), at(a.x + a.w, w), at(a.y, h), at(a.y + a.h, h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let line = |y: usize, row: &mut [u8]| {
            for x in x0..x1 {
                let px = &mut row[x * 4..x * 4 + 4];
                let c = f((x as f32 + 0.5) / s, ((y + y0) as f32 + 0.5) / s, take(px));
                put(px, c);
            }
        };
        let part = &mut self.pm.data_mut()[y0 * w * 4..y1 * w * 4];
        // Área pequena não paga o custo de dividir entre os núcleos.
        if (x1 - x0) * (y1 - y0) < 150_000 {
            part.chunks_exact_mut(w * 4).enumerate().for_each(|(y, row)| line(y, row));
        } else {
            rows(part, w * 4, line);
        }
    }

    /// Desenha uma área só quando `key` muda; nos outros quadros, repete os pontos dela.
    /// O que está por baixo precisa ser parado.
    pub(super) fn keep(&mut self, key: u64, a: Area, draw: impl FnOnce(&mut Self)) {
        let (w, h) = (self.pm.width() as usize, self.pm.height() as usize);
        let at = |v: f32, max: usize| ((v * self.scale).max(0.0) as usize).min(max);
        let (x0, y0) = (at(a.x, w), at(a.y, h));
        let (x1, y1) = (at(a.x + a.w + 1.0, w).max(x0), at(a.y + a.h + 1.0, h).max(y0));
        let key = (key, [x0, x1, y0, y1, w, h]);
        if let Some((k, was)) = &self.p.kept
            && *k == key
            && x1 > x0
        {
            for (row, was) in
                self.pm.data_mut()[y0 * w * 4..].chunks_exact_mut(w * 4).zip(was.chunks_exact((x1 - x0) * 4))
            {
                row[x0 * 4..x1 * 4].copy_from_slice(was);
            }
            return;
        }
        draw(self);
        let rows = self.pm.data()[y0 * w * 4..y1 * w * 4].chunks_exact(w * 4);
        self.p.kept = Some((key, rows.flat_map(|r| &r[x0 * 4..x1 * 4]).copied().collect()));
    }

    /// Luz em volta de um texto, como a de um letreiro.
    pub(super) fn halo(&mut self, k: &Key, (x, y): (f32, f32), clip: Area, c: Rgb, r: f32, strength: f32) {
        self.p.shape(k);
        let s = self.scale;
        let size = (self.pm.width() as i32, self.pm.height() as i32);
        let Painter { fonts, glyphs, shaped, .. } = &mut *self.p;
        let high: f32 = shaped[k].layout_runs().map(|r| r.line_height).sum();
        let ends = shaped[k].layout_runs().flat_map(|r| r.glyphs.iter().map(|g| (g.x, g.x + g.w)));
        let (from, to) = ends.fold((f32::MAX, 0.0f32), |(a, b), (x0, x1)| (a.min(x0), b.max(x1)));
        let (left, wide) = (x + from.min(to), (to - from).max(0.0));
        let a = grown(Area::new(left, y, wide, high), r * 2.0).cut(&clip);
        let (x0, y0) = ((a.x * s) as i32, (a.y * s) as i32);
        let (w, h) = (((a.w * s) as i32).min(size.0 - x0), ((a.h * s) as i32).min(size.1 - y0));
        if w <= 2 || h <= 2 {
            return;
        }
        // Luz larga não tem detalhe: calcula em pontos maiores e amplia.
        let cell = ((r * s / 3.0) as i32).clamp(1, 8);
        let (cw, ch) = ((w / cell + 2) as usize, (h / cell + 2) as usize);
        let mut ink = vec![0.0f32; cw * ch];
        let full = (cell * cell * 255) as f32;
        for run in shaped[k].layout_runs() {
            for g in run.glyphs {
                let ph = g.physical((x * s, (y + run.line_y) * s), s);
                glyphs.with_pixels(fonts, ph.cache_key, Ink::rgb(255, 255, 255), |dx, dy, c| {
                    let (px, py) = (ph.x + dx - x0, ph.y + dy - y0);
                    if px >= 0 && px < w && py >= 0 && py < h {
                        ink[(py / cell) as usize * cw + (px / cell) as usize] += f32::from(c.a()) / full;
                    }
                });
            }
        }
        let reach = ((r * s) as usize / cell as usize).max(1);
        for _ in 0..2 {
            blur(&mut ink, cw, ch, reach);
        }
        let light = rgb(c[0], c[1], c[2]).map(|v| v * 255.0);
        let wide = size.0 as usize * 4;
        let step = 1.0 / cell as f32;
        let data = &mut self.pm.data_mut()[y0 as usize * wide..];
        for (py, row) in data.chunks_exact_mut(wide).take(h as usize).enumerate() {
            let fy = ((py as f32 + 0.5) * step - 0.5).max(0.0);
            let (iy, fy) = (fy as usize, fy.fract());
            for (px, dot) in row[x0 as usize * 4..].chunks_exact_mut(4).take(w as usize).enumerate() {
                let fx = ((px as f32 + 0.5) * step - 0.5).max(0.0);
                let (at, fx) = (iy * cw + fx as usize, fx.fract());
                let top = ink[at] + (ink[at + 1] - ink[at]) * fx;
                let low = ink[at + cw] + (ink[at + cw + 1] - ink[at + cw]) * fx;
                let v = ((top + (low - top) * fy) * strength).min(1.0);
                if v > 0.004 {
                    for (d, l) in dot.iter_mut().zip(light) {
                        let was = f32::from(*d);
                        *d = (was + l * v * (1.0 - was / 255.0)) as u8;
                    }
                }
            }
        }
    }

    /// Imagem quadrada tirada da capa, guardada até a música ou o tamanho mudar.
    pub(super) fn art(
        &mut self,
        app: &App,
        side: f32,
        mark: u32,
        dot: impl Fn(f32, f32, Light) -> (Light, f32),
    ) -> bool {
        let Some(img) = &app.cover else { return false };
        let n = (side * self.scale).round().max(1.0) as u32;
        let key = (app.cover_id, n, mark);
        if self.p.cover.as_ref().is_none_or(|(k, _)| *k != key) {
            let small = image::imageops::resize(&super::square(img), n, n, image::imageops::FilterType::Triangle);
            let Some(mut pm) = Pixmap::new(n, n) else { return false };
            for (i, px) in pm.data_mut().chunks_exact_mut(4).enumerate() {
                let (x, y) = (i as u32 % n, i as u32 / n);
                let c = small.get_pixel(x, y).0;
                let (c, a) = dot((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32, rgb(c[0], c[1], c[2]));
                put(px, scaled(c, a));
                px[3] = (a * 255.0).round() as u8;
            }
            self.p.cover = Some((key, pm));
        }
        true
    }

    /// Põe na tela a imagem de `art`, girada em volta do centro.
    pub(super) fn stamp(&mut self, center: (f32, f32), turn: f32) {
        let Some((_, pm)) = &self.p.cover else { return };
        let half = pm.width() as f32 / 2.0;
        let (x, y) = (center.0 * self.scale, center.1 * self.scale);
        let p = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
        let mut t = Transform::from_translate((x - half).round(), (y - half).round());
        if turn != 0.0 {
            t = Transform::from_translate(x - half, y - half).pre_concat(Transform::from_rotate_at(turn, half, half));
        }
        self.pm.draw_pixmap(0, 0, pm.as_ref(), &p, t, None);
    }

    /// Área da capa: o clique leva à tela cheia, e o mouse em cima mostra as setas.
    pub(super) fn gate(&mut self, v: &View, a: Area, r: f32, veil: Rgb) {
        if v.mouse.is_some_and(|m| a.has(m)) {
            self.pour(rounded(a, r), &paint(Some(Shader::SolidColor(color((veil, 0.62))))));
            let side = a.h.min(a.w) * 0.44;
            let icon = if v.big.is_some() { Icon::Shrink } else { Icon::Expand };
            if let Some(p) = icon.path(Area::new(a.x + (a.w - side) / 2.0, a.y + (a.h - side) / 2.0, side, side)) {
                self.fill(&p, [255; 3]);
            }
        }
        self.hits.push((a, Hit::Full));
    }

    /// Fonte da letra e ajustes, alinhados à direita. Devolve onde começam.
    pub(super) fn tag(
        &mut self,
        app: &App,
        v: &View,
        end: f32,
        line: (f32, f32),
        small: f32,
        room: f32,
        c: Rgb,
    ) -> f32 {
        let (y, h) = line;
        let gear = Area::new(end - small * 1.5, y, small * 1.5, h);
        self.sign(v, gear, Hit::Settings, Icon::Sliders, c);
        let Some((name, i, n)) = app.source_tag() else { return gear.x };
        let full = Self::key(&format!("{name} {i}/{n}"), small, false);
        let short = Self::key(&format!("{i}/{n}"), small, false);
        let k = if self.width(&full) < room { full } else { short };
        let w = self.width(&k);
        let a = Area::new(gear.x - w - small - 6.0, y, w + small + 6.0, h);
        let c = if v.mouse.is_some_and(|m| a.has(m)) { self.lit() } else { c };
        let side = small * 0.8;
        if let Some(p) = Icon::Swap.path(Area::new(a.x, y + (h - side) / 2.0, side, side)) {
            self.fill(&p, c);
        }
        let ty = y + ((h - self.height(&k)) / 2.0).round();
        self.write(&k, (a.x + small + 1.0, ty), a, (0.0, 0.0), |_| c);
        self.hits.push((a, Hit::Source));
        a.x
    }

    /// Cor do que está sob o mouse no cabeçalho: na etiqueta clara da fita, tinta escura.
    fn lit(&self) -> Rgb {
        match self.tema {
            Tema::Fita => [20, 22, 40],
            _ => [255; 3],
        }
    }

    /// Ícone solto, que clareia com o mouse em cima.
    pub(super) fn sign(&mut self, v: &View, a: Area, hit: Hit, icon: Icon, c: Rgb) {
        let side = (a.h * 0.62).min(a.w * 0.8);
        if let Some(p) = icon.path(Area::new(a.x + (a.w - side) / 2.0, a.y + (a.h - side) / 2.0, side, side)) {
            let over = v.mouse.is_some_and(|m| a.has(m));
            let lit = self.lit();
            self.fill(&p, if over { lit } else { c });
        }
        self.hits.push((a, hit));
    }

    /// Nomes, botões, fonte da letra e tempo ao lado da imagem do tema. `ink` tem as
    /// cores do título, do artista e do resto.
    pub(super) fn info(&mut self, app: &App, v: &View, a: Area, size: f32, ink: [Rgb; 3]) {
        let Some(p) = &app.player else { return };
        let small = small(size);
        let (big_h, small_h) = ((size * 1.32).round(), (small * 1.32).round());
        let end = a.x + a.w;
        let bw = (size * 1.75).round();
        // Com altura, os botões ganham uma linha só deles.
        let tall = a.h >= block(size) + bw + 4.0;
        let small_line = Self::key("0:00 / 0:00", small, false);
        // Coluna estreita: o tempo desce para uma linha própria.
        let slim = tall && a.w < bw * 3.0 + self.width(&small_line) + small * 5.5;
        let under = if slim { small_h + 3.0 } else { 0.0 };
        // E, se ainda faltar altura, o álbum dá o lugar.
        let short = slim && a.h < block(size) + bw + 6.0 + under;
        let gone = if short { small_h } else { 0.0 };
        let used = block(size) - gone + if tall { bw + 6.0 + under } else { 0.0 };
        let y = a.y + ((a.h - used) / 2.0).max(0.0).round();
        let album = if p.album.is_empty() { &p.identity } else { &p.album };
        let time = app.length().map(|len| format!("{} / {}", clock(app.position()), clock(len)));
        let time = Self::key(&time.unwrap_or_default(), small, false);
        let tw = self.width(&time);
        let toggle = if p.playing { Icon::Pause } else { Icon::Play };
        let keys = [(Hit::Previous, Icon::Previous), (Hit::Toggle, toggle), (Hit::Next, Icon::Next)];
        let (row, first) = (y + block(size) - gone + if short { 3.0 } else { 6.0 }, end - bw * 3.0);
        let (y2, y3) = (y + big_h, y + big_h + small_h);
        let (mut e1, mut e2, mut e3) = (end, end, end);
        if tall {
            for (i, (hit, icon)) in keys.into_iter().enumerate() {
                self.knob(v, Area::new(a.x + (bw + 3.0) * i as f32, row, bw, bw), hit, icon, app.accent);
            }
            let left = if slim { a.x } else { a.x + (bw + 3.0) * 3.0 };
            let ty = if slim { row + bw + 3.0 } else { row + ((bw - small_h) / 2.0).round() };
            self.write(&time, (end - tw, ty), a, (0.0, 0.0), |_| ink[2]);
            self.tag(app, v, end - tw - 4.0, (ty, small_h), small, end - tw - left - small * 3.4, ink[2]);
        } else {
            for (i, (hit, icon)) in keys.into_iter().enumerate() {
                self.knob(v, Area::new(first + bw * i as f32, y - 1.0, bw - 2.0, big_h + 1.0), hit, icon, app.accent);
            }
            e1 = first;
            e2 = self.tag(app, v, end, (y2, small_h), small, (end - a.x) * 0.45, ink[2]);
            self.write(&time, (end - tw, y3), a, (0.0, 0.0), |_| ink[2]);
            e3 = end - tw;
        }
        self.label(v, &p.title, size, true, Area::new(a.x, y, e1 - a.x - 6.0, big_h), ink[0]);
        self.label(v, &p.artist, small, false, Area::new(a.x, y2, e2 - a.x - 6.0, small_h), ink[1]);
        if !short {
            self.label(v, album, small, false, Area::new(a.x, y3, e3 - a.x - 6.0, small_h), ink[2]);
        }
    }

    /// Botão do player no estilo do tema.
    fn knob(&mut self, v: &View, a: Area, hit: Hit, icon: Icon, accent: Rgb) {
        match self.tema {
            Tema::Vinil => self.solid(v, a, hit, icon, accent, [255, 248, 236]),
            Tema::Synthwave => self.tubing(v, a, hit, icon),
            _ => self.bracket(v, a, hit, icon),
        }
    }

    /// Quanto da música já passou, de 0 a 1.
    pub(super) fn part(app: &App) -> f32 {
        app.length().map_or(0.0, |len| (app.position() / len).clamp(0.0, 1.0) as f32)
    }

    /// Pede outro quadro para a animação, só enquanto a música toca.
    pub(super) fn animate(&mut self, app: &App, per_second: u64) {
        if app.playing() {
            self.again = self.again.sooner(Again::In(Duration::from_millis(1000 / per_second)));
        }
    }
}

/// Média móvel nas duas direções.
pub fn blur(ink: &mut [f32], w: usize, h: usize, r: usize) {
    let mut line = vec![0.0; w.max(h)];
    let mut run = |ink: &mut [f32], from: usize, step: usize, n: usize| {
        let mut sum: f32 = (0..r.min(n)).map(|i| ink[from + i * step]).sum();
        for (i, l) in line[..n].iter_mut().enumerate() {
            if i + r < n {
                sum += ink[from + (i + r) * step];
            }
            if i > r {
                sum -= ink[from + (i - r - 1) * step];
            }
            *l = sum / (r * 2 + 1) as f32;
        }
        for (i, l) in line[..n].iter().enumerate() {
            ink[from + i * step] = *l;
        }
    };
    for y in 0..h {
        run(ink, y * w, 1, w);
    }
    for x in 0..w {
        run(ink, x, w, h);
    }
}
