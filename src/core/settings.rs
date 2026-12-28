//! Configuração do verso: `~/.config/verso/config.toml`.
//!
//! O arquivo pode ser editado à mão (é relido sozinho) ou pela tela de ajustes,
//! que troca só o valor mexido e preserva comentários.

use super::lang::{self, LANGUAGES, t, tf};
use lyricsmpris::config::SUPPORTED_PROVIDERS;
use serde::Deserialize;
use std::path::PathBuf;
use std::time::SystemTime;

const TEMPLATE: &str = include_str!("config.toml");

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Janela {
    pub tela: String,
    pub x: i32,
    pub y: i32,
    pub largura: u32,
    pub altura: u32,
    pub sempre_visivel: bool,
    /// Some quando nada toca há algum tempo.
    pub esconder_parado: bool,
    /// Dá lugar a outro programa em tela cheia.
    pub esconder_tela_cheia: bool,
    pub opacidade: f64,
    pub opacidade_mouse: f64,
    pub desfoque: bool,
    pub liquid_glass: bool,
    pub fundo: String,
    pub cantos: u32,
}

impl Janela {
    /// Raio dos cantos em uso; o liquid glass tem os seus.
    pub fn raio(&self) -> u32 {
        if self.liquid_glass { 22 } else { self.cantos }
    }

    #[cfg(unix)]
    pub fn fosco(&self) -> bool {
        self.liquid_glass || self.desfoque
    }

