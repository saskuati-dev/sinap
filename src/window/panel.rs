//! O que a janela faz, igual em todos os sistemas: geometria, mouse e desenho.
//!
//! Quem chama informa o cursor em pixels lógicos a partir do canto superior
//! esquerdo da janela. Durante um arraste, esse canto é o de quando o botão foi
//! apertado, mesmo que a janela já tenha andado.

use super::draw::{Again, Area, Hit, Painter, View};
use crate::core::app::{App, Order};
use crate::core::menu::Kind;
use std::time::{Duration, Instant};
use tiny_skia::Pixmap;

/// Faixa das bordas que redimensiona.
const EDGE: f32 = 6.0;
/// Depois disso sem usar a roda, a letra volta a acompanhar a música.
const ROLL_BACK: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// Um monitor na área de trabalho.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Screen {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Monitor inteiro (x, y, largura, altura); o resto pode descontar barras.
    pub whole: (i32, i32, i32, i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cursor {
    Default,
    Pointer,
    Horizontal,
    Vertical,
    /// Diagonal ↘ ou ↗.
    Down,
    Up,
}

/// Posição e tamanho na tela, com `y` contado de baixo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Drag {
    Move,
    /// Bordas puxadas: horizontal (-1 esquerda, 1 direita) e vertical (-1 de cima, 1 de baixo).
    Resize(i32, i32),
}

struct Press {
    button: Button,
    at: (f64, f64),
    hit: Option<Hit>,
    drag: Option<Drag>,
    /// Linha do tempo sendo arrastada.
    bar: Option<Area>,
    /// Canto superior esquerdo da janela na área de trabalho, ao apertar.
    origin: (f64, f64),
    start: Geometry,
    font: f64,
}

/// Em que parte da linha do tempo o cursor está, de 0 a 1.
fn along(bar: Area, at: (f64, f64)) -> f64 {
    ((at.0 - f64::from(bar.x)) / f64::from(bar.w)).clamp(0.0, 1.0)
}

/// Quanto o texto muda quando a janela muda de tamanho pela diagonal: só se largura
/// e altura forem para o mesmo lado, e na medida da que mudou menos.
fn text_growth(w: f64, h: f64) -> f64 {
    if w > 1.0 && h > 1.0 {
        w.min(h)
    } else if w < 1.0 && h < 1.0 {
        w.max(h)
    } else {
        1.0
    }
}

/// Janela puxada de `start` para `to`: largura, altura e letra. Pela diagonal a letra
/// muda primeiro, e o limite é o dela já mudada; ao contrário, a letra seguraria a
/// janela e a janela seguraria a letra.
fn resized(
    start: (i32, i32),
    to: (i32, i32),
    (font, floor): (f64, f64),
    diagonal: bool,
    least: impl Fn(f64) -> (i32, i32),
) -> (i32, i32, f64) {
    let part = |to: i32, from: i32| f64::from(to.max(1)) / f64::from(from.max(1));
    let mut size = if diagonal {
        let by = text_growth(part(to.0, start.0), part(to.1, start.1));
        ((font * by * 2.0).round() / 2.0).clamp(floor, 40.0f64.max(font))
    } else {
        font
    };
    // Estreita ou baixa demais para a letra: ela encolhe só o que faltar.
    let one = f64::from(least(floor).0) / floor;
    let tight = |size: f64| to.0 < start.0 && f64::from(to.0) < one * size || to.1 < start.1 && to.1 < least(size).1;
    while size > floor && tight(size) {
        size = (size - 0.5).max(floor);
    }
    let min = least(size);
    (to.0.max(min.0), to.1.max(min.1), size)
}

pub struct Panel {
    pub app: App,
    pub screens: Vec<Screen>,
    pub view: View,
    pub dirty: bool,
    pub wake: Option<Instant>,
    pub quit: bool,
    /// Há outro programa em tela cheia no caminho.
    pub covered: bool,
    #[cfg(unix)]
    wish: tokio::sync::watch::Sender<super::tray::Wish>,
    painter: Painter,
    /// Pixels por ponto lógico no monitor em uso.
    scale: f32,
    hits: Vec<(Area, Hit)>,
    press: Option<Press>,
    rolled: Instant,
}

