//! Tradução da letra pelo Google Tradutor. Só roda com o ajuste ligado, porque
//! o texto da letra sai do computador.

use super::lang::tf;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::Duration;

const URL: &str = "https://translate.googleapis.com/translate_a/t";
/// Bem mais que qualquer letra.
const MAX_BYTES: usize = 60_000;

/// Traduções já feitas, para não pedir de novo a cada vez que a música toca.
fn saved(lines: &[String], to: &str) -> Option<PathBuf> {
    let sum = Sha256::digest(format!("{to}\n{}", lines.join("\n")));
    let name: String = sum.iter().take(16).map(|b| format!("{b:02x}")).collect();
    dirs::cache_dir().map(|d| d.join("verso/traducoes").join(name + ".json"))
}

/// Uma tradução por verso; vazia onde não há o que mostrar.
pub async fn lines(all: Vec<String>, lang: &str) -> Result<Vec<String>, String> {
    let to = if lang == "zh" { "zh-CN" } else { lang };
    let file = saved(&all, to);
    if let Some(f) = &file
        && let Ok(text) = tokio::fs::read(f).await
        && let Ok(old) = serde_json::from_slice::<Vec<String>>(&text)
        && old.len() == all.len()
    {
        return Ok(old);
    }
    let new = ask(&all, to).await.map_err(|e| tf("Não consegui traduzir a letra: {}", &[&e]))?;
    if let Some(f) = file {
        if let Some(dir) = f.parent() {
            let _ = tokio::fs::create_dir_all(dir).await;
        }
        let _ = tokio::fs::write(f, serde_json::to_vec(&new).unwrap_or_default()).await;
    }
    Ok(new)
}

async fn ask(all: &[String], to: &str) -> Result<Vec<String>, String> {
    let mut once: Vec<&str> = vec![];
    for l in all {
        // Refrão repetido vai uma vez só; "♪" e pontuação nem vão.
        if l.chars().any(char::is_alphabetic) && !once.contains(&l.as_str()) {
            once.push(l);
        }
    }
    if once.is_empty() {
        return Ok(vec![String::new(); all.len()]);
    }
    let body: Vec<String> = once.iter().map(|l| format!("q={}", urlencoding::encode(l))).collect();
    let body = body.join("&");
    if body.len() > MAX_BYTES {
        return Err("413".into());
    }
    let why = |e: reqwest::Error| e.without_url().to_string();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().map_err(why)?;
    let answer = client
        .post(format!("{URL}?client=gtx&sl=auto&tl={to}&format=text"))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(why)?;
    let done = read(&answer.text().await.map_err(why)?, &once, to).ok_or("?")?;
    let find = |l: &String| once.iter().position(|o| o == l).map(|i| done[i].clone()).unwrap_or_default();
    Ok(all.iter().map(find).collect())
}

/// `[["tradução","idioma de origem"], …]`, um para cada verso pedido.
fn read(answer: &str, asked: &[&str], to: &str) -> Option<Vec<String>> {
    let list: Vec<(String, String)> = serde_json::from_str(answer).ok()?;
    let short = |l: &str| l.split('-').next().unwrap_or("").to_string();
    let useful = |((text, from), asked): (&(String, String), &&str)| {
        let same = short(from) == short(to) || text.trim().to_lowercase() == asked.trim().to_lowercase();
        if same { String::new() } else { text.trim().to_string() }
    };
    (list.len() == asked.len()).then(|| list.iter().zip(asked).map(useful).collect())
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn keeps_only_what_was_translated() {
        let answer = r#"[["Olá","en"],["Oi","pt"],["Baby","en"]]"#;
        assert_eq!(
            read(answer, &["Hello", "Oi", "baby"], "pt"),
            Some(vec!["Olá".into(), String::new(), String::new()])
        );
        assert_eq!(read(answer, &["Hello"], "pt"), None);
        assert_eq!(read("<html>", &["Hello"], "pt"), None);
    }
}
