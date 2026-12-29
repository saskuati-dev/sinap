//! O tema Retrô 98: janela cinza com relevo, abas e letra pixelada, como nos
//! programas do fim dos anos 90. Nada aqui é suavizado, de propósito.

use super::{Again, App, Area, Hit, Icon, Key, Scene, Topic, View, clock, t};
use crate::core::color::Rgb;
use crate::core::menu::Kind;
use std::time::Duration;
use tiny_skia::{Paint, Pixmap, PixmapPaint, Rect, Transform};

pub const FACE: Rgb = [192; 3];
pub const NAVY: Rgb = [0, 0, 128];
const WHITE: Rgb = [255; 3];
const LIGHT: Rgb = [223; 3];
const SHADE: Rgb = [128; 3];
const BLACK: Rgb = [0; 3];

/// Relevo de duas linhas: de fora para dentro, cada uma com alto/esquerda e baixo/direita.
pub type Relief = [(Rgb, Rgb); 2];
const RAISED: Relief = [(WHITE, BLACK), (LIGHT, SHADE)];
const WINDOW: Relief = [(LIGHT, BLACK), (WHITE, SHADE)];
const SUNKEN: Relief = [(SHADE, WHITE), (BLACK, LIGHT)];
const GROOVE: Relief = [(SHADE, WHITE), (FACE, FACE)];

// Ícones de ponto em ponto, como os originais.
pub const CLOSE: &[&str] = &["##    ##", " ##  ## ", "  ####  ", "   ##   ", "  ####  ", " ##  ## ", "##    ##"];
pub const GROW: &[&str] =
    &["#########", "#########", "#       #", "#       #", "#       #", "#       #", "#       #", "#########"];
pub const BACK: &[&str] =
    &["  ######", "  ######", "  #    #", "######  #", "######  #", "#    ###", "#    #  ", "######  "];
pub const TUNE: &[&str] =
    &["  #   #  ", "  #   #  ", " ###  #  ", "  #   #  ", "  #  ### ", "  #   #  ", "  #   #  ", "  #   #  "];
pub const PLAY: &[&str] = &["##      ", "####    ", "######  ", "########", "######  ", "####    ", "##      "];
pub const PAUSE: &[&str] = &["###  ###"; 7];
pub const NEXT: &[&str] =
    &["#    #   #", "##   ##  #", "###  ### #", "##########", "###  ### #", "##   ##  #", "#    #   #"];
pub const PREVIOUS: &[&str] =
    &["#   #    #", "#  ##   ##", "# ###  ###", "##########", "# ###  ###", "#  ##   ##", "#   #    #"];
const LESS: &[&str] = &["   #", "  ##", " ###", "####", " ###", "  ##", "   #"];
const MORE: &[&str] = &["#   ", "##  ", "### ", "####", "### ", "##  ", "#   "];
const CHECK: &[&str] = &["      #", "     ##", "#   ###", "## ### ", "#####  ", " ###   ", "  #    "];
const NOTE: &[&str] =
    &["    ######", "    ######", "    #    #", "    #    #", "    #    #", "  ###  ###", " #### ####", " ###  ### "];

/// Onde fica cada parte; as que não cabem somem, a começar pela barra de status.
struct Plan {
    caption: Option<Area>,
    head: Area,
    bar: Option<Area>,
    field: Option<Area>,
    status: Option<Area>,
}

fn plan(all: Area, size: f32, u: f32) -> Plan {
    let edge = 3.0 * u;
    let tall = (size * 1.45).round();
    let block = (size * 1.32).round() + (small(size) * 1.32).round() * 2.0 + 4.0 * u;
    let wide = all.w - edge * 2.0;
    let caption = (all.h >= edge * 2.0 + tall + block + 6.0 * u).then(|| Area::new(edge, edge, wide, tall));
    let top = caption.map_or(edge, |c| c.y + c.h) + 3.0 * u;
    let head = Area::new(edge + 3.0 * u, top, wide - 6.0 * u, block);
    let mut y = head.y + head.h + 4.0 * u;
    let end = all.h - edge;
    let bar_h = (size * 0.95).round();
    let bar = (end - y >= bar_h + 2.0 * u).then(|| Area::new(head.x, y, head.w, bar_h));
    if bar.is_some() {
        y += bar_h + 4.0 * u;
    }
    let low = (small(size) * 1.32).round() + 5.0 * u;
    let line = size * 1.32;
    let status = (end - y >= low + line * 2.0 + 8.0 * u).then(|| Area::new(edge, end - low, wide, low));
    let end = status.map_or(end - 2.0 * u, |s| s.y - 3.0 * u);
    let field = (end - y >= line + 4.0 * u).then(|| Area::new(head.x, y, head.w, end - y));
    Plan { caption, head, bar, field, status }
}