impl Panel {
    pub fn new(mut app: App) -> Result<Self, String> {
        app.full = Some(false);
        #[cfg(unix)]
        let wish = {
            let (tx, rx) = tokio::sync::watch::channel(Self::wish(&app));
            tokio::spawn(super::tray::keep(app.orders(), rx));
            tx
        };
        Ok(Self {
            covered: false,
            #[cfg(unix)]
            wish,
            app,
            screens: vec![],
            view: View::default(),
            dirty: true,
            wake: None,
            quit: false,
            painter: Painter::new()?,
            scale: 1.0,
            hits: vec![],
            press: None,
            rolled: Instant::now(),
        })
    }

    #[cfg(unix)]
    fn wish(app: &App) -> super::tray::Wish {
        let p = &app.settings.now.programa;
        (p.bandeja, p.idioma.clone())
    }

    pub fn full(&self) -> bool {
        self.app.full == Some(true)
    }

    /// Não deve aparecer agora. Quem chama tira a janela da tela e volta a perguntar.
    pub fn concealed(&mut self) -> bool {
        let gone =
            self.app.concealed() || (self.covered && self.app.settings.now.janela.esconder_tela_cheia && !self.full());
        if gone {
            self.press = None;
            self.app.scrub_cancel();
            self.view.mouse = None;
            self.view.mouse_since = None;
            self.dirty = false;
            self.wake = Some(Instant::now() + Duration::from_secs(1));
        }
        gone
    }

    fn text_size(&self) -> f32 {
        self.view.big.unwrap_or(self.app.settings.now.tamanho() as f32)
    }

    pub fn geometry(&self) -> Geometry {
        let j = &self.app.settings.now.janela;
        Geometry { x: j.x, y: j.y, w: j.largura as i32, h: j.altura as i32 }
    }

    fn set_geometry(&mut self, g: Geometry) {
        let j = &mut self.app.settings.now.janela;
        (j.x, j.y, j.largura, j.altura) = (g.x, g.y, g.w as u32, g.h as u32);
        self.dirty = true;
    }

    fn save_geometry(&mut self) {
        if let Err(e) = self.app.settings.save_window() {
            self.app.say(e);
        }
    }

    /// O monitor escolhido ou, se ele não estiver ligado, o primeiro.
    pub fn chosen(&self) -> Option<usize> {
        let want = &self.app.settings.now.janela.tela;
        let named = self.screens.iter().position(|s| !want.is_empty() && s.name == *want);
        named.or((!self.screens.is_empty()).then_some(0))
    }

    /// Onde a janela deve estar neste monitor.
    pub fn fitted(&self, s: &Screen) -> Geometry {
        if self.full() {
            let (x, y, w, h) = s.whole;
            return Geometry { x: x - s.x, y: s.y + s.h - y - h, w, h };
        }
        self.placed(s)
    }

    /// Menor tamanho da janela com o tema e a letra de agora.
    fn least(&self) -> (i32, i32) {
        let now = &self.app.settings.now;
        super::draw::least(now.janela.tema(), now.tamanho(), self.scale)
    }

    /// Geometria que cabe no monitor.
    fn placed(&self, s: &Screen) -> Geometry {
        let g = self.geometry();
        let min = self.least();
        let (w, h) = (g.w.clamp(min.0, s.w.max(min.0)), g.h.clamp(min.1, s.h.max(min.1)));
        Geometry { x: g.x.clamp(0, (s.w - w).max(0)), y: g.y.clamp(0, (s.h - h).max(0)), w, h }
    }

    /// Canto superior esquerdo da janela na área de trabalho.
    pub fn corner(&self, s: &Screen) -> (f64, f64) {
        let g = self.fitted(s);
        (f64::from(s.x + g.x), f64::from(s.y + s.h - g.y - g.h))
    }

    #[cfg(unix)]
    pub fn dragging(&self) -> bool {
        self.press.as_ref().is_some_and(|p| p.drag.is_some())
    }

    /// Há um botão apertado: as posições contam a partir de onde a janela estava.
    pub fn pressed(&self) -> bool {
        self.press.is_some()
    }

    #[cfg(unix)]
    pub fn forget_press(&mut self) {
        self.press = None;
        self.app.scrub_cancel();
    }

