//! Janela no X11, e no GNOME pela camada X11 (Xwayland), já que ele não deixa
//! aplicativos Wayland escolherem onde ficar nem ficarem sobre os outros.

use super::panel::{Button, Cursor, Geometry, Panel, Screen};
use super::{BUS_NAME, Failure};
use crate::core::app::App;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::io::{Interest, unix::AsyncFd};
use x11rb::connection::Connection;
use x11rb::cursor::Handle as Cursors;
use x11rb::image::{BitsPerPixel, Image, ImageOrder, ScanlinePad};
use x11rb::properties::{WmHints, WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::Event;
use x11rb::protocol::randr::{ConnectionExt as _, NotifyMask};
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// Intervalo mínimo entre quadros.
const FRAME: Duration = Duration::from_millis(15);

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        UTF8_STRING,
        WM_PROTOCOLS,
        WM_DELETE_WINDOW,
        _MOTIF_WM_HINTS,
        _NET_WM_NAME,
        _NET_WM_STATE,
        _NET_WM_STATE_ABOVE,
        _NET_WM_STATE_BELOW,
        _NET_WM_STATE_FULLSCREEN,
        _NET_ACTIVE_WINDOW,
        _NET_WM_STATE_STICKY,
        _NET_WM_STATE_SKIP_TASKBAR,
        _NET_WM_STATE_SKIP_PAGER,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_UTILITY,
        _NET_WM_WINDOW_TYPE_NORMAL,
        _KDE_NET_WM_BLUR_BEHIND_REGION,
    }
}

struct Window {
    conn: RustConnection,
    root: u32,
    id: u32,
    depth: u8,
    gc: u32,
    atoms: Atoms,
    cursors: Cursors,
    loaded: HashMap<&'static str, u32>,
    cursor: Option<Cursor>,
    /// Pixels do X por pixel lógico.
    scale: f64,
    /// Último lugar e tamanho pedidos, em pixels do X.
    asked: Option<(i32, i32, u32, u32)>,
    top: Option<bool>,
    full: bool,
    looked: Instant,
    /// Canto da janela quando o botão foi apertado.
    held: Option<(f64, f64)>,
    panel: Panel,
}

pub async fn run(pinned: Option<String>, bus: &zbus::Connection) -> Result<(), Failure> {
    let (conn, screen) = x11rb::connect(None)?;
    let (app, mut events) = App::new(super::BEHIND, pinned)?;
    let mut win = Window::open(conn, screen, Panel::new(app)?)?;
    // SAFETY: `win` vive mais que `fd`, então o descritor continua aberto.
    let fd = std::os::fd::AsRawFd::as_raw_fd(win.conn.stream());
    let fd = unsafe { std::os::fd::BorrowedFd::borrow_raw(fd) };
    let fd = unsafe { AsyncFd::register_with_interest(fd, Interest::READABLE) }.map_err(|e| e.to_string())?;
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let mut last = Instant::now() - FRAME;
    loop {
        while let Some(e) = win.conn.poll_for_event()? {
            win.event(e)?;
        }
        win.panel.tick();
        if win.panel.dirty && last.elapsed() >= FRAME {
            last = Instant::now();
            win.update()?;
        }
        if win.panel.quit || win.panel.app.quit {
            // Solta o nome já, para a versão nova poder abrir.
            let _ = bus.release_name(BUS_NAME).await;
            return Ok(());
        }
        win.conn.flush()?;
        let wake = if win.panel.dirty { Some(last + FRAME) } else { win.panel.wake };
        let wake = wake.unwrap_or_else(|| Instant::now() + Duration::from_secs(60));
        tokio::select! {
            ready = fd.readable() => {
                let mut ready = ready?;
                // Só dorme de novo depois de ler tudo o que chegou.
                match win.conn.poll_for_event()? {
                    Some(e) => win.event(e)?,
                    None => ready.clear_ready(),
                }
            }
            Some(e) = events.recv() => {
                win.panel.app.on_event(e);
                win.panel.dirty = true;
            }
            u = win.panel.app.next_lyrics() => {
                win.panel.app.on_lyrics(u);
                win.panel.dirty = true;
            }
            _ = tokio::time::sleep_until(wake.into()) => {
                win.panel.wake = None;
                win.panel.dirty = true;
            }
            _ = tokio::signal::ctrl_c() => return Ok(()),
            _ = term.recv() => return Ok(()),
        }
    }
}

/// Visual com transparência ou, sem um, o comum da tela.
fn visual(s: &x11rb::protocol::xproto::Screen) -> (u8, u32) {
    let clear = s.allowed_depths.iter().filter(|d| d.depth == 32).flat_map(|d| &d.visuals);
    clear
        .filter(|v| v.class == VisualClass::TRUE_COLOR && v.red_mask == 0xff_0000)
        .map(|v| (32, v.visual_id))
        .next()
        .unwrap_or((s.root_depth, s.root_visual))
}