/// Altura com a barra de título, o cabeçalho e a linha do tempo.
pub fn least(size: f32) -> f32 {
    let u = dot(size);
    let block = (size * 1.32).round() + (small(size) * 1.32).round() * 2.0;
    (size * 1.45).round() + block + (size * 0.95).round() + 19.0 * u
}

pub fn small(size: f32) -> f32 {
    (size * 0.84).max(6.0)
}

/// Um ponto da tela antiga, em pixels lógicos.
pub fn dot(size: f32) -> f32 {
    (size / 13.0).round().max(1.0)
}

pub fn inner(a: Area, by: f32) -> Area {
    Area::new(a.x + by, a.y + by, a.w - by * 2.0, a.h - by * 2.0)
}

impl Scene<'_> {
    /// Retângulo alinhado aos pixels, sem borda borrada.
    pub(super) fn block(&mut self, a: Area, c: Rgb) {
        let at = |v: f32| (v * self.scale).round();
        let r = Rect::from_ltrb(at(a.x), at(a.y), at(a.x + a.w), at(a.y + a.h));
        let mut paint = Paint { anti_alias: false, ..Default::default() };
        paint.set_color_rgba8(c[0], c[1], c[2], 255);
        if let Some(r) = r.filter(|r| r.width() > 0.0 && r.height() > 0.0) {
            self.pm.fill_rect(r, &paint, Transform::identity(), None);
        }
    }

    pub(super) fn relief(&mut self, a: Area, r: Relief, u: f32) {
        for (i, (light, dark)) in r.into_iter().enumerate() {
            let a = inner(a, i as f32 * u);
            self.block(Area { h: u, ..a }, light);
            self.block(Area { w: u, ..a }, light);
            self.block(Area { y: a.y + a.h - u, h: u, ..a }, dark);
            self.block(Area { x: a.x + a.w - u, w: u, ..a }, dark);
        }
    }

    pub(super) fn pixels(&mut self, rows: &[&str], (x, y): (f32, f32), c: Rgb, u: f32) {
        for (j, row) in rows.iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                self.block(Area::new(x + i as f32 * u, y + j as f32 * u, u, u), c);
            }
        }
    }

    pub(super) fn pixels_in(&mut self, rows: &[&str], a: Area, c: Rgb, u: f32) {
        let wide = rows.iter().map(|r| r.len()).max().unwrap_or(0) as f32 * u;
        let at = (a.x + ((a.w - wide) / 2.0).floor(), a.y + ((a.h - rows.len() as f32 * u) / 2.0).floor());
        self.pixels(rows, at, c, u);
    }

    /// Pontos alternados, o "cinza" de quem só tinha duas cores.
    pub(super) fn checker(&mut self, a: Area, c: Rgb, u: f32) {
        for j in 0..(a.h / u) as i32 {
            for i in (j % 2..(a.w / u) as i32).step_by(2) {
                self.block(Area::new(a.x + i as f32 * u, a.y + j as f32 * u, u, u), c);
            }
        }
    }

    /// Botão em relevo; com o mouse em cima, ganha o pontilhado de foco.
    fn push(&mut self, v: &View, a: Area, hit: Hit, rows: &[&str], u: f32) {
        self.block(a, FACE);
        self.relief(a, RAISED, u);
        if v.mouse.is_some_and(|m| a.has(m)) {
            let f = inner(a, 3.0 * u);
            for i in (0..(f.w / u) as i32).step_by(2) {
                self.block(Area::new(f.x + i as f32 * u, f.y, u, u), BLACK);
                self.block(Area::new(f.x + i as f32 * u, f.y + f.h - u, u, u), BLACK);
            }
            for j in (0..(f.h / u) as i32).step_by(2) {
                self.block(Area::new(f.x, f.y + j as f32 * u, u, u), BLACK);
                self.block(Area::new(f.x + f.w - u, f.y + j as f32 * u, u, u), BLACK);
            }
        }
        self.pixels_in(rows, a, BLACK, u);
        self.hits.push((a, hit));
    }

    /// Texto numa linha, no meio da altura de `a`.
    fn put(&mut self, k: &Key, x: f32, a: Area, c: Rgb) {
        let h = self.height(k);
        self.write(k, (x, a.y + ((a.h - h) / 2.0).round()), a, (0.0, 0.0), |_| c);
    }

    pub(super) fn retro(&mut self, app: &App, v: &View, all: Area, dt: f32) {
        let size = v.big.unwrap_or(app.settings.now.tamanho() as f32);
        let (u, small) = (dot(size), small(size));
        let p = plan(all, size, u);
        self.block(all, FACE);
        self.relief(all, WINDOW, u);
        if let Some(c) = p.caption {
            self.caption(app, v, c, size, u);
        }
        if app.playing() {
            self.again = self.again.sooner(Again::In(Duration::from_millis(250)));
        }

        let below = p.head.y + p.head.h + 3.0 * u;
        let bottom = all.h - 6.0 * u;
        if app.menu.is_some() {
            // Janela baixa: o menu toma o lugar do cabeçalho também.
            let low = bottom - below < size * 13.0 || app.player.is_none();
            let y = if low { p.caption.map_or(4.0 * u, |c| c.y + c.h + 4.0 * u) } else { below };
            if !low {
                self.player(app, v, p.head, size, u);
            }
            self.sheet(app, v, Area::new(p.head.x, y, p.head.w, bottom - y), size, u);
            return self.notice(app, all, small);
        }

        if app.player.is_none() {
            let top = p.caption.map_or(4.0 * u, |c| c.y + c.h + 3.0 * u);
            let a = Area::new(p.head.x, top, p.head.w, bottom - top);
            self.block(a, WHITE);
            self.relief(a, SUNKEN, u);
            self.center(t("Nada tocando"), size, a, SHADE);
            return self.notice(app, all, small);
        }

        self.player(app, v, p.head, size, u);
        if let (Some(a), Some(len)) = (p.bar, app.length()) {
            self.relief(a, GROOVE, u);
            let room = inner(a, 2.0 * u);
            let part = (app.position() / len).clamp(0.0, 1.0) as f32;
            // Blocos inteiros, como nas barras de instalação.
            let (one, gap) = ((room.h * 0.62).round().max(2.0), 2.0 * u);
            let count = (room.w * part / (one + gap)).ceil() as i32;
            for i in 0..count {
                let b = Area::new(room.x + i as f32 * (one + gap), room.y, one, room.h);
                self.block(b.cut(&room), NAVY);
            }
            self.hits.push((a, Hit::Progress));
        }
        if let Some(a) = p.field {
            self.block(a, WHITE);
            // Campo de uma linha só: margem mais fina, para ela caber inteira.
            let rim = if a.h < size * 1.32 + 6.0 * u { 2.0 } else { 3.0 };
            self.lyrics(app, v, inner(a, rim * u), size, dt);
            self.relief(a, SUNKEN, u);
        }
        if let Some(a) = p.status {
            self.status(app, v, a, small, u);
        }
        self.notice(app, all, small);
    }

    /// Barra de título: azul que clareia para a direita, com os botões da janela.
    fn caption(&mut self, app: &App, v: &View, a: Area, size: f32, u: f32) {
        let steps = 48;
        for i in 0..steps {
            let f = i as f32 / (steps - 1) as f32;
            let c = [0, 132, 208].map(|to: i32| to as f32 * f);
            let c = [c[0] as u8, c[1] as u8, (128.0 + (208.0 - 128.0) * f) as u8];
            let w = a.w / steps as f32;
            self.block(Area::new(a.x + w * i as f32, a.y, w + 1.0, a.h), c);
        }
        self.pixels(NOTE, (a.x + 4.0 * u, a.y + ((a.h - 8.0 * u) / 2.0).round()), WHITE, u);
        let side = a.h - 4.0 * u;
        let wide = side + 2.0 * u;
        let mut x = a.x + a.w - wide - 2.0 * u;
        let y = a.y + 2.0 * u;
        self.push(v, Area::new(x, y, wide, side), Hit::Quit, CLOSE, u);
        x -= wide + 2.0 * u;
        let icon = if v.big.is_some() { BACK } else { GROW };
        self.push(v, Area::new(x, y, wide, side), Hit::Full, icon, u);
        x -= wide;
        self.push(v, Area::new(x, y, wide, side), Hit::Settings, TUNE, u);
        let name = match (&app.menu, &app.player) {
            (Some(_), _) => format!("{} - verso", app.menu_title()),
            (_, Some(p)) if !p.title.is_empty() => format!("{} - verso", p.title),
            _ => "verso".into(),
        };
        let from = a.x + 18.0 * u;
        let k = Self::key(&name, small(size).round(), true);
        self.put(&k, from, Area::new(from, a.y, x - from - 4.0 * u, a.h), WHITE);
    }

    /// Capa, nomes e botões do player.
    fn player(&mut self, app: &App, v: &View, a: Area, size: f32, u: f32) {
        let Some(p) = &app.player else { return };
        let mut x = a.x;
        let frame = Area::new(x, a.y, a.h, a.h);
        if self.dithered(app, inner(frame, 2.0 * u), u) {
            self.relief(frame, SUNKEN, u);
            if v.mouse.is_some_and(|m| frame.has(m)) {
                let art = inner(frame, 2.0 * u);
                self.checker(art, NAVY, u);
                let side = (art.h * 0.5).round();
                let icon = if v.big.is_some() { Icon::Shrink } else { Icon::Expand };
                let at = Area::new(art.x + (art.w - side) / 2.0, art.y + (art.h - side) / 2.0, side, side);
                self.block(inner(at, -3.0 * u), NAVY);
                if let Some(p) = icon.path(at) {
                    self.fill(&p, WHITE);
                }
            }
            self.hits.push((frame, Hit::Full));
            x += a.h + 6.0 * u;
        }
        let right = a.x + a.w;
        let (bw, bh) = ((size * 1.9).round(), (size * 1.7).round());
        let first = right - bw * 3.0;
        let toggle = if p.playing { PAUSE } else { PLAY };
        for (i, (hit, rows)) in
            [(Hit::Previous, PREVIOUS), (Hit::Toggle, toggle), (Hit::Next, NEXT)].into_iter().enumerate()
        {
            self.push(v, Area::new(first + bw * i as f32, a.y, bw, bh), hit, rows, u);
        }
        let small = small(size);
        let (big_h, small_h) = ((size * 1.32).round(), (small * 1.32).round());
        let y = a.y + 2.0 * u;
        let room = first - x - 6.0 * u;
        self.label(v, &p.title, size, true, Area::new(x, y, room, big_h.max(15.0 / self.scale)), BLACK);
        self.label(v, &p.artist, small, false, Area::new(x, y + big_h, room, small_h.max(15.0 / self.scale)), NAVY);
        let album = if p.album.is_empty() { &p.identity } else { &p.album };
        self.label(
            v,
            album,
            small,
            false,
            Area::new(x, y + big_h + small_h, right - x, small_h.max(15.0 / self.scale)),
            BLACK,
        );
    }

    /// Capa em poucas cores, com os pontos que enganavam o olho nos monitores antigos.
    fn dithered(&mut self, app: &App, a: Area, u: f32) -> bool {
        const BAYER: [[f32; 4]; 4] =
            [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
        /// Diferencia esta capa da comum entre as guardadas.
        const MARK: u32 = 98;
        let Some(img) = &app.cover else { return false };
        let side = (a.w * self.scale).round().max(1.0) as u32;
        let key = (app.cover_id, side, MARK);
        if self.p.cover.as_ref().is_none_or(|(k, _)| *k != key) {
            let dots = ((a.w / u) as u32).max(1);
            let small = image::imageops::resize(&super::square(img), dots, dots, image::imageops::FilterType::Triangle);
            let Some(mut pm) = Pixmap::new(side, side) else { return false };
            for (i, px) in pm.data_mut().chunks_exact_mut(4).enumerate() {
                let (x, y) = (i as u32 % side * dots / side, i as u32 / side * dots / side);
                let lift = (BAYER[y as usize % 4][x as usize % 4] + 0.5) / 16.0 - 0.5;
                let c = small.get_pixel(x, y).0;
                for (d, v) in px.iter_mut().zip(c) {
                    // Seis níveis por cor: a paleta "segura para a web".
                    *d = (((f32::from(v) / 51.0 + lift).round()).clamp(0.0, 5.0) * 51.0) as u8;
                }
                px[3] = 255;
            }
            self.p.cover = Some((key, pm));
        }
        let (_, pm) = self.p.cover.as_ref().unwrap();
        let (x, y) = ((a.x * self.scale).round() as i32, (a.y * self.scale).round() as i32);
        self.pm.draw_pixmap(x, y, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        true
    }

    /// Barra de status: fonte da letra, tempo e a alça de redimensionar.
    fn status(&mut self, app: &App, v: &View, a: Area, small: f32, u: f32) {
        let time = app.length().map(|len| format!("{} / {}", clock(app.position()), clock(len)));
        let k = Self::key(&time.unwrap_or_default(), small, false);
        let grip = 14.0 * u;
        let tw = self.width(&k) + 10.0 * u;
        let right = Area::new(a.x + a.w - grip - tw, a.y, tw, a.h);
        let left = Area::new(a.x, a.y, a.w - grip - tw - 2.0 * u, a.h);
        for pane in [left, right] {
            self.relief(pane, GROOVE, u);
        }
        self.put(&k, right.x + 5.0 * u, right, BLACK);
        if let Some((name, i, n)) = app.source_tag() {
            let over = v.mouse.is_some_and(|m| left.has(m));
            let k = Self::key(&format!("{}: {name} {i}/{n}", t("Letra")), small, false);
            self.put(&k, left.x + 5.0 * u, inner(left, 2.0 * u), if over { [0, 0, 255] } else { BLACK });
            self.hits.push((left, Hit::Source));
        }
        for i in 0..3 {
            for j in 0..=(i * 4 + 2) {
                let (x, y) = (a.x + a.w - (j as f32 + 1.0) * u, a.y + a.h - ((i * 4 + 2 - j) as f32 + 1.0) * u);
                self.block(Area::new(x, y, u, u), SHADE);
                self.block(Area::new(x, y - u, u, u), WHITE);
            }
        }
    }

    /// Ajustes numa folha com abas, e o botão OK embaixo.
    fn sheet(&mut self, app: &App, v: &View, a: Area, size: f32, u: f32) {
        let small = small(size);
        let ok_h = (size * 1.65).round();
        let tab_h = (size * 1.6).round();
        let mut page = Area { h: a.h - ok_h - 4.0 * u, ..a };
        if let Some(now) = app.menu_topic() {
            page = Area { y: a.y + tab_h, h: page.h - tab_h, ..page };
            self.relief(page, RAISED, u);
            self.tabs(v, now, Area { h: tab_h, ..a }, small, u);
        } else {
            self.relief(page, RAISED, u);
        }

        // OK volta, ou fecha os ajustes.
        let ok = Area::new(a.x + a.w - (size * 5.5).round(), a.y + a.h - ok_h, (size * 5.5).round(), ok_h);
        self.push(v, ok, Hit::Back, &[], u);
        let k = Self::key("OK", small, false);
        let w = self.width(&k);
        self.put(&k, (ok.x + (ok.w - w) / 2.0).round(), ok, BLACK);

        let mut list = inner(page, 4.0 * u);
        let rows = app.menu_rows();
        if rows.is_empty() {
            return self.center(t("Nenhuma letra encontrada ainda"), size, list, SHADE);
        }
        let rh = (size * 1.75).round();
        let most = (rows.len() as f32 * rh - list.h).max(0.0);
        let from = v.menu_scroll.clamp(0.0, most).round();
        if most > 0.0 {
            // Barra de rolagem com trilho pontilhado.
            let w = 13.0 * u;
            let rail = Area::new(list.x + list.w - w, list.y, w, list.h);
            self.block(rail, WHITE);
            self.checker(rail, FACE, u);
            let h = (list.h * list.h / (list.h + most)).max(12.0 * u).round();
            let thumb = Area { y: (rail.y + (rail.h - h) * from / most).round(), h, ..rail };
            self.block(thumb, FACE);
            self.relief(thumb, RAISED, u);
            list.w -= w + 2.0 * u;
        }
        let settings = app.menu.is_some_and(|m| m.kind != Kind::Sources);
        for (i, r) in rows.iter().enumerate() {
            let line = Area::new(list.x, list.y + i as f32 * rh - from, list.w, rh);
            // Só linhas inteiras: metade de um botão não se desenha bem.
            if line.y < list.y - 0.5 || line.y + line.h > list.y + list.h + 0.5 {
                continue;
            }
            let over = v.mouse.is_some_and(|m| line.has(m));
            let c = if over { WHITE } else { BLACK };
            if over {
                self.block(line, NAVY);
            }
            self.hits.push((line, Hit::Row(i, 1)));
            let mut x = line.x + 4.0 * u;
            let mut end = line.x + line.w - 4.0 * u;
            let on = r.value == t("ligado");
            if settings && !r.action && (on || r.value == t("desligado")) {
                let side = 13.0 * u;
                let b = Area::new(x, line.y + ((rh - side) / 2.0).round(), side, side);
                self.block(b, WHITE);
                self.relief(b, SUNKEN, u);
                if on {
                    self.pixels(CHECK, (b.x + 3.0 * u, b.y + 3.0 * u), BLACK, u);
                }
                x += side + 6.0 * u;
            } else {
                let k = Self::key(&r.value, small, r.current);
                let vw = self.width(&k);
                if settings && !r.action {
                    let (bw, bh) = ((size * 1.15).round(), rh - 5.0 * u);
                    let y = line.y + (2.0 * u).round();
                    self.push(v, Area::new(end - bw, y, bw, bh), Hit::Row(i, 1), MORE, u);
                    let left = Area::new(end - bw * 2.0 - vw - 10.0 * u, y, bw, bh);
                    self.push(v, left, Hit::Row(i, -1), LESS, u);
                    end -= bw + 5.0 * u;
                }
                self.put(&k, (end - vw).round(), line, c);
                end -= vw + 8.0 * u;
            }
            let k = Self::key(&r.label, small, r.current);
            self.put(&k, x, Area { x, w: end - x, ..line }, c);
        }
    }

    fn tabs(&mut self, v: &View, now: Topic, a: Area, small: f32, u: f32) {
        let keys = Topic::ALL.map(|t| Self::key(t.label(), small, false));
        let wide: Vec<f32> = keys.iter().map(|k| self.width(k).ceil()).collect();
        let sum: f32 = wide.iter().sum();
        let at = Topic::ALL.iter().position(|t| *t == now).unwrap_or(0) as i32;
        // Idiomas de palavras longas: menos folga, mas todas as abas.
        let pad = ((a.w - 4.0 * u - sum) / 8.0).clamp(2.0 * u, 8.0 * u).floor();
        let mut x = a.x + 2.0 * u;
        for (i, k) in keys.iter().enumerate() {
            let chosen = i as i32 == at;
            // A aba da frente é maior e se emenda com a folha.
            let (up, side) = if chosen { (0.0, 2.0 * u) } else { (2.0 * u, 0.0) };
            let tab = Area::new(x - side, a.y + up, wide[i] + pad * 2.0 + side * 2.0, a.h - up);
            let low = tab.h + if chosen { 2.0 * u } else { 0.0 };
            self.block(Area { x: tab.x + u, w: tab.w - 2.0 * u, h: low, ..tab }, FACE);
            self.block(Area::new(tab.x + 2.0 * u, tab.y, tab.w - 4.0 * u, u), WHITE);
            self.block(Area::new(tab.x + u, tab.y + u, u, u), WHITE);
            self.block(Area::new(tab.x, tab.y + 2.0 * u, u, low - 2.0 * u), WHITE);
            self.block(Area::new(tab.x + tab.w - 2.0 * u, tab.y + u, u, low - u), SHADE);
            self.block(Area::new(tab.x + tab.w - u, tab.y + 2.0 * u, u, low - 2.0 * u), BLACK);
            let over = !chosen && v.mouse.is_some_and(|m| tab.has(m));
            self.put(k, (x + pad).round(), tab, if over { [0, 0, 255] } else { BLACK });
            self.hits.push((tab, Hit::Topic(i as i32 - at)));
            x += wide[i] + pad * 2.0;
        }
    }

    /// Balão amarelo das dicas.
    pub(super) fn tip(&mut self, a: Area) {
        self.block(a, BLACK);
        self.block(inner(a, 1.0), [255, 255, 225]);
    }

    /// Faixa azul atrás do verso cantado, como texto selecionado.
    pub(super) fn select(&mut self, a: Area) {
        self.block(a, NAVY);
    }
}