    /// A janela foi parar neste canto por conta do sistema: vale o lugar real.
    #[cfg(unix)]
    pub fn found_at(&mut self, corner: (f64, f64)) {
        if self.full() {
            return;
        }
        let Some(s) = self.chosen().map(|i| self.screens[i].clone()) else { return };
        let (g, now) = (self.fitted(&s), self.corner(&s));
        if (now.0 - corner.0).abs() > 1.0 || (now.1 - corner.1).abs() > 1.0 {
            self.drag_to(corner, g, (f64::from(g.w) / 2.0, f64::from(g.h) / 2.0), (0.0, 0.0));
        }
    }

    /// Passagem do tempo. Chamar antes de olhar `dirty`.
    pub fn tick(&mut self) {
        #[cfg(unix)]
        self.wish.send_if_modified(|w| {
            let new = Self::wish(&self.app);
            std::mem::replace(w, new.clone()) != new
        });
        if self.view.roll != 0.0 && self.rolled.elapsed() > ROLL_BACK {
            self.view.roll = 0.0;
            self.dirty = true;
        }
    }

    /// Desenha e anota as áreas clicáveis e a hora do próximo quadro.
    pub fn draw(&mut self, w: u32, h: u32, scale: f32) -> Pixmap {
        self.scale = scale;
        // Em tela cheia o texto acompanha o monitor.
        self.view.big = self.full().then(|| (w.min(h) as f32 / 24.0).max(13.0));
        let (image, hits, again) = self.painter.draw(&self.app, &self.view, w, h, scale);
        self.hits = hits;
        self.dirty = again == Again::Now;
        self.wake = match again {
            Again::In(d) => Some(Instant::now() + d),
            _ => None,
        };
        if self.view.roll != 0.0 {
            let back = self.rolled + ROLL_BACK + Duration::from_millis(5);
            self.wake = Some(self.wake.map_or(back, |w| w.min(back)));
        }
        image
    }

    pub fn leave(&mut self) {
        self.view.mouse = None;
        self.view.mouse_since = None;
        self.app.scrub_cancel();
        // O arraste acabou sem o aviso de soltar.
        if self.press.take().is_some_and(|p| p.drag.is_some()) {
            self.save_geometry();
        }
        self.dirty = true;
    }

    /// Forma do cursor para este ponto.
    pub fn cursor(&self, at: (f64, f64)) -> Cursor {
        if self.press.as_ref().is_some_and(|p| p.bar.is_some()) {
            return Cursor::Pointer;
        }
        match self.edges(at) {
            Some(Drag::Resize(0, _)) => Cursor::Vertical,
            Some(Drag::Resize(_, 0)) => Cursor::Horizontal,
            Some(Drag::Resize(h, v)) if h == v => Cursor::Down,
            Some(Drag::Resize(..)) => Cursor::Up,
            _ if self.hit(at).is_some() => Cursor::Pointer,
            _ => Cursor::Default,
        }
    }

    fn hit(&self, at: (f64, f64)) -> Option<(Area, Hit)> {
        let at = (at.0 as f32, at.1 as f32);
        self.hits.iter().rev().find(|(a, _)| a.has(at)).copied()
    }

    /// Bordas sob o cursor.
    fn edges(&self, (x, y): (f64, f64)) -> Option<Drag> {
        if self.full() {
            return None;
        }
        let g = self.geometry();
        let side = |v: f64, len: i32| {
            if v < f64::from(EDGE) {
                -1
            } else if v >= f64::from(len) - f64::from(EDGE) {
                1
            } else {
                0
            }
        };
        let (h, v) = (side(x, g.w), side(y, g.h));
        // A linha do tempo vence as bordas de cima e de baixo; nelas, só pelos cantos.
        let below = v == 1 && self.hit((x, y)).is_none_or(|(_, h)| h != Hit::Progress);
        (h != 0 || below).then_some(Drag::Resize(h, v))
    }

    pub fn press(&mut self, at: (f64, f64), button: Button) {
        if self.press.is_some() {
            return;
        }
        let Some(s) = self.chosen().map(|i| &self.screens[i]) else { return };
        let g = self.fitted(s);
        let hit = self.hit(at);
        let bar = hit.filter(|(_, h)| *h == Hit::Progress && button == Button::Left && self.edges(at).is_none());
        let bar = bar.map(|(a, _)| a);
        self.press = Some(Press {
            button,
            at,
            hit: hit.map(|(_, h)| h),
            drag: None,
            bar,
            origin: self.corner(s),
            start: g,
            font: self.app.settings.now.tamanho(),
        });
        if let Some(bar) = bar {
            self.app.scrub_start(along(bar, at));
            self.dirty = true;
        }
    }