impl Window {
    fn open(conn: RustConnection, screen: usize, panel: Panel) -> Result<Self, Failure> {
        let atoms = Atoms::new(&conn)?.reply()?;
        let db = x11rb::resource_manager::new_from_default(&conn)?;
        let dpi = db.get_value::<f64>("Xft.dpi", "").ok().flatten().unwrap_or(96.0);
        let cursors = Cursors::new(&conn, screen, &db)?.reply()?;
        let s = &conn.setup().roots[screen];
        let (root, (depth, visual)) = (s.root, visual(s));
        let (id, gc, colors) = (conn.generate_id()?, conn.generate_id()?, conn.generate_id()?);
        conn.create_colormap(ColormapAlloc::NONE, colors, root, visual)?;
        let look = CreateWindowAux::new().colormap(colors).border_pixel(0).bit_gravity(Gravity::NORTH_WEST).event_mask(
            EventMask::EXPOSURE
                | EventMask::BUTTON_PRESS
                | EventMask::BUTTON_RELEASE
                | EventMask::POINTER_MOTION
                | EventMask::ENTER_WINDOW
                | EventMask::LEAVE_WINDOW,
        );
        conn.create_window(depth, id, root, 0, 0, 1, 1, 0, WindowClass::INPUT_OUTPUT, visual, &look)?;
        conn.create_gc(gc, id, &CreateGCAux::new())?;
        let set = |p: Atom, kind: AtomEnum, v: &[u32]| conn.change_property32(PropMode::REPLACE, id, p, kind, v);
        set(atoms.WM_PROTOCOLS, AtomEnum::ATOM, &[atoms.WM_DELETE_WINDOW])?;
        set(atoms._NET_WM_WINDOW_TYPE, AtomEnum::ATOM, &[atoms._NET_WM_WINDOW_TYPE_UTILITY])?;
        // Sem barra de título: só o campo das decorações vale, e está zerado.
        conn.change_property32(PropMode::REPLACE, id, atoms._MOTIF_WM_HINTS, atoms._MOTIF_WM_HINTS, &[2, 0, 0, 0, 0])?;
        conn.change_property8(PropMode::REPLACE, id, atoms._NET_WM_NAME, atoms.UTF8_STRING, b"Verso")?;
        conn.change_property8(PropMode::REPLACE, id, AtomEnum::WM_NAME, AtomEnum::STRING, b"Verso")?;
        conn.change_property8(PropMode::REPLACE, id, AtomEnum::WM_CLASS, AtomEnum::STRING, b"verso\0verso\0")?;
        // Não quer o teclado.
        WmHints { input: Some(false), ..WmHints::new() }.set(&conn, id)?;
        conn.randr_select_input(root, NotifyMask::SCREEN_CHANGE | NotifyMask::CRTC_CHANGE)?;
        // O KWin anuncia o desfoque na janela raiz.
        let blur = conn.list_properties(root)?.reply()?.atoms.contains(&atoms._KDE_NET_WM_BLUR_BEHIND_REGION);
        let mut w = Self {
            conn,
            root,
            id,
            depth,
            gc,
            atoms,
            cursors,
            loaded: HashMap::new(),
            cursor: None,
            scale: (dpi / 96.0).clamp(1.0, 4.0),
            asked: None,
            top: None,
            full: false,
            looked: Instant::now(),
            held: None,
            panel,
        };
        w.panel.view.blur = blur;
        w.screens()?;
        Ok(w)
    }

    fn screens(&mut self) -> Result<(), Failure> {
        let list = self.conn.randr_get_monitors(self.root, true)?.reply()?.monitors;
        let px = |v: i32| (f64::from(v) / self.scale).round() as i32;
        let mut out = vec![];
        for m in list {
            let name = self.conn.get_atom_name(m.name)?.reply()?.name;
            let (x, y, w, h) = (px(m.x.into()), px(m.y.into()), px(m.width.into()), px(m.height.into()));
            out.push(Screen { name: String::from_utf8_lossy(&name).into_owned(), x, y, w, h, whole: (x, y, w, h) });
        }
        if out.is_empty() {
            let g = self.conn.get_geometry(self.root)?.reply()?;
            let (w, h) = (px(g.width.into()), px(g.height.into()));
            out.push(Screen { w, h, whole: (0, 0, w, h), ..Screen::default() });
        }
        self.panel.screens = out;
        self.panel.dirty = true;
        Ok(())
    }

