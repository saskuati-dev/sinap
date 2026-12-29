//! Atualização pelo GitHub: procura a última versão, baixa, confere e troca o programa.

use super::lang::{t, tf};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

/// O Sinap se chamava Verso até a 0.7: a atualização vale com os dois nomes.
const NAMES: [&str; 2] = ["sinap", "verso"];
const REPOS: [&str; 2] = ["https://github.com/saskuati-dev/sinap/", "https://github.com/saskuati-dev/verso/"];
/// Pelo número, que continua o mesmo quando o repositório muda de nome. Só muda em compilações de teste.
const API: &str = match option_env!("VERSO_TESTE_API") {
    Some(url) => url,
    None => "https://api.github.com/repositories/1507499190/releases/latest",
};
const TESTING: bool = option_env!("VERSO_TESTE_API").is_some();
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const MAX_BYTES: usize = 150 << 20;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// Como este programa foi instalado, o que decide como trocá-lo.
#[derive(Debug, PartialEq)]
enum Install {
    /// Arquivo que é o próprio pacote (`.exe` ou AppImage).
    Whole(PathBuf),
    /// Executável solto, tirado do `.tar.gz`.
    #[cfg_attr(windows, allow(dead_code))]
    Binary(PathBuf),
    /// Instalado pelo sistema, ou em pasta sem permissão: só avisa.
    System,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Já é a última.
    Latest,
    /// Trocado; vale ao abrir de novo.
    Installed(String),
    /// Há uma nova, mas não foi instalada.
    Available(String),
}

impl Outcome {
    pub fn text(&self) -> String {
        match self {
            Self::Latest => tf("Você já tem a última versão ({})", &[&CURRENT]),
            Self::Installed(v) => tf("Sinap {} instalado. Vale quando abrir de novo", &[v]),
            Self::Available(v) => match install() {
                Install::System => tf("Sinap {} disponível em {}", &[v, &format!("{}releases", REPOS[0])]),
                _ => tf("Sinap {} disponível. Instale pelos ajustes", &[v]),
            },
        }
    }
}

/// Versão já instalada por este processo, que continua rodando a antiga.
static DONE: OnceLock<String> = OnceLock::new();
/// O arquivo trocado: depois da troca, o sistema já não sabe dizer qual é.
static TARGET: OnceLock<PathBuf> = OnceLock::new();
/// Avisa a versão nova de que ela foi aberta por uma atualização. Fica com o nome antigo: é a
/// 0.7 que abre a 0.8.
const REOPENED: &str = "VERSO_REABERTO";

/// Recado da versão nova ao abrir.
pub fn updated() -> String {
    tf("Sinap atualizado para a versão {}", &[&CURRENT])
}

pub fn reopened() -> bool {
    std::env::var_os(REOPENED).is_some()
}

/// Se este processo se atualizou, abre a versão nova no lugar dele, com os mesmos argumentos.
#[cfg(unix)]
pub fn reopen(_window: bool) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    let Some(new) = TARGET.get() else { return Ok(()) };
    Err(std::process::Command::new(new).args(std::env::args_os().skip(1)).env(REOPENED, "1").exec())
}

/// Se este processo se atualizou, abre a versão nova, com os mesmos argumentos.
#[cfg(windows)]
pub fn reopen(window: bool) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const DETACHED_PROCESS: u32 = 8;
    let Some(new) = TARGET.get() else { return Ok(()) };
    let mut c = Command::new(new);
    c.args(std::env::args_os().skip(1)).env(REOPENED, "1");
    if !window {
        // O terminal continua sendo deste processo: espera o novo acabar.
        return c.status().map(drop);
    }
    if !std::env::args_os().any(|a| a == "--janela") {
        c.arg("--janela");
    }
    c.creation_flags(DETACHED_PROCESS).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    c.spawn().map(drop)
}

fn numbers(v: &str) -> Option<Vec<u64>> {
    v.split('.').map(|n| n.parse().ok()).collect()
}

fn newer(found: &str, current: &str) -> bool {
    matches!((numbers(found), numbers(current)), (Some(a), Some(b)) if a > b)
}

