//! Janela flutuante: fica sobre as outras e não rouba o teclado.

#[cfg(windows)]
mod backdrop;
mod draw;
#[cfg(any(windows, test))]
mod lens;
mod panel;
#[cfg(unix)]
mod wayland;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use wayland::run;
#[cfg(windows)]
pub use windows::{complain, run};

/// Fundo típico atrás do texto, para a cor da capa. Sobre algo mais claro, quem
/// garante a leitura é a sombra do texto.
const BEHIND: [u8; 3] = [51; 3];

/// Quem tem este nome no barramento é a janela aberta.
#[cfg(unix)]
const BUS_NAME: &str = "io.github.saskuati_dev.Verso";

type Failure = Box<dyn std::error::Error>;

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