    /// Quanto o fundo escurece; `hover` vai de 0 a 1. Sem desfoque atrás, o vidro
    /// precisa de mais tinta para a letra não se misturar com o que há embaixo.
    pub fn tinta(&self, hover: f32, blur: bool) -> f32 {
        let (a, b) = match (self.liquid_glass, blur) {
            (true, true) => (0.24, 0.38),
            (true, false) => (0.55, 0.70),
            _ => (self.opacidade as f32, self.opacidade_mouse as f32),
        };
        a + (b - a) * hover
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Texto {
    pub fonte: String,
    pub tamanho: f64,
    pub alinhamento: Alinhamento,
    pub destaque: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Alinhamento {
    Esquerda,
    Centro,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Letra {
    pub karaoke: bool,
    pub sem_tempo: bool,
    /// Tradução embaixo de cada verso, feita na internet.
    pub traducao: bool,
    pub atraso: f64,
    pub ordem: Vec<String>,
    pub desligadas: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Audio {
    pub ignorar: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Programa {
    /// "auto" segue o sistema.
    pub idioma: String,
    pub atualizar: Atualizar,
    /// Ícone na bandeja do sistema.
    pub bandeja: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Atualizar {
    #[default]
    Sozinho,
    Avisar,
    Nunca,
}

/// (valor, no arquivo, na tela)
const ATUALIZAR: &[(Atualizar, &str, &str)] = &[
    (Atualizar::Sozinho, "sozinho", "sozinho"),
    (Atualizar::Avisar, "avisar", "só avisar"),
    (Atualizar::Nunca, "nunca", "nunca"),
];

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub janela: Janela,
    pub texto: Texto,
    pub letra: Letra,
    pub audio: Audio,
    pub programa: Programa,
}

impl Default for Janela {
    fn default() -> Self {
        Self {
            tela: String::new(),
            x: 0,
            y: 0,
            largura: 340,
            altura: 220,
            sempre_visivel: true,
            esconder_parado: false,
            esconder_tela_cheia: false,
            opacidade: 0.65,
            opacidade_mouse: 0.80,
            desfoque: true,
            liquid_glass: false,
            fundo: "preto".into(),
            cantos: 0,
        }
    }
}

impl Default for Texto {
    fn default() -> Self {
        Self { fonte: String::new(), tamanho: 13.0, alinhamento: Alinhamento::Centro, destaque: "capa".into() }
    }
}

impl Default for Programa {
    fn default() -> Self {
        Self { idioma: "auto".into(), atualizar: Atualizar::default(), bandeja: true }
    }
}

impl Default for Letra {
    fn default() -> Self {
        Self { karaoke: true, sem_tempo: false, traducao: false, atraso: -1.0, ordem: vec![], desligadas: vec![] }
    }
}

/// O que a tela de ajustes mostra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// Só enquanto o programa está aberto: não vai para o arquivo.
    TelaCheia,
    SempreVisivel,
    EsconderParado,
    EsconderTelaCheia,
    Bandeja,
    /// Quem guarda é o sistema.
    AbrirComSistema,
    Opacidade,
    OpacidadeMouse,
    #[cfg_attr(windows, allow(dead_code))]
    Desfoque,
    LiquidGlass,
    Cantos,
    Fundo,
    Tamanho,
    Alinhamento,
    Destaque,
    Karaoke,
    SemTempo,
    Atraso,
    /// Vale só para a música na tela, somado ao padrão; fica com ela, e não na configuração.
    AtrasoMusica,
    Traducao,
    Idioma,
    Atualizar,
    /// Não é um valor: ao acionar, procura (ou instala) uma versão nova.
    Procurar,
    /// Abre o menu das fontes de letra.
    Fontes,
    /// Fecha o programa.
    Sair,
    Provider(&'static str),
}

/// Assuntos em que os ajustes são divididos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Topic {
    #[default]
    Aparencia,
    Janela,
    Letra,
    Programa,
}

impl Topic {
    pub const ALL: [Self; 4] = [Self::Aparencia, Self::Janela, Self::Letra, Self::Programa];

    pub fn label(self) -> &'static str {
        match self {
            Self::Aparencia => t("Aparência"),
            Self::Janela => t("Janela"),
            Self::Letra => t("Letra"),
            Self::Programa => t("Programa"),
        }
    }

    /// O vizinho; depois do último vem o primeiro.
    pub fn turn(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|t| *t == self).unwrap_or(0) as i32;
        Self::ALL[(at + dir).rem_euclid(Self::ALL.len() as i32) as usize]
    }
}

/// Cores oferecidas na tela de ajustes; no arquivo vale qualquer `#rrggbb`.
const CORES: &[(&str, &str)] = &[
    ("capa", "da capa"),
    ("#9cc5a1", "verde"),
    ("#8fb3e0", "azul"),
    ("#e0a3a3", "rosa"),
    ("#e2c08d", "âmbar"),
    ("#c3a6e0", "lilás"),
];

const FUNDOS: &[(&str, &str)] = &[
    ("preto", "preto"),
    ("capa", "da capa"),
    ("#2a2a2e", "cinza"),
    ("#14233f", "azul"),
    ("#12301f", "verde"),
    ("#3a141d", "vinho"),
    ("#2a1a40", "roxo"),
    ("#33231a", "marrom"),
];

/// Nome de uma cor na tela; a que veio do arquivo aparece como está lá.
fn color_name(all: &[(&str, &str)], c: &str) -> String {
    all.iter().find(|(v, _)| v.eq_ignore_ascii_case(c)).map_or(c, |(_, n)| t(n)).into()
}

fn next_color(all: &[(&'static str, &str)], c: &str, dir: i32) -> &'static str {
    let at = all.iter().position(|(v, _)| v.eq_ignore_ascii_case(c)).unwrap_or(0) as i32;
    all[(at + dir).rem_euclid(all.len() as i32) as usize].0
}

fn onoff(v: bool) -> String {
    if v { t("ligado") } else { t("desligado") }.into()
}

fn step(v: f64, by: f64, min: f64, max: f64) -> f64 {
    (((v + by) / by.abs()).round() * by.abs()).clamp(min, max)
}

impl Item {
    pub fn all() -> Vec<Self> {
        use Item::*;
        vec![
            LiquidGlass,
            Opacidade,
            OpacidadeMouse,
            #[cfg(unix)]
            Desfoque,
            Cantos,
            Fundo,
            Destaque,
            Tamanho,
            Alinhamento,
            TelaCheia,
            SempreVisivel,
            EsconderParado,
            EsconderTelaCheia,
            Karaoke,
            Traducao,
            SemTempo,
            AtrasoMusica,
            Atraso,
            Fontes,
            Idioma,
            AbrirComSistema,
            Bandeja,
            Atualizar,
            Procurar,
            Sair,
        ]
    }

    pub fn topic(self) -> Topic {
        use Item::*;
        match self {
            LiquidGlass | Opacidade | OpacidadeMouse | Desfoque | Cantos | Fundo | Destaque | Tamanho | Alinhamento => {
                Topic::Aparencia
            }
            TelaCheia | SempreVisivel | EsconderParado | EsconderTelaCheia => Topic::Janela,
            Karaoke | Traducao | SemTempo | AtrasoMusica | Atraso | Fontes | Provider(_) => Topic::Letra,
            Idioma | AbrirComSistema | Bandeja | Atualizar | Procurar | Sair => Topic::Programa,
        }
    }

    /// Os que fazem efeito agora: o liquid glass assume a aparência do fundo.
    pub fn shown(now: &Settings) -> Vec<Self> {
        let taken = |i: &Self| matches!(i, Self::Opacidade | Self::OpacidadeMouse | Self::Desfoque | Self::Cantos);
        Self::all().into_iter().filter(|i| !(now.janela.liquid_glass && taken(i))).collect()
    }

    pub fn providers() -> Vec<Self> {
        SUPPORTED_PROVIDERS.iter().map(|p| Self::Provider(p)).collect()
    }

    pub fn label(self) -> String {
        match self {
            Self::TelaCheia => t("Tela cheia").into(),
            Self::EsconderParado => t("Esconder quando nada toca").into(),
            Self::EsconderTelaCheia => t("Esconder em tela cheia").into(),
            Self::Bandeja => t("Ícone na bandeja").into(),
            Self::AbrirComSistema => t("Abrir com o sistema").into(),
            Self::SempreVisivel => t("Ficar sobre as janelas").into(),
            Self::Opacidade => t("Opacidade").into(),
            Self::OpacidadeMouse => t("Opacidade com o mouse").into(),
            Self::Desfoque => t("Fundo fosco").into(),
            Self::LiquidGlass => t("Liquid glass").into(),
            Self::Fundo => t("Cor de fundo").into(),
            Self::Cantos => t("Cantos arredondados").into(),
            Self::Tamanho => t("Tamanho do texto").into(),
            Self::Alinhamento => t("Alinhamento da letra").into(),
            Self::Destaque => t("Cor de destaque").into(),
            Self::Karaoke => t("Karaokê por palavra").into(),
            Self::SemTempo => t("Aceitar letra sem tempo").into(),
            Self::Traducao => t("Tradução embaixo da letra").into(),
            Self::Atraso => t("Atraso padrão da letra").into(),
            Self::AtrasoMusica => t("Atraso desta música").into(),
            Self::Idioma => t("Idioma").into(),
            Self::Atualizar => t("Atualizar o verso").into(),
            Self::Procurar => t("Procurar atualizações").into(),
            Self::Fontes => t("Fontes da letra").into(),
            Self::Sair => t("Sair do verso").into(),
            Self::Provider(p) => p.into(),
        }
    }
}

impl Settings {
    pub fn value(&self, i: Item) -> String {
        match i {
            Item::Traducao => onoff(self.letra.traducao),
            Item::SempreVisivel => onoff(self.janela.sempre_visivel),
            Item::EsconderParado => onoff(self.janela.esconder_parado),
            Item::EsconderTelaCheia => onoff(self.janela.esconder_tela_cheia),
            Item::Bandeja => onoff(self.programa.bandeja),
            Item::Opacidade => format!("{:.0}%", self.janela.opacidade * 100.0),
            Item::OpacidadeMouse => format!("{:.0}%", self.janela.opacidade_mouse * 100.0),
            Item::Desfoque => onoff(self.janela.desfoque),
            Item::LiquidGlass => onoff(self.janela.liquid_glass),
            Item::Cantos => format!("{} px", self.janela.cantos),
            Item::Tamanho => format!("{}", self.texto.tamanho),
            Item::Alinhamento => match self.texto.alinhamento {
                Alinhamento::Centro => t("centro").into(),
                Alinhamento::Esquerda => t("esquerda").into(),
            },
            Item::Fundo => color_name(FUNDOS, &self.janela.fundo),
            Item::Destaque => color_name(CORES, &self.texto.destaque),
            Item::Karaoke => onoff(self.letra.karaoke),
            Item::SemTempo => onoff(self.letra.sem_tempo),
            Item::Atraso => format!("{:+.1} s", self.letra.atraso),
            Item::Atualizar => {
                let now = self.programa.atualizar;
                ATUALIZAR.iter().find(|(v, ..)| *v == now).map_or("", |(.., name)| t(name)).into()
            }
            Item::Idioma => {
                let now = &self.programa.idioma;
                LANGUAGES.iter().find(|(c, _)| c == now).map_or(t("automático"), |(_, n)| n).into()
            }
            Item::Procurar => env!("CARGO_PKG_VERSION").into(),
            Item::Fontes => {
                let all = SUPPORTED_PROVIDERS.len();
                tf("{} de {}", &[&self.providers().len(), &all])
            }
            Item::AbrirComSistema => onoff(super::startup::on()),
            Item::AtrasoMusica | Item::TelaCheia | Item::Sair => String::new(),
            Item::Provider(p) => onoff(!self.letra.desligadas.iter().any(|d| d == p)),
        }
    }

    /// Muda um valor (`dir`: +1 ou -1) e diz onde ele fica no arquivo.
    fn change(&mut self, i: Item, dir: i32) -> Option<(&'static str, &'static str, toml_edit::Value)> {
        let d = f64::from(dir);
        let (j, t, l) = (&mut self.janela, &mut self.texto, &mut self.letra);
        fn flip(v: &mut bool) -> toml_edit::Value {
            *v = !*v;
            (*v).into()
        }
        Some(match i {
            Item::SempreVisivel => ("janela", "sempre_visivel", flip(&mut j.sempre_visivel)),
            Item::EsconderParado => ("janela", "esconder_parado", flip(&mut j.esconder_parado)),
            Item::EsconderTelaCheia => ("janela", "esconder_tela_cheia", flip(&mut j.esconder_tela_cheia)),
            Item::Bandeja => ("programa", "bandeja", flip(&mut self.programa.bandeja)),
            Item::Opacidade => {
                j.opacidade = round2(step(j.opacidade, 0.05 * d, 0.2, 1.0));
                ("janela", "opacidade", j.opacidade.into())
            }
            Item::OpacidadeMouse => {
                j.opacidade_mouse = round2(step(j.opacidade_mouse, 0.05 * d, 0.2, 1.0));
                ("janela", "opacidade_mouse", j.opacidade_mouse.into())
            }
            Item::Desfoque => ("janela", "desfoque", flip(&mut j.desfoque)),
            Item::LiquidGlass => ("janela", "liquid_glass", flip(&mut j.liquid_glass)),
            Item::Cantos => {
                j.cantos = step(j.cantos.into(), 4.0 * d, 0.0, 32.0) as u32;
                ("janela", "cantos", i64::from(j.cantos).into())
            }
            Item::Fundo => {
                j.fundo = next_color(FUNDOS, &j.fundo, dir).into();
                ("janela", "fundo", j.fundo.as_str().into())
            }
            Item::Tamanho => {
                t.tamanho = step(t.tamanho, d, 8.0, 40.0);
                ("texto", "tamanho", t.tamanho.into())
            }
            Item::Alinhamento => {
                t.alinhamento =
                    if t.alinhamento == Alinhamento::Centro { Alinhamento::Esquerda } else { Alinhamento::Centro };
                let name = if t.alinhamento == Alinhamento::Centro { "centro" } else { "esquerda" };
                ("texto", "alinhamento", name.into())
            }
            Item::Destaque => {
                t.destaque = next_color(CORES, &t.destaque, dir).into();
                ("texto", "destaque", t.destaque.as_str().into())
            }
            Item::Karaoke => ("letra", "karaoke", flip(&mut l.karaoke)),
            Item::SemTempo => ("letra", "sem_tempo", flip(&mut l.sem_tempo)),
            Item::Traducao => ("letra", "traducao", flip(&mut l.traducao)),
            Item::Atraso => {
                l.atraso = round2(step(l.atraso, 0.1 * d, -30.0, 30.0));
                ("letra", "atraso", l.atraso.into())
            }
            Item::Idioma => {
                // O 0 é o automático.
                let n = LANGUAGES.len() as i32 + 1;
                let at = LANGUAGES.iter().position(|(c, _)| *c == self.programa.idioma).map_or(0, |i| i as i32 + 1);
                let new = (at + dir).rem_euclid(n) as usize;
                self.programa.idioma = if new == 0 { "auto" } else { LANGUAGES[new - 1].0 }.into();
                ("programa", "idioma", self.programa.idioma.as_str().into())
            }
            Item::Atualizar => {
                let n = ATUALIZAR.len() as i32;
                let now = &mut self.programa.atualizar;
                let at = ATUALIZAR.iter().position(|(v, ..)| v == now).unwrap_or(0) as i32;
                let (v, name, _) = ATUALIZAR[(at + dir).rem_euclid(n) as usize];
                *now = v;
                ("programa", "atualizar", name.into())
            }
            // São ações, ou o valor não é daqui.
            Item::AtrasoMusica
            | Item::TelaCheia
            | Item::AbrirComSistema
            | Item::Procurar
            | Item::Fontes
            | Item::Sair => return None,
            Item::Provider(p) => {
                match l.desligadas.iter().position(|d| d == p) {
                    Some(at) => drop(l.desligadas.remove(at)),
                    // Sem nenhuma fonte ligada não haveria letra: a última fica.
                    None if l.desligadas.len() + 1 < SUPPORTED_PROVIDERS.len() => l.desligadas.push(p.into()),
                    None => {}
                }
                ("letra", "desligadas", l.desligadas.iter().map(String::as_str).collect::<toml_edit::Array>().into())
            }
        })
    }

    /// Fontes de letra ligadas, na ordem escolhida; as não citadas vêm depois.
    pub fn providers(&self) -> Vec<String> {
        let l = &self.letra;
        let known = |p: &&String| SUPPORTED_PROVIDERS.contains(&p.as_str());
        let mut out: Vec<String> = l.ordem.iter().filter(known).cloned().collect();
        out.extend(SUPPORTED_PROVIDERS.iter().map(ToString::to_string));
        let mut seen = std::collections::HashSet::new();
        out.retain(|p| !l.desligadas.contains(p) && seen.insert(p.clone()));
        out
    }

    /// Corrige valores fora do razoável vindos do arquivo.
    fn sane(mut self) -> Self {
        let j = &mut self.janela;
        j.opacidade = j.opacidade.clamp(0.0, 1.0);
        j.opacidade_mouse = j.opacidade_mouse.clamp(0.0, 1.0);
        j.largura = j.largura.clamp(160, 8000);
        j.altura = j.altura.clamp(40, 8000);
        j.cantos = j.cantos.min(64);
        self.texto.tamanho = self.texto.tamanho.clamp(6.0, 80.0);
        self
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn file() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("verso/config.toml"))
}

/// Idioma escolhido, sem criar nem mudar o arquivo.
pub fn language() -> String {
    let text = file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    toml::from_str::<Settings>(&text).unwrap_or_default().programa.idioma
}

/// `Settings` ligado ao arquivo.
pub struct Store {
    pub now: Settings,
    file: Option<PathBuf>,
    seen: Option<SystemTime>,
}

impl Store {
    pub fn open() -> (Self, Option<String>) {
        Self::at(file())
    }

    fn at(file: Option<PathBuf>) -> (Self, Option<String>) {
        if let Some(f) = file.as_ref().filter(|f| !f.exists()) {
            let _ = f.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(f, TEMPLATE);
        }
        let mut s = Self { now: Settings::default(), file, seen: None };
        lang::set(&s.now.programa.idioma);
        let err = s.reload().err();
        (s, err)
    }

    fn modified(&self) -> Option<SystemTime> {
        self.file.as_ref()?.metadata().ok()?.modified().ok()
    }

    /// Relê se o arquivo mudou. Com erro nele, mantém o que valia antes.
    pub fn reload(&mut self) -> Result<bool, String> {
        let time = self.modified();
        if time.is_none() || time == self.seen {
            return Ok(false);
        }
        self.seen = time;
        let text = std::fs::read_to_string(self.file.as_ref().unwrap()).map_err(|e| e.to_string())?;
        let new: Settings = toml::from_str(&text).map_err(|e| format!("config.toml: {}", e.message()))?;
        let new = new.sane();
        let changed = new != self.now;
        self.now = new;
        lang::set(&self.now.programa.idioma);
        Ok(changed)
    }

    pub fn change(&mut self, i: Item, dir: i32) -> Result<(), String> {
        let Some((table, key, v)) = self.now.change(i, dir) else { return Ok(()) };
        lang::set(&self.now.programa.idioma);
        self.save(&[(table, key, v)])
    }

    pub fn save_window(&mut self) -> Result<(), String> {
        let j = self.now.janela.clone();
        self.save(&[
            ("janela", "tela", j.tela.into()),
            ("janela", "x", i64::from(j.x).into()),
            ("janela", "y", i64::from(j.y).into()),
            ("janela", "largura", i64::from(j.largura).into()),
            ("janela", "altura", i64::from(j.altura).into()),
            ("texto", "tamanho", self.now.texto.tamanho.into()),
        ])
    }

    fn save(&mut self, values: &[(&str, &str, toml_edit::Value)]) -> Result<(), String> {
        let Some(file) = &self.file else { return Ok(()) };
        let text = std::fs::read_to_string(file).unwrap_or_else(|_| TEMPLATE.into());
        let mut doc: toml_edit::DocumentMut =
            text.parse().map_err(|_| t("config.toml tem um erro; corrija para poder salvar").to_string())?;
        for (table, key, v) in values {
            // Arquivo de uma versão anterior pode não ter a seção.
            if doc.get(table).is_none() {
                doc.insert(table, toml_edit::table());
            }
            let slot = &mut doc[table][key];
            let mut v = v.clone();
            if let Some(old) = slot.as_value() {
                *v.decor_mut() = old.decor().clone(); // mantém o comentário da linha
            }
            *slot = toml_edit::Item::Value(v);
        }
        let new = file.with_extension("toml.novo");
        std::fs::write(&new, doc.to_string()).and_then(|()| std::fs::rename(&new, file)).map_err(|e| e.to_string())?;
        self.seen = self.modified();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_matches_the_defaults() {
        assert_eq!(toml::from_str::<Settings>(TEMPLATE).unwrap(), Settings::default());
    }

    #[test]
    fn saving_keeps_comments_and_survives_bad_files() {
        let dir = std::env::temp_dir().join(format!("verso-teste-{}", std::process::id()));
        let file = dir.join("config.toml");
        let _ = std::fs::remove_dir_all(&dir);
        let (mut s, err) = Store::at(Some(file.clone()));
        assert_eq!(err, None);
        s.change(Item::Opacidade, 1).unwrap();
        s.change(Item::Provider("apple"), 1).unwrap();
        s.change(Item::Destaque, -1).unwrap();
        s.change(Item::Fundo, -1).unwrap();
        assert_eq!(s.now.value(Item::Fundo), t("marrom"));
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(text.matches('#').count(), TEMPLATE.matches('#').count() + 2, "{text}");
        let (again, _) = Store::at(Some(file.clone()));
        assert_eq!(again.now, s.now);
        assert_eq!((s.now.janela.opacidade, s.now.value(Item::Provider("apple"))), (0.7, t("desligado").into()));
        assert_eq!(s.now.value(Item::Destaque), t("lilás"));
        assert!(!s.now.providers().contains(&"apple".to_string()));

        std::fs::write(&file, "[janela]\nopacidade = \"abc\"").unwrap();
        s.seen = None;
        assert!(s.reload().is_err());
        assert_eq!(s.now.janela.opacidade, 0.7);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn last_provider_stays_on() {
        let mut s = Settings::default();
        for p in SUPPORTED_PROVIDERS {
            s.change(Item::Provider(p), 1);
        }
        assert_eq!(s.providers().len(), 1);
    }
}