fn can_write(dir: &Path) -> bool {
    let probe = dir.join(format!(".sinap-{}.teste", std::process::id()));
    let ok = std::fs::write(&probe, "").is_ok();
    let _ = std::fs::remove_file(probe);
    ok
}

fn install() -> Install {
    let Ok(exe) = std::env::current_exe().and_then(|e| e.canonicalize()) else { return Install::System };
    #[cfg(unix)]
    let var = |k| std::env::var_os(k).map(PathBuf::from);
    #[cfg(unix)]
    let kind = match (var("APPIMAGE"), var("APPDIR").and_then(|d| d.canonicalize().ok())) {
        // As variáveis passam para programas abertos por outro AppImage: confere que é este.
        (Some(file), Some(dir)) if exe.starts_with(&dir) => Install::Whole(file),
        _ if exe.starts_with("/usr") && !exe.starts_with("/usr/local") => return Install::System,
        _ => Install::Binary(exe),
    };
    #[cfg(windows)]
    let kind = Install::Whole(exe);
    let (Install::Whole(p) | Install::Binary(p)) = &kind else { return kind };
    // Compilado aqui mesmo: não se troca.
    let built = p.components().any(|c| c.as_os_str() == "target") && !TESTING;
    if built || !p.parent().is_some_and(can_write) { Install::System } else { kind }
}

/// O arquivo a abrir para ter este programa de novo.
pub fn program() -> Option<PathBuf> {
    match install() {
        Install::Whole(p) | Install::Binary(p) => Some(p),
        Install::System => std::env::current_exe().ok(),
    }
}

/// Este programa pode trocar a si mesmo?
pub fn can_install() -> bool {
    install() != Install::System
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("sinap/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .https_only(!TESTING)
        .build()
        .map_err(|e| e.to_string())
}

async fn download(c: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let why = |e: reqwest::Error| tf("Não consegui baixar a atualização: {}", &[&e.without_url()]);
    let mut r = c.get(url).send().await.and_then(|r| r.error_for_status()).map_err(why)?;
    let mut out = vec![];
    while let Some(chunk) = r.chunk().await.map_err(why)? {
        out.extend_from_slice(&chunk);
        if out.len() > MAX_BYTES {
            return Err(t("O arquivo da atualização é grande demais").into());
        }
    }
    Ok(out)
}

/// Soma de `name` na lista gerada pelo `sha256sum`.
fn expected_sum<'a>(list: &'a str, name: &str) -> Option<&'a str> {
    list.lines().filter_map(|l| l.split_once(char::is_whitespace)).find(|(_, n)| n.trim() == name).map(|(s, _)| s)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A versão em `sinap 0.8.0`, a resposta do programa a `--version`.
fn said_version(said: &str) -> Option<&str> {
    said.trim().split_once(' ').filter(|(name, _)| NAMES.contains(name)).map(|(_, v)| v)
}

fn unpack(gz: &[u8]) -> Result<Vec<u8>, String> {
    let read = || -> std::io::Result<Option<Vec<u8>>> {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(gz));
        for e in tar.entries()? {
            let mut e = e?;
            if e.header().entry_type().is_file()
                && e.path()?.file_name().is_some_and(|n| NAMES.iter().any(|ours| n == *ours))
            {
                let mut out = vec![];
                std::io::Read::read_to_end(&mut e, &mut out)?;
                return Ok(Some(out));
            }
        }
        Ok(None)
    };
    read().map_err(|e| e.to_string())?.ok_or(t("O pacote baixado não tem o programa").into())
}