    fn event(&mut self, e: Event) -> Result<(), Failure> {
        let local = |x: i16, y: i16, corner: (f64, f64), scale: f64| {
            ((f64::from(x) - corner.0) / scale, (f64::from(y) - corner.1) / scale)
        };
        match e {
            Event::Expose(_) => self.panel.dirty = true,
            Event::ClientMessage(m) if m.data.as_data32()[0] == self.atoms.WM_DELETE_WINDOW => self.panel.quit = true,
            Event::RandrScreenChangeNotify(_) | Event::RandrNotify(_) => self.screens()?,
            Event::ButtonPress(b) => {
                let button = match b.detail {
                    1 => Button::Left,
                    2 => Button::Middle,
                    3 => Button::Right,
                    4 | 5 => {
                        self.panel.wheel(if b.detail == 4 { -28.0 } else { 28.0 });
                        return Ok(());
                    }
                    _ => return Ok(()),
                };
                if self.held.is_none() {
                    // O gerenciador de janelas pode ter posto a janela em outro lugar.
                    let corner = (f64::from(b.root_x - b.event_x), f64::from(b.root_y - b.event_y));
                    self.held = Some(corner);
                    self.panel.found_at((corner.0 / self.scale, corner.1 / self.scale));
                }
                self.panel.press(local(b.root_x, b.root_y, self.held.unwrap_or_default(), self.scale), button);
            }
            Event::ButtonRelease(b) => {
                let button = match b.detail {
                    1 => Button::Left,
                    2 => Button::Middle,
                    3 => Button::Right,
                    _ => return Ok(()),
                };
                let at = local(b.root_x, b.root_y, self.held.unwrap_or_default(), self.scale);
                self.panel.release(at, button);
                if !self.panel.pressed() {
                    self.held = None;
                }
            }
            Event::MotionNotify(m) => {
                let at = match self.held {
                    Some(corner) => local(m.root_x, m.root_y, corner, self.scale),
                    None => local(m.event_x, m.event_y, (0.0, 0.0), self.scale),
                };
                self.panel.motion(at);
                if self.held.is_none() {
                    self.point_cursor(at)?;
                }
            }
            // Com um botão apertado o mouse continua sendo da janela.
            Event::EnterNotify(m) if self.held.is_none() => {
                let at = local(m.event_x, m.event_y, (0.0, 0.0), self.scale);
                self.panel.motion(at);
                self.point_cursor(at)?;
            }
            Event::LeaveNotify(m) if self.held.is_none() && m.mode == NotifyMode::NORMAL => self.panel.leave(),
            _ => {}
        }
        Ok(())
    }

    fn point_cursor(&mut self, at: (f64, f64)) -> Result<(), Failure> {
        let c = self.panel.cursor(at);
        if self.cursor.replace(c) == Some(c) {
            return Ok(());
        }
        let name = match c {
            Cursor::Default => "left_ptr",
            Cursor::Pointer => "hand2",
            Cursor::Horizontal => "sb_h_double_arrow",
            Cursor::Vertical => "sb_v_double_arrow",
            Cursor::Down => "bottom_right_corner",
            Cursor::Up => "bottom_left_corner",
        };
        let id = match self.loaded.get(name) {
            Some(id) => *id,
            None => {
                let id = self.cursors.load_cursor(&self.conn, name)?;
                self.loaded.insert(name, id);
                id
            }
        };
        self.conn.change_window_attributes(self.id, &ChangeWindowAttributesAux::new().cursor(id))?;
        Ok(())
    }

    /// Sobre as outras janelas ou embaixo delas.
    fn stack(&mut self, top: bool) -> Result<(), Failure> {
        let first = self.top.is_none();
        if self.top.replace(top) == Some(top) {
            return Ok(());
        }
        let a = &self.atoms;
        let (yes, no) = if top {
            (a._NET_WM_STATE_ABOVE, a._NET_WM_STATE_BELOW)
        } else {
            (a._NET_WM_STATE_BELOW, a._NET_WM_STATE_ABOVE)
        };
        if first {
            let all = [yes, a._NET_WM_STATE_STICKY, a._NET_WM_STATE_SKIP_TASKBAR, a._NET_WM_STATE_SKIP_PAGER];
            self.conn.change_property32(PropMode::REPLACE, self.id, a._NET_WM_STATE, AtomEnum::ATOM, &all)?;
            return Ok(());
        }
        self.ask(false, no)?;
        self.ask(true, yes)
    }

    /// Com a janela aberta, quem muda o estado é o gerenciador de janelas.
    fn ask(&self, on: bool, state: Atom) -> Result<(), Failure> {
        let m = ClientMessageEvent::new(32, self.id, self.atoms._NET_WM_STATE, [on.into(), state, 0, 1, 0]);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        self.conn.send_event(false, self.root, mask, m)?;
        Ok(())
    }

