//! Abrir o Sinap junto com o sistema. O que vale é o registro do próprio sistema,
//! e não o config.toml: lá também dá para ligar e desligar.

use super::update::program;

#[cfg(unix)]
fn file() -> Option<std::path::PathBuf> {
    dirs::config_dir().map(|d| d.join("autostart/sinap.desktop"))
}

/// Troca o registro do nome antigo pelo novo, se havia um.
#[cfg(unix)]
pub fn bring() {
    let Some(old) = file().map(|f| f.with_file_name("verso.desktop")) else { return };
    let Ok(text) = std::fs::read_to_string(&old) else { return };
    if hidden(&text) || on() || set(true).is_ok() {
        let _ = std::fs::remove_file(old);
    }
}

/// As telas de ajustes do sistema desligam com `Hidden`, sem apagar o arquivo.
#[cfg(unix)]
fn hidden(text: &str) -> bool {
    text.lines().any(|l| l.trim() == "Hidden=true")
}

/// Linha `Exec`, com o caminho entre aspas como a especificação pede.
#[cfg(unix)]
fn entry(program: &str) -> String {
    let mut path = String::new();
    for c in program.chars() {
        match c {
            '"' | '`' | '$' => path.extend(["\\\\", &c.to_string()]),
            '\\' => path += "\\\\\\\\",
            '%' => path += "%%",
            c => path.push(c),
        }
    }
    format!("[Desktop Entry]\nType=Application\nName=Sinap\nIcon=sinap\nExec=\"{path}\" --janela\nTerminal=false\n")
}

#[cfg(unix)]
pub fn on() -> bool {
    file().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|t| !hidden(&t))
}

#[cfg(unix)]
pub fn set(on: bool) -> std::io::Result<()> {
    let file = file().ok_or(std::io::ErrorKind::NotFound)?;
    if !on {
        return std::fs::remove_file(file);
    }
    let program = program().ok_or(std::io::ErrorKind::NotFound)?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, entry(&program.to_string_lossy()))
}

#[cfg(windows)]
const KEY: windows::core::PCWSTR = windows::core::w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
#[cfg(windows)]
const NAME: windows::core::PCWSTR = windows::core::w!("Sinap");
#[cfg(windows)]
const OLD_NAME: windows::core::PCWSTR = windows::core::w!("Verso");

/// Troca o registro do nome antigo pelo novo, se havia um.
#[cfg(windows)]
pub fn bring() {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteKeyValueW};
    if exists(OLD_NAME) && (on() || set(true).is_ok()) {
        // SAFETY: nomes constantes.
        let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, OLD_NAME) };
    }
}

#[cfg(windows)]
fn exists(name: windows::core::PCWSTR) -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    // SAFETY: só pergunta se o valor existe.
    unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, name, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

#[cfg(windows)]
pub fn on() -> bool {
    exists(NAME)
}

#[cfg(windows)]
pub fn set(on: bool) -> std::io::Result<()> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW};
    let r = if on {
        let program = program().ok_or(std::io::ErrorKind::NotFound)?;
        let line: Vec<u16> = format!("\"{}\" --janela\0", program.display()).encode_utf16().collect();
        // SAFETY: `line` vive até o fim da chamada, e o tamanho é o dela em bytes.
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, KEY, NAME, REG_SZ.0, Some(line.as_ptr().cast()), line.len() as u32 * 2)
        }
    } else {
        // SAFETY: nomes constantes.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, NAME) }
    };
    r.ok().map_err(|e| std::io::Error::other(e.message()))
}

#[cfg(all(test, unix))]
mod tests {
    #[test]
    fn quotes_the_program_path() {
        let e = super::entry("/a b/100%/v$1");
        assert!(e.contains("Exec=\"/a b/100%%/v\\\\$1\" --janela\n"), "{e}");
    }
}