/// Grava ao lado, confere que abre e só então troca.
fn replace(target: &Path, bytes: &[u8], version: &str) -> Result<(), String> {
    let dir = target.parent().ok_or(t("Pasta inválida"))?;
    let ext = if cfg!(windows) { ".exe" } else { "" };
    let new = dir.join(format!(".sinap-{}-novo{ext}", std::process::id()));
    let run = || -> Result<(), String> {
        let text = |e: std::io::Error| tf("Não consegui instalar a atualização: {}", &[&e]);
        {
            let mut f = std::fs::File::create(&new).map_err(text)?;
            std::io::Write::write_all(&mut f, bytes).map_err(text)?;
            f.sync_all().map_err(text)?;
        }
        #[cfg(unix)]
        std::fs::set_permissions(&new, std::os::unix::fs::PermissionsExt::from_mode(0o755)).map_err(text)?;
        let out = std::process::Command::new(&new).arg("--version").output().map_err(text)?;
        if said_version(&String::from_utf8_lossy(&out.stdout)) != Some(version) {
            return Err(t("A versão nova não abre neste computador; mantive a atual").into());
        }
        // O Windows não deixa sobrescrever um programa aberto, mas deixa renomear.
        #[cfg(windows)]
        {
            let old = old_file(target);
            let _ = std::fs::remove_file(&old);
            std::fs::rename(target, &old).map_err(text)?;
            if let Err(e) = std::fs::rename(&new, target) {
                let _ = std::fs::rename(&old, target);
                return Err(text(e));
            }
        }
        #[cfg(unix)]
        std::fs::rename(&new, target).map_err(text)?;
        Ok(())
    };
    let r = run();
    let _ = std::fs::remove_file(&new);
    r
}

#[cfg(windows)]
fn old_file(exe: &Path) -> PathBuf {
    exe.with_extension("exe.antigo")
}

/// Apaga a versão trocada na vez anterior.
#[cfg(windows)]
pub fn clean() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(old_file(&exe));
    }
}