    pub fn motion(&mut self, at: (f64, f64)) {
        let scale = self.scale;
        // As bordas valem pelo ponto em que o botão foi apertado.
        let edges = self.edges(self.press.as_ref().map_or(at, |p| p.at));
        let Some(p) = &mut self.press else {
            self.view.mouse = Some((at.0 as f32, at.1 as f32));
            self.view.mouse_since.get_or_insert_with(Instant::now);
            self.dirty = true;
            return;
        };
        if let Some(bar) = p.bar {
            self.app.scrub_move(along(bar, at));
            self.dirty = true;
            return;
        }
        if self.app.full == Some(true) {
            return;
        }
        let (dx, dy) = (at.0 - p.at.0, at.1 - p.at.1);
        if p.drag.is_none() {
            if dx.hypot(dy) < 4.0 || p.button == Button::Middle {
                return;
            }
            let g = p.start;
            p.drag = Some(if p.button == Button::Right {
                // Botão direito: puxa o canto mais próximo.
                let side = |v: f64, len: i32| if v < f64::from(len) / 2.0 { -1 } else { 1 };
                Drag::Resize(side(p.at.0, g.w), side(p.at.1, g.h))
            } else {
                edges.unwrap_or(Drag::Move)
            });
        }
        let (drag, origin, start, font) = (p.drag.unwrap(), p.origin, p.start, p.font);
        match drag {
            Drag::Move => self.drag_to(origin, start, at, (dx, dy)),
            Drag::Resize(h, v) => {
                let (dx, dy) = (dx.round() as i32, dy.round() as i32);
                let now = &mut self.app.settings.now;
                let tema = now.janela.tema();
                let (w, height, size) = resized(
                    (start.w, start.h),
                    (start.w + dx * h, start.h + dy * v),
                    (font, tema.menor_letra()),
                    h != 0 && v != 0,
                    |size| super::draw::least(tema, size, scale),
                );
                *now.texto.tamanho_de(tema).1 = size;
                let x = if h < 0 { start.x + start.w - w } else { start.x };
                let y = if v > 0 { start.y + start.h - height } else { start.y };
                self.set_geometry(Geometry { x, y, w, h: height });
            }
        }
    }

    fn drag_to(&mut self, origin: (f64, f64), start: Geometry, at: (f64, f64), d: (f64, f64)) {
        let cursor = ((origin.0 + at.0) as i32, (origin.1 + at.1) as i32);
        let over = self
            .screens
            .iter()
            .position(|s| (s.x..s.x + s.w).contains(&cursor.0) && (s.y..s.y + s.h).contains(&cursor.1));
        let Some(s) = over.or_else(|| self.chosen()).map(|i| self.screens[i].clone()) else { return };
        let left = (origin.0 + d.0).round() as i32 - s.x;
        let top = (origin.1 + d.1).round() as i32 - s.y;
        self.app.settings.now.janela.tela = s.name;
        self.set_geometry(Geometry {
            x: left.clamp(0, (s.w - start.w).max(0)),
            y: (s.h - top - start.h).clamp(0, (s.h - start.h).max(0)),
            ..start
        });
    }

    pub fn release(&mut self, at: (f64, f64), button: Button) {
        if self.press.as_ref().is_none_or(|p| p.button != button) {
            return;
        }
        let p = self.press.take().unwrap();
        self.dirty = true;
        if p.drag.is_some() {
            return self.save_geometry();
        }
        if let Some(bar) = p.bar {
            self.app.scrub_move(along(bar, at));
            self.app.scrub_end();
            return;
        }
        if button == Button::Middle {
            return self.next_screen();
        }
        let Some((area, hit)) = self.hit(at).filter(|(_, h)| Some(*h) == p.hit) else {
            if button == Button::Right {
                self.toggle_menu(Kind::Settings);
            }
            return;
        };
        let right = button == Button::Right;
        match hit {
            Hit::Source => {
                if right {
                    self.toggle_menu(Kind::Sources);
                } else {
                    self.app.next_source(1);
                }
            }
            Hit::Row(i, dir) => {
                let kind = self.app.menu.map(|m| m.kind);
                self.app.menu_act(i, if right { -dir } else { dir });
                self.quit |= self.app.quit;
                if self.app.menu.map(|m| m.kind) != kind {
                    self.show_selected();
                }
            }
            _ if right => self.toggle_menu(Kind::Settings),
            Hit::Previous => self.app.command("Previous"),
            Hit::Toggle => self.app.command("PlayPause"),
            Hit::Next => self.app.command("Next"),
            Hit::Progress => {
                if let Some(len) = self.app.length() {
                    self.app.seek_to(len * along(area, at));
                }
            }
            Hit::Line(i) => {
                self.app.seek_to_line(i);
                self.view.roll = 0.0;
            }
            Hit::Settings => self.toggle_menu(Kind::Settings),
            Hit::Back => {
                self.app.menu_back();
                self.show_selected();
            }
            Hit::Quit => self.quit = true,
            Hit::Topic(dir) => {
                self.app.turn_topic(dir);
                self.show_selected();
            }
            Hit::Full => self.app.on_order(Order::Full),
        }
    }

