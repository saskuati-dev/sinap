//! O Sinap se chamava Verso até a versão 0.7: na primeira vez, traz o que ficou no nome antigo.

use std::path::Path;

/// Copia de `old` o que ainda não existe em `new`. O original fica, para quem voltar atrás.
fn adopt(old: &Path, new: &Path, names: &[&str]) {
    for name in names {
        let (from, to) = (old.join(name), new.join(name));
        if from.is_file() && !to.exists() && std::fs::create_dir_all(new).is_ok() {
            let _ = std::fs::copy(from, to);
        }
    }
}

pub fn bring() {
    let from = |base: Option<std::path::PathBuf>, names: &[&str]| {
        if let Some(b) = base {
            adopt(&b.join("verso"), &b.join("sinap"), names);
        }
    };
    from(dirs::config_dir(), &["config.toml"]);
    from(dirs::data_dir(), &["musicas.json", "atrasos.json"]);
    super::startup::bring();
}

#[cfg(test)]
mod tests {
    #[test]
    fn brings_only_what_is_missing() {
        let dir = std::env::temp_dir().join(format!("sinap-nome-{}", std::process::id()));
        let (old, new) = (dir.join("verso"), dir.join("sinap"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("a"), "antigo").unwrap();
        super::adopt(&old, &new, &["a", "falta"]);
        assert_eq!(std::fs::read_to_string(new.join("a")).unwrap(), "antigo");
        assert!(old.join("a").exists() && !new.join("falta").exists());
        std::fs::write(new.join("a"), "novo").unwrap();
        super::adopt(&old, &new, &["a"]);
        assert_eq!(std::fs::read_to_string(new.join("a")).unwrap(), "novo");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