/// `sinap-0.8.0-x86_64_<32 dígitos>.AppImage`: cópia que o AppImageLauncher guardou.
#[cfg(unix)]
fn launcher_copy(p: &Path) -> bool {
    let name = p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".AppImage"));
    name.filter(|n| n.split_once('-').is_some_and(|(ours, _)| NAMES.contains(&ours)))
        .and_then(|n| n.rsplit_once('_'))
        .is_some_and(|(_, sum)| sum.len() == 32 && sum.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// O AppImageLauncher guarda cada versão aberta sem tirar a anterior. Quando este programa é uma
/// dessas cópias, apaga as mais velhas ao lado e os atalhos delas.
#[cfg(unix)]
pub fn clean() {
    if let Install::Whole(me) = install()
        && launcher_copy(&me)
    {
        remove_older(&me, dirs::data_dir().map(|d| d.join("applications")).as_deref());
    }
}

#[cfg(unix)]
fn remove_older(me: &Path, shortcuts: Option<&Path>) {
    let files = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    for old in me.parent().map(files).unwrap_or_default() {
        if old == me || !launcher_copy(&old) {
            continue;
        }
        // O nome não basta: uma cópia antiga pode ter se atualizado sozinha.
        let Ok(out) = std::process::Command::new(&old).arg("--version").output() else { continue };
        let said = String::from_utf8_lossy(&out.stdout);
        let Some(v) = said_version(&said) else { continue };
        if numbers(v).is_none() || newer(v, CURRENT) || std::fs::remove_file(&old).is_err() {
            continue;
        }
        for s in shortcuts.map(files).unwrap_or_default() {
            let ours = s.extension().is_some_and(|x| x == "desktop")
                && std::fs::read_to_string(&s).is_ok_and(|t| t.contains(&*old.to_string_lossy()));
            if ours {
                let _ = std::fs::remove_file(s);
            }
        }
    }
}

/// Procura a última versão e, com `apply`, instala.
pub async fn check(apply: bool) -> Result<Outcome, String> {
    let c = client()?;
    let why = |e: reqwest::Error| tf("Não consegui procurar atualizações: {}", &[&e.without_url()]);
    let r = c.get(API).send().await.and_then(|r| r.error_for_status()).map_err(why)?;
    let body = r.text().await.map_err(why)?;
    let release: Release = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let v = release.tag_name.trim_start_matches('v').to_string();
    if !newer(&v, DONE.get().map_or(CURRENT, String::as_str)) {
        return Ok(Outcome::Latest);
    }
    let (target, end, packed) = match install() {
        Install::System => return Ok(Outcome::Available(v)),
        _ if !apply => return Ok(Outcome::Available(v)),
        Install::Whole(p) if cfg!(windows) => (p, "windows-x86_64.exe", false),
        Install::Whole(p) => (p, "x86_64.AppImage", false),
        Install::Binary(p) => (p, "linux-x86_64.tar.gz", true),
    };
    let url = |n: &str| {
        let a = release.assets.iter().find(|a| a.name == n);
        a.map(|a| a.browser_download_url.as_str())
            .filter(|u| TESTING || REPOS.iter().any(|r| u.starts_with(r)))
            .ok_or(tf("A versão {} não tem o arquivo {}", &[&v, &n]))
    };
    let [new, old] = NAMES.map(|n| format!("{n}-{v}-{end}"));
    let name = if url(&new).is_ok() { new } else { old };
    let sums = String::from_utf8_lossy(&download(&c, url("SHA256SUMS")?).await?).into_owned();
    let want = expected_sum(&sums, &name).ok_or(t("A versão nova não tem a soma de verificação"))?.to_string();
    let bytes = download(&c, url(&name)?).await?;
    let version = v.clone();
    let file = target.clone();
    tokio::task::spawn_blocking(move || {
        if hex(&Sha256::digest(&bytes)) != want {
            return Err(t("O arquivo baixado veio corrompido; mantive a versão atual").to_string());
        }
        let bytes = if packed { unpack(&bytes)? } else { bytes };
        replace(&target, &bytes, &version)
    })
    .await
    .map_err(|e| e.to_string())??;
    let _ = DONE.set(v.clone());
    let _ = TARGET.set(file);
    Ok(Outcome::Installed(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_by_number() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0", "0.9.9"));
        assert!(!newer("0.2.0", "0.2.0"));
        assert!(!newer("0.1.9", "0.2.0"));
        assert!(!newer("1.0-beta", "0.2.0"));
    }

    #[cfg(unix)]
    #[test]
    fn removes_only_older_launcher_copies() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("sinap-copias-{}", std::process::id()));
        let links = dir.join("atalhos");
        std::fs::create_dir_all(&links).unwrap();
        let put = |name: String, says: &str| {
            let f = dir.join(name);
            std::fs::write(&f, format!("#!/bin/sh\necho {says}\n")).unwrap();
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
            f
        };
        let copy = |v: &str, c: &str| format!("verso-{v}-x86_64_{}.AppImage", c.repeat(32));
        let me = put(copy(CURRENT, "a"), "nada");
        let old = put(copy("0.1.0", "b"), "verso 0.1.0");
        let updated = put(copy("0.1.0", "c"), "verso 999.0.0");
        let strange = put(copy("0.1.0", "d"), "outra coisa");
        let renamed = put(copy("0.1.0", "e").replace("verso", "sinap"), "sinap 0.1.0");
        let loose = put("verso-0.1.0-x86_64.AppImage".into(), "verso 0.1.0");
        std::fs::write(links.join("velho.desktop"), format!("Exec={}", old.display())).unwrap();
        std::fs::write(links.join("outro.desktop"), "Exec=firefox").unwrap();
        remove_older(&me, Some(&links));
        assert!(!renamed.exists() && !old.exists() && !links.join("velho.desktop").exists());
        assert!([&me, &updated, &strange, &loose, &links.join("outro.desktop")].iter().all(|f| f.exists()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn accepts_both_names() {
        assert_eq!(said_version("verso 0.7.1\n"), Some("0.7.1"));
        assert_eq!(said_version("sinap 0.8.0\n"), Some("0.8.0"));
        assert_eq!(said_version("outro 0.8.0"), None);
    }

    #[test]
    fn finds_the_sum_of_the_right_file() {
        let list = "aa  verso-1.exe\nbb  verso-1.AppImage\n";
        assert_eq!(expected_sum(list, "verso-1.AppImage"), Some("bb"));
        assert_eq!(expected_sum(list, "verso-1"), None);
        assert_eq!(hex(&[0, 255]), "00ff");
    }
}