    fn toggle_menu(&mut self, k: Kind) {
        self.app.toggle_menu(k);
        self.show_selected();
    }

    fn show_selected(&mut self) {
        // Abre já mostrando a linha atual.
        let row = (self.text_size() * 1.75).round();
        self.view.menu_scroll = self.app.menu.map_or(0.0, |m| m.selected.saturating_sub(1) as f32 * row);
    }

    /// Botão do meio: mesma posição relativa no próximo monitor.
    fn next_screen(&mut self) {
        let Some(at) = self.chosen() else { return };
        let (now, next) = (&self.screens[at], &self.screens[(at + 1) % self.screens.len()]);
        let ((aw, ah), (bw, bh)) = ((now.w, now.h), (next.w, next.h));
        let g = self.placed(now);
        let along = |v: i32, len: i32, a: i32, b: i32| {
            (f64::from(v) / f64::from((a - len).max(1)) * f64::from((b - len).max(0))).round() as i32
        };
        self.app.settings.now.janela.tela = next.name.clone();
        self.set_geometry(Geometry { x: along(g.x, g.w, aw, bw), y: along(g.y, g.h, ah, bh), ..g });
        self.save_geometry();
    }

    pub fn wheel(&mut self, by: f32) {
        self.dirty = true;
        if self.app.menu.is_some() {
            let row = (self.text_size() * 1.75).round();
            let most = self.app.menu_rows().len() as f32 * row;
            self.view.menu_scroll = (self.view.menu_scroll + by).clamp(0.0, most);
        } else {
            self.view.roll += by;
            self.rolled = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{resized, text_growth};
    use crate::core::settings::TEMAS;
    use crate::window::draw::least;

    #[test]
    fn any_window_can_shrink_to_the_smallest() {
        for (tema, ..) in TEMAS {
            let floor = tema.menor_letra();
            let small = least(tema, floor, 1.0);
            // Já no limite da letra grande, puxar o canto encolhe a letra e a janela.
            for font in [12.5, 24.0, 40.0] {
                let start = least(tema, font, 1.0);
                let start = (start.0.max(480), start.1.max(184));
                let got = resized(start, (10, 10), (font, floor), true, |s| least(tema, s, 1.0));
                assert_eq!(got, (small.0, small.1, floor), "{tema:?} {font}");
            }
            // Só pela lateral ou só pela altura, também.
            for to in [(10, 184), (480, 10)] {
                let got = resized((480, 184), to, (24.0, floor), false, |s| least(tema, s, 1.0));
                assert_eq!(got, (to.0.max(small.0), to.1.max(small.1), floor), "{tema:?} {to:?}");
            }
            // Enquanto couber, a letra não muda.
            let got = resized((480, 184), (400, 184), (12.5, floor), false, |s| least(tema, s, 1.0));
            assert_eq!(got, (400, 184, 12.5), "{tema:?}");
        }
    }

    #[test]
    fn text_follows_only_when_both_sides_change() {
        assert_eq!(text_growth(2.0, 1.0), 1.0);
        assert_eq!(text_growth(1.0, 0.5), 1.0);
        assert_eq!(text_growth(1.5, 0.8), 1.0);
        assert_eq!(text_growth(2.0, 1.1), 1.1);
        assert_eq!(text_growth(0.5, 0.9), 0.9);
        assert_eq!(text_growth(1.5, 1.5), 1.5);
    }
}