    fn kind(&self, kind: Atom) -> Result<(), Failure> {
        let p = self.atoms._NET_WM_WINDOW_TYPE;
        self.conn.change_property32(PropMode::REPLACE, self.id, p, AtomEnum::ATOM, &[kind])?;
        Ok(())
    }

    /// A janela em uso está em tela cheia? (No GNOME só dá para saber dos programas X11.)
    fn covered(&self) -> Result<bool, Failure> {
        let a = &self.atoms;
        let ask = |w, p, kind| self.conn.get_property(false, w, p, kind, 0, 64);
        let active = ask(self.root, a._NET_ACTIVE_WINDOW, AtomEnum::WINDOW)?.reply()?;
        let Some(w) = active.value32().and_then(|mut v| v.next()).filter(|w| *w != 0 && *w != self.id) else {
            return Ok(false);
        };
        // A janela pode ter acabado de fechar.
        let Ok(state) = ask(w, a._NET_WM_STATE, AtomEnum::ATOM)?.reply() else { return Ok(false) };
        Ok(state.value32().is_some_and(|mut v| v.any(|s| s == a._NET_WM_STATE_FULLSCREEN)))
    }

    fn update(&mut self) -> Result<(), Failure> {
        if !self.panel.app.settings.now.janela.esconder_tela_cheia {
            self.panel.covered = false;
        } else if self.looked.elapsed() > Duration::from_millis(900) {
            self.looked = Instant::now();
            self.panel.covered = self.covered()?;
        }
        if self.panel.concealed() {
            if self.asked.take().is_some() {
                self.conn.unmap_window(self.id)?;
                self.kind(self.atoms._NET_WM_WINDOW_TYPE_UTILITY)?;
                (self.top, self.full, self.held) = (None, false, None);
            }
            return Ok(());
        }
        let Some(s) = self.panel.chosen().map(|i| self.panel.screens[i].clone()) else { return Ok(()) };
        let g = self.panel.fitted(&s);
        self.stack(self.panel.app.settings.now.janela.sempre_visivel)?;
        let image = self.panel.draw(g.w as u32, g.h as u32, self.scale as f32);
        let (w, h) = (image.width(), image.height());
        let first = self.asked.is_none();
        let full = self.panel.full();
        if self.full && !full {
            self.ask(false, self.atoms._NET_WM_STATE_FULLSCREEN)?;
            self.kind(self.atoms._NET_WM_WINDOW_TYPE_UTILITY)?;
        }
        self.place(&s, g, (w, h))?;
        if first {
            self.conn.map_window(self.id)?;
        }
        if full && !self.full {
            // O GNOME só deixa janelas comuns em tela cheia.
            self.kind(self.atoms._NET_WM_WINDOW_TYPE_NORMAL)?;
            self.ask(true, self.atoms._NET_WM_STATE_FULLSCREEN)?;
        }
        self.full = full;
        let mut data = image.take();
        for p in data.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        let image = Image::new(
            w as u16,
            h as u16,
            ScanlinePad::Pad32,
            self.depth,
            BitsPerPixel::B32,
            ImageOrder::LsbFirst,
            data.into(),
        )?;
        image.native(self.conn.setup())?.put(&self.conn, self.id, self.gc, 0, 0)?;
        Ok(())
    }

    fn place(&mut self, s: &Screen, g: Geometry, (w, h): (u32, u32)) -> Result<(), Failure> {
        let px = |v: i32| (f64::from(v) * self.scale).round() as i32;
        let now = (px(s.x + g.x), px(s.y + s.h - g.y - g.h), w, h);
        if self.panel.view.blur {
            let area: &[u32] = &[0, 0, w, h];
            let area =
                if self.panel.app.settings.now.janela.fosco() && !self.panel.full() { area } else { &[0, 0, 1, 1] };
            let p = self.atoms._KDE_NET_WM_BLUR_BEHIND_REGION;
            self.conn.change_property32(PropMode::REPLACE, self.id, p, AtomEnum::CARDINAL, area)?;
        }
        let old = self.asked.replace(now);
        if old == Some(now) {
            return Ok(());
        }
        let hints = WmSizeHints {
            position: Some((WmSizeHintsSpecification::UserSpecified, now.0, now.1)),
            size: Some((WmSizeHintsSpecification::UserSpecified, w as i32, h as i32)),
            ..WmSizeHints::new()
        };
        hints.set_normal_hints(&self.conn, self.id)?;
        let to = ConfigureWindowAux::new().x(now.0).y(now.1).width(w).height(h);
        self.conn.configure_window(self.id, &to)?;
        Ok(())
    }
}
