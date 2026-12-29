//! Janela flutuante: fica sobre as outras e não rouba o teclado.

mod aero;
#[cfg(windows)]
mod backdrop;
mod draw;
mod ink;
#[cfg(any(windows, test))]
mod lens;
mod panel;
mod sound;
#[cfg(unix)]
mod tray;
#[cfg(unix)]
mod wayland;
#[cfg(windows)]
mod windows;
#[cfg(unix)]
mod x11;

#[cfg(windows)]
pub use windows::{complain, run};

/// Fundo típico atrás do texto, para a cor da capa. Sobre algo mais claro, quem
/// garante a leitura é a sombra do texto.
const BEHIND: [u8; 3] = [51; 3];

/// Quem tem este nome no barramento é a janela aberta.
#[cfg(unix)]
const BUS_NAME: &str = "io.github.saskuati_dev.Verso";

type Failure = Box<dyn std::error::Error>;

/// Wayland quando o ambiente deixa a janela flutuar; senão, X11 (é o caso do GNOME).
#[cfg(unix)]
pub async fn run(pinned: Option<String>) -> Result<(), Failure> {
    let bus = only_one().await?;
    match wayland::connect() {
        Ok(desk) => wayland::run(pinned, &bus, desk).await,
        Err(_) if std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty()) => x11::run(pinned, &bus).await,
        Err(e) => Err(e),
    }
}

/// Garante uma janela só; vale enquanto o valor devolvido existir.
#[cfg(unix)]
async fn only_one() -> Result<zbus::Connection, Failure> {
    let bus = zbus::Connection::session().await?;
    let flags = zbus::fdo::RequestNameFlags::DO_NOT_QUEUE;
    match bus.request_name_with_flags(BUS_NAME, flags).await {
        Ok(_) => Ok(bus),
        Err(_) => Err(crate::core::lang::t("A janela do verso já está aberta.").into()),
    }
}
