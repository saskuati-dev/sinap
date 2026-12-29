//! Idioma da tela. O texto em português é a chave das traduções.

use std::fmt::Display;
use std::sync::atomic::{AtomicUsize, Ordering};

/// (no arquivo, nome no próprio idioma), na ordem das colunas de `TEXTS`.
pub const LANGUAGES: [(&str, &str); 10] = [
    ("pt", "Português"),
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh", "中文"),
    ("ru", "Русский"),
];
const ENGLISH: usize = 1;

static NOW: AtomicUsize = AtomicUsize::new(0);

/// `chosen`: "auto" ou o código de um dos idiomas.
pub fn set(chosen: &str) {
    let code = |c: &str| LANGUAGES.iter().position(|(l, _)| *l == c);
    NOW.store(code(chosen).unwrap_or_else(|| from_locale(&system())), Ordering::Relaxed);
}

/// Código do idioma em uso.
pub fn code() -> &'static str {
    LANGUAGES[NOW.load(Ordering::Relaxed)].0
}

/// `pt_BR.UTF-8` ou `pt-BR`; idioma sem tradução fica em inglês.
fn from_locale(l: &str) -> usize {
    let code = l.split(['_', '-', '.', '@']).next().unwrap_or("").to_lowercase();
    LANGUAGES.iter().position(|(c, _)| *c == code).unwrap_or(ENGLISH)
}

#[cfg(unix)]
fn system() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty()))
        .unwrap_or_default()
}

#[cfg(windows)]
fn system() -> String {
    let mut name = [0u16; 85];
    // SAFETY: a função recebe o tamanho do buffer e devolve quanto escreveu, com o zero final.
    let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut name) };
    String::from_utf16_lossy(&name[..(n.max(1) - 1) as usize])
}

fn pick(pt: &str, lang: usize) -> &str {
    TEXTS.iter().find(|t| t[0] == pt).map_or(pt, |t| t[lang])
}

/// O texto no idioma em uso; sem tradução, volta como veio.
pub fn t(pt: &str) -> &str {
    pick(pt, NOW.load(Ordering::Relaxed))
}

/// Como `t`, trocando cada `{}` por um valor, em ordem.
pub fn tf(pt: &str, values: &[&dyn Display]) -> String {
    let mut parts = t(pt).split("{}");
    let mut out = parts.next().unwrap_or_default().to_string();
    for (i, p) in parts.enumerate() {
        out += &values.get(i).map(ToString::to_string).unwrap_or_default();
        out += p;
    }
    out
}

#[rustfmt::skip]
const TEXTS: &[[&str; 10]] = &[
    // Ajustes
    ["Ajustes", "Settings", "Ajustes", "Réglages", "Einstellungen", "Impostazioni", "設定", "설정", "设置", "Настройки"],
    ["Ficar sobre as janelas", "Keep on top", "Mantener encima", "Toujours au premier plan", "Immer im Vordergrund", "Sempre in primo piano", "常に手前に表示", "항상 위에 표시", "窗口置顶", "Поверх других окон"],
    ["Tema", "Theme", "Tema", "Thème", "Design", "Tema", "テーマ", "테마", "主题", "Тема"],
    ["padrão", "default", "predeterminado", "par défaut", "Standard", "predefinito", "標準", "기본", "默认", "обычная"],
    ["Frutiger Aero", "Frutiger Aero", "Frutiger Aero", "Frutiger Aero", "Frutiger Aero", "Frutiger Aero", "Frutiger Aero", "Frutiger Aero", "Frutiger Aero", "Frutiger Aero"],
    ["Player clássico", "Classic player", "Reproductor clásico", "Lecteur classique", "Klassischer Player", "Lettore classico", "クラシックプレーヤー", "클래식 플레이어", "经典播放器", "Классический плеер"],
    ["Vinil", "Vinyl", "Vinilo", "Vinyle", "Schallplatte", "Vinile", "レコード", "LP 레코드", "黑胶唱片", "Винил"],
    ["Terminal CRT", "CRT terminal", "Terminal CRT", "Terminal CRT", "CRT-Terminal", "Terminale CRT", "CRT端末", "CRT 터미널", "CRT 终端", "ЭЛТ-терминал"],
    ["Fita cassete", "Cassette tape", "Casete", "Cassette audio", "Kassette", "Musicassetta", "カセットテープ", "카세트테이프", "磁带", "Кассета"],
    ["Synthwave", "Synthwave", "Synthwave", "Synthwave", "Synthwave", "Synthwave", "Synthwave", "Synthwave", "Synthwave", "Synthwave"],
    ["8-bit", "8-bit", "8 bits", "8 bits", "8-Bit", "8-bit", "8ビット", "8비트", "8 位", "8 бит"],
    ["Retrô 98", "Retro 98", "Retro 98", "Rétro 98", "Retro 98", "Retrò 98", "レトロ98", "레트로 98", "复古 98", "Ретро 98"],
    ["Liquid glass", "Liquid glass", "Liquid glass", "Liquid glass", "Liquid Glass", "Liquid glass", "Liquid Glass", "리퀴드 글래스", "液态玻璃", "Жидкое стекло"],
    ["Opacidade", "Opacity", "Opacidad", "Opacité", "Deckkraft", "Opacità", "不透明度", "불투명도", "不透明度", "Непрозрачность"],
    ["Opacidade com o mouse", "Opacity on hover", "Opacidad con el ratón", "Opacité au survol", "Deckkraft bei Mauszeiger", "Opacità al passaggio del mouse", "不透明度(マウス時)", "마우스를 올렸을 때 불투명도", "悬停时不透明度", "Непрозрачность при наведении"],
    ["Fundo fosco", "Background blur", "Fondo difuminado", "Flou d'arrière-plan", "Hintergrund weichzeichnen", "Sfocatura dello sfondo", "背景ぼかし", "배경 흐림", "背景模糊", "Размытие фона"],
    ["Cantos arredondados", "Rounded corners", "Esquinas redondeadas", "Coins arrondis", "Abgerundete Ecken", "Angoli arrotondati", "角の丸み", "둥근 모서리", "圆角", "Скругление углов"],
    ["Cor de fundo", "Background color", "Color de fondo", "Couleur de fond", "Hintergrundfarbe", "Colore di sfondo", "背景色", "배경색", "背景颜色", "Цвет фона"],
    ["Tamanho do texto", "Text size", "Tamaño del texto", "Taille du texte", "Textgröße", "Dimensione del testo", "文字サイズ", "글자 크기", "文字大小", "Размер текста"],
    ["Alinhamento da letra", "Lyrics alignment", "Alineación de la letra", "Alignement des paroles", "Ausrichtung des Textes", "Allineamento del testo", "歌詞の配置", "가사 정렬", "歌词对齐", "Выравнивание текста"],
    ["Cor de destaque", "Accent color", "Color de acento", "Couleur d'accent", "Akzentfarbe", "Colore in evidenza", "強調色", "강조색", "强调色", "Цвет выделения"],
    ["Karaokê por palavra", "Word-by-word karaoke", "Karaoke por palabra", "Karaoké mot à mot", "Karaoke Wort für Wort", "Karaoke parola per parola", "単語ごとのカラオケ", "단어별 노래방", "逐字卡拉OK", "Караоке по словам"],
    ["Aceitar letra sem tempo", "Allow unsynced lyrics", "Aceptar letra sin sincronizar", "Accepter les paroles non synchronisées", "Texte ohne Zeitangaben zulassen", "Accetta testi non sincronizzati", "同期なしの歌詞も使う", "싱크 없는 가사 허용", "允许无时间轴歌词", "Текст без синхронизации"],
    ["Atraso padrão da letra", "Default lyrics delay", "Retraso predeterminado", "Décalage par défaut", "Standardverzögerung", "Ritardo predefinito", "歌詞の遅延(既定)", "기본 가사 지연", "默认歌词延迟", "Задержка по умолчанию"],
    ["Atraso desta música", "Delay for this song", "Retraso de esta canción", "Décalage de ce titre", "Verzögerung für dieses Lied", "Ritardo di questo brano", "この曲の遅延", "이 곡의 지연", "本曲延迟", "Задержка этой песни"],
    ["Fontes da letra", "Lyrics sources", "Fuentes de la letra", "Sources des paroles", "Liedtextquellen", "Fonti dei testi", "歌詞の提供元", "가사 출처", "歌词来源", "Источники текста"],
    ["Idioma", "Language", "Idioma", "Langue", "Sprache", "Lingua", "言語", "언어", "语言", "Язык"],
    ["Atualizar o sinap", "Update sinap", "Actualizar sinap", "Mise à jour de sinap", "sinap aktualisieren", "Aggiornamento di sinap", "sinap の更新", "sinap 업데이트", "更新 sinap", "Обновление sinap"],
    ["Procurar atualizações", "Check for updates", "Buscar actualizaciones", "Rechercher des mises à jour", "Nach Updates suchen", "Cerca aggiornamenti", "更新を確認", "업데이트 확인", "检查更新", "Проверить обновления"],
    ["Sair do sinap", "Quit sinap", "Salir de sinap", "Quitter sinap", "sinap beenden", "Esci da sinap", "sinap を終了", "sinap 종료", "退出 sinap", "Выйти из sinap"],
    ["Fita cassete escura", "Dark cassette", "Casete oscuro", "Cassette sombre", "Dunkle Kassette", "Cassetta scura", "カセットテープ（ダーク）", "카세트테이프 (어두움)", "深色磁带", "Тёмная кассета"],
    ["Animar com a música", "Move to the music", "Animar con la música", "Animer avec la musique", "Zur Musik bewegen", "Anima con la musica", "音楽に合わせて動かす", "음악에 맞춰 움직이기", "随音乐律动", "Двигаться под музыку"],
    ["Esconder quando nada toca", "Hide when nothing plays", "Ocultar si no suena nada", "Masquer sans lecture en cours", "Ohne Wiedergabe ausblenden", "Nascondi se non suona nulla", "再生していないとき隠す", "재생 중이 아닐 때 숨기기", "无播放时隐藏", "Скрывать без музыки"],
    ["Esconder em tela cheia", "Hide behind fullscreen apps", "Ocultar con apps en pantalla completa", "Masquer si une app est en plein écran", "Bei Vollbild-Apps ausblenden", "Nascondi con app a schermo intero", "全画面アプリ使用時に隠す", "전체 화면 앱 사용 시 숨기기", "其他应用全屏时隐藏", "Скрывать за полноэкранными"],
    ["Tela cheia", "Fullscreen", "Pantalla completa", "Plein écran", "Vollbild", "Schermo intero", "全画面", "전체 화면", "全屏", "Во весь экран"],
    ["Ícone na bandeja", "Tray icon", "Icono en la bandeja", "Icône de notification", "Symbol im Infobereich", "Icona nell'area di notifica", "トレイアイコン", "트레이 아이콘", "托盘图标", "Значок в трее"],
    ["Abrir com o sistema", "Start with the system", "Abrir con el sistema", "Lancer au démarrage", "Beim Anmelden starten", "Apri all'avvio", "ログイン時に起動", "로그인 시 실행", "开机自启", "Запускать при входе"],
    ["Não consegui mudar a abertura automática: {}", "Couldn't change automatic start: {}", "No se pudo cambiar el inicio automático: {}", "Impossible de modifier le lancement automatique : {}", "Autostart konnte nicht geändert werden: {}", "Impossibile modificare l'avvio automatico: {}", "自動起動を変更できませんでした: {}", "자동 실행을 변경하지 못했습니다: {}", "无法更改开机自启:{}", "Не удалось изменить автозапуск: {}"],
    ["Mostrar ou esconder", "Show or hide", "Mostrar u ocultar", "Afficher ou masquer", "Ein- oder ausblenden", "Mostra o nascondi", "表示 / 非表示", "보이기 / 숨기기", "显示或隐藏", "Показать или скрыть"],
    ["Tocar ou pausar", "Play or pause", "Reproducir o pausar", "Lecture ou pause", "Wiedergabe oder Pause", "Riproduci o metti in pausa", "再生 / 一時停止", "재생 / 일시정지", "播放或暂停", "Играть или пауза"],
    ["Próxima música", "Next song", "Canción siguiente", "Titre suivant", "Nächstes Lied", "Brano successivo", "次の曲", "다음 곡", "下一首", "Следующая песня"],
    ["Aparência", "Appearance", "Apariencia", "Apparence", "Aussehen", "Aspetto", "外観", "모양", "外观", "Внешний вид"],
    ["Janela", "Window", "Ventana", "Fenêtre", "Fenster", "Finestra", "ウィンドウ", "창", "窗口", "Окно"],
    ["Letra", "Lyrics", "Letra", "Paroles", "Liedtext", "Testo", "歌詞", "가사", "歌词", "Текст песни"],
    ["Programa", "Program", "Programa", "Programme", "Programm", "Programma", "プログラム", "프로그램", "程序", "Программа"],
    ["Tradução embaixo da letra", "Translation below lyrics", "Traducción bajo la letra", "Traduction sous les paroles", "Übersetzung unter dem Text", "Traduzione sotto il testo", "歌詞の下に翻訳を表示", "가사 아래 번역 표시", "歌词下方显示翻译", "Перевод под текстом"],
    ["A letra é enviada ao Google Tradutor", "Lyrics are sent to Google Translate", "La letra se envía al Traductor de Google", "Les paroles sont envoyées à Google Traduction", "Der Text wird an Google Übersetzer gesendet", "Il testo viene inviato a Google Traduttore", "歌詞は Google 翻訳に送信されます", "가사가 Google 번역으로 전송됩니다", "歌词会发送到 Google 翻译", "Текст отправляется в Google Переводчик"],
    ["Não consegui traduzir a letra: {}", "Couldn't translate the lyrics: {}", "No se pudo traducir la letra: {}", "Impossible de traduire les paroles : {}", "Liedtext konnte nicht übersetzt werden: {}", "Impossibile tradurre il testo: {}", "歌詞を翻訳できませんでした: {}", "가사를 번역하지 못했습니다: {}", "无法翻译歌词:{}", "Не удалось перевести текст: {}"],
    // Valores dos ajustes
    ["ligado", "on", "sí", "activé", "ein", "sì", "オン", "켜짐", "开", "вкл."],
    ["desligado", "off", "no", "désactivé", "aus", "no", "オフ", "꺼짐", "关", "выкл."],
    ["automático", "automatic", "automático", "automatique", "automatisch", "automatico", "自動", "자동", "自动", "авто"],
    ["sozinho", "automatically", "automáticamente", "automatique", "automatisch", "automatico", "自動", "자동", "自动", "автоматически"],
    ["só avisar", "notify only", "solo avisar", "avertir seulement", "nur melden", "solo avviso", "通知のみ", "알림만", "仅通知", "только сообщать"],
    ["nunca", "never", "nunca", "jamais", "nie", "mai", "しない", "안 함", "从不", "никогда"],
    ["centro", "center", "centro", "centre", "zentriert", "centro", "中央", "가운데", "居中", "по центру"],
    ["esquerda", "left", "izquierda", "gauche", "links", "sinistra", "左", "왼쪽", "左对齐", "слева"],
    ["da capa", "from cover", "de la carátula", "de la pochette", "vom Cover", "dalla copertina", "ジャケットの色", "앨범 커버 색", "取自封面", "с обложки"],
    ["preto", "black", "negro", "noir", "schwarz", "nero", "黒", "검정", "黑色", "чёрный"],
    ["cinza", "gray", "gris", "gris", "grau", "grigio", "グレー", "회색", "灰色", "серый"],
    ["azul", "blue", "azul", "bleu", "blau", "blu", "青", "파랑", "蓝色", "синий"],
    ["verde", "green", "verde", "vert", "grün", "verde", "緑", "초록", "绿色", "зелёный"],
    ["vinho", "wine", "vino", "bordeaux", "weinrot", "bordeaux", "ワインレッド", "와인색", "酒红", "бордовый"],
    ["roxo", "purple", "morado", "violet", "violett", "viola", "紫", "보라", "紫色", "фиолетовый"],
    ["marrom", "brown", "marrón", "marron", "braun", "marrone", "茶", "갈색", "棕色", "коричневый"],
    ["rosa", "pink", "rosa", "rose", "rosa", "rosa", "ピンク", "분홍", "粉色", "розовый"],
    ["âmbar", "amber", "ámbar", "ambre", "bernstein", "ambra", "琥珀", "호박색", "琥珀色", "янтарный"],
    ["lilás", "lilac", "lila", "lilas", "flieder", "lilla", "ライラック", "연보라", "淡紫", "сиреневый"],
    ["{} de {}", "{} of {}", "{} de {}", "{} sur {}", "{} von {}", "{} di {}", "{} / {}", "{} / {}", "{} / {}", "{} из {}"],
    ["por palavra", "by word", "por palabra", "mot à mot", "wortweise", "per parola", "単語ごと", "단어별", "逐字", "по словам"],
    ["por verso", "by line", "por verso", "ligne par ligne", "zeilenweise", "per verso", "行ごと", "줄별", "逐行", "по строкам"],
    ["sem tempo", "unsynced", "sin sincronizar", "non synchronisé", "ohne Zeitangaben", "non sincronizzato", "同期なし", "싱크 없음", "无时间轴", "без синхр."],
    // Letra
    ["Letra desta música", "Lyrics for this song", "Letra de esta canción", "Paroles de ce titre", "Text zu diesem Lied", "Testo di questo brano", "この曲の歌詞", "이 곡의 가사", "本曲歌词", "Текст этой песни"],
    ["Nenhuma letra encontrada ainda", "No lyrics found yet", "Aún no se encontró la letra", "Aucunes paroles trouvées pour l'instant", "Noch kein Liedtext gefunden", "Nessun testo trovato finora", "歌詞はまだ見つかっていません", "아직 가사를 찾지 못했습니다", "尚未找到歌词", "Текст пока не найден"],
    ["Só uma fonte tem esta letra", "Only one source has these lyrics", "Solo una fuente tiene esta letra", "Une seule source propose ces paroles", "Nur eine Quelle hat diesen Text", "Solo una fonte ha questo testo", "この歌詞の提供元は一つだけです", "이 가사는 한 곳에만 있습니다", "只有一个来源有此歌词", "Этот текст есть только в одном источнике"],
    ["Letra: {} (versão {} de {})", "Lyrics: {} (version {} of {})", "Letra: {} (versión {} de {})", "Paroles : {} (version {} sur {})", "Liedtext: {} (Version {} von {})", "Testo: {} (versione {} di {})", "歌詞: {} ({} / {})", "가사: {} ({} / {})", "歌词:{}(版本 {} / {})", "Текст: {} (версия {} из {})"],
    ["Procurando a letra…", "Searching for lyrics…", "Buscando la letra…", "Recherche des paroles…", "Liedtext wird gesucht…", "Ricerca del testo…", "歌詞を検索中…", "가사 검색 중…", "正在搜索歌词…", "Поиск текста…"],
    ["Sem letra para esta música", "No lyrics for this song", "Sin letra para esta canción", "Pas de paroles pour ce titre", "Kein Text zu diesem Lied", "Nessun testo per questo brano", "この曲の歌詞はありません", "이 곡의 가사가 없습니다", "本曲没有歌词", "Для этой песни нет текста"],
    ["Não consegui buscar a letra agora", "Couldn't get the lyrics right now", "No se pudo obtener la letra", "Impossible d'obtenir les paroles pour le moment", "Liedtext konnte nicht geladen werden", "Impossibile ottenere il testo al momento", "歌詞を取得できませんでした", "지금은 가사를 가져올 수 없습니다", "暂时无法获取歌词", "Не удалось получить текст"],
    ["Atraso desta música: {}", "Delay for this song: {}", "Retraso de esta canción: {}", "Décalage de ce titre : {}", "Verzögerung für dieses Lied: {}", "Ritardo di questo brano: {}", "この曲の遅延: {}", "이 곡의 지연: {}", "本曲延迟:{}", "Задержка этой песни: {}"],
    ["Não consegui salvar: {}", "Couldn't save: {}", "No se pudo guardar: {}", "Impossible d'enregistrer : {}", "Speichern fehlgeschlagen: {}", "Impossibile salvare: {}", "保存できませんでした: {}", "저장하지 못했습니다: {}", "无法保存:{}", "Не удалось сохранить: {}"],
    // Players
    ["Nada tocando", "Nothing playing", "No suena nada", "Aucune lecture en cours", "Keine Wiedergabe", "Nessuna riproduzione", "再生していません", "재생 중인 곡 없음", "当前没有播放", "Ничего не играет"],
    ["Abra uma música em qualquer player.", "Play a song in any player.", "Reproduce una canción en cualquier reproductor.", "Lancez un titre dans n'importe quel lecteur.", "Spiele ein Lied in einem beliebigen Player ab.", "Riproduci un brano in qualsiasi lettore.", "プレーヤーで曲を再生してください。", "아무 플레이어에서나 노래를 재생하세요.", "请在任意播放器中播放歌曲。", "Включите песню в любом плеере."],
    ["{} não permite pular", "{} doesn't allow seeking", "{} no permite saltar", "{} ne permet pas de changer de position", "{} unterstützt kein Springen", "{} non permette di spostarsi nel brano", "{} はシークに対応していません", "{}: 위치 이동을 지원하지 않습니다", "{} 不支持跳转", "{} не поддерживает перемотку"],
    ["Não deu para pular: {}", "Couldn't seek: {}", "No se pudo saltar: {}", "Impossible de changer de position : {}", "Springen fehlgeschlagen: {}", "Impossibile spostarsi: {}", "シークできませんでした: {}", "위치를 이동하지 못했습니다: {}", "无法跳转:{}", "Не удалось перемотать: {}"],
    ["O player recusou: {}", "The player refused: {}", "El reproductor lo rechazó: {}", "Le lecteur a refusé : {}", "Der Player hat abgelehnt: {}", "Il lettore ha rifiutato: {}", "プレーヤーが拒否しました: {}", "플레이어가 거부했습니다: {}", "播放器拒绝:{}", "Плеер отклонил команду: {}"],
    ["Fonte fixa: {}", "Pinned player: {}", "Reproductor fijo: {}", "Lecteur fixé : {}", "Fester Player: {}", "Lettore fisso: {}", "固定プレーヤー: {}", "고정된 플레이어: {}", "固定播放器:{}", "Закреплён плеер: {}"],
    ["Fonte: automática", "Player: automatic", "Reproductor: automático", "Lecteur : automatique", "Player: automatisch", "Lettore: automatico", "プレーヤー: 自動", "플레이어: 자동", "播放器:自动", "Плеер: автоматически"],
    ["r troca a letra · l fontes · c ajustes · +/- atraso · espaço pausa · n/p · tab player · q sai", "r next lyrics · l sources · c settings · +/- delay · space pause · n/p · tab player · q quit", "r cambia la letra · l fuentes · c ajustes · +/- retraso · espacio pausa · n/p · tab reproductor · q sale", "r autres paroles · l sources · c réglages · +/- décalage · espace pause · n/p · tab lecteur · q quitter", "r anderer Text · l Quellen · c Einstellungen · +/- Verzögerung · Leertaste Pause · n/p · Tab Player · q beenden", "r cambia testo · l fonti · c impostazioni · +/- ritardo · spazio pausa · n/p · tab lettore · q esci", "r 歌詞切替 · l 提供元 · c 設定 · +/- 遅延 · space 一時停止 · n/p · tab プレーヤー · q 終了", "r 가사 바꾸기 · l 출처 · c 설정 · +/- 지연 · 스페이스 일시정지 · n/p · tab 플레이어 · q 종료", "r 切换歌词 · l 来源 · c 设置 · +/- 延迟 · 空格 暂停 · n/p · tab 播放器 · q 退出", "r другой текст · l источники · c настройки · +/- задержка · пробел пауза · n/p · tab плеер · q выход"],
    // Atualização
    ["Sinap atualizado para a versão {}", "Sinap updated to version {}", "Sinap actualizado a la versión {}", "Sinap mis à jour vers la version {}", "Sinap auf Version {} aktualisiert", "Sinap aggiornato alla versione {}", "Sinap をバージョン {} に更新しました", "Sinap이 버전 {}(으)로 업데이트되었습니다", "Sinap 已更新到版本 {}", "Sinap обновлён до версии {}"],
    ["Instalar a versão {}", "Install version {}", "Instalar la versión {}", "Installer la version {}", "Version {} installieren", "Installa la versione {}", "バージョン {} をインストール", "버전 {} 설치", "安装版本 {}", "Установить версию {}"],
    ["procurando…", "checking…", "buscando…", "recherche…", "suche…", "ricerca…", "確認中…", "확인 중…", "检查中…", "проверка…"],
    ["Você já tem a última versão ({})", "You have the latest version ({})", "Ya tienes la última versión ({})", "Vous avez la dernière version ({})", "Du hast die neueste Version ({})", "Hai già l'ultima versione ({})", "最新バージョンです ({})", "최신 버전입니다 ({})", "已是最新版本({})", "У вас последняя версия ({})"],
    ["Sinap {} instalado. Vale quando abrir de novo", "Sinap {} installed. Restart to use it", "Sinap {} instalado. Reinicia para usarlo", "Sinap {} installé. Redémarrez pour l'utiliser", "Sinap {} installiert. Zum Verwenden neu starten", "Sinap {} installato. Riavvia per usarlo", "Sinap {} をインストールしました。再起動すると有効になります", "Sinap {} 설치됨. 다시 열면 적용됩니다", "已安装 Sinap {},重新打开后生效", "Sinap {} установлен. Перезапустите программу"],
    ["Sinap {} disponível em {}", "Sinap {} available at {}", "Sinap {} disponible en {}", "Sinap {} disponible sur {}", "Sinap {} verfügbar unter {}", "Sinap {} disponibile su {}", "Sinap {} が公開されています: {}", "Sinap {} 출시: {}", "Sinap {} 已发布:{}", "Доступен Sinap {}: {}"],
    ["Sinap {} disponível. Instale pelos ajustes", "Sinap {} available. Install it from the settings", "Sinap {} disponible. Instálalo desde los ajustes", "Sinap {} disponible. Installez-le depuis les réglages", "Sinap {} verfügbar. In den Einstellungen installieren", "Sinap {} disponibile. Installalo dalle impostazioni", "Sinap {} が利用できます。設定からインストールしてください", "Sinap {} 사용 가능. 설정에서 설치하세요", "Sinap {} 可用,请在设置中安装", "Доступен Sinap {}. Установите его в настройках"],
    ["Não consegui baixar a atualização: {}", "Couldn't download the update: {}", "No se pudo descargar la actualización: {}", "Impossible de télécharger la mise à jour : {}", "Update konnte nicht heruntergeladen werden: {}", "Impossibile scaricare l'aggiornamento: {}", "更新をダウンロードできませんでした: {}", "업데이트를 내려받지 못했습니다: {}", "无法下载更新:{}", "Не удалось скачать обновление: {}"],
    ["O arquivo da atualização é grande demais", "The update file is too large", "El archivo de actualización es demasiado grande", "Le fichier de mise à jour est trop volumineux", "Die Update-Datei ist zu groß", "Il file di aggiornamento è troppo grande", "更新ファイルが大きすぎます", "업데이트 파일이 너무 큽니다", "更新文件过大", "Файл обновления слишком большой"],
    ["O pacote baixado não tem o programa", "The downloaded package doesn't contain the program", "El paquete descargado no contiene el programa", "Le paquet téléchargé ne contient pas le programme", "Das heruntergeladene Paket enthält das Programm nicht", "Il pacchetto scaricato non contiene il programma", "ダウンロードしたパッケージにプログラムがありません", "내려받은 패키지에 프로그램이 없습니다", "下载的软件包中没有程序", "В скачанном пакете нет программы"],
    ["Pasta inválida", "Invalid folder", "Carpeta no válida", "Dossier non valide", "Ungültiger Ordner", "Cartella non valida", "無効なフォルダーです", "잘못된 폴더", "无效的文件夹", "Недопустимая папка"],
    ["Não consegui instalar a atualização: {}", "Couldn't install the update: {}", "No se pudo instalar la actualización: {}", "Impossible d'installer la mise à jour : {}", "Update konnte nicht installiert werden: {}", "Impossibile installare l'aggiornamento: {}", "更新をインストールできませんでした: {}", "업데이트를 설치하지 못했습니다: {}", "无法安装更新:{}", "Не удалось установить обновление: {}"],
    ["A versão nova não abre neste computador; mantive a atual", "The new version doesn't run on this computer; kept the current one", "La versión nueva no funciona en este equipo; se mantuvo la actual", "La nouvelle version ne fonctionne pas sur cet ordinateur ; l'actuelle est conservée", "Die neue Version läuft auf diesem Computer nicht; die aktuelle bleibt erhalten", "La nuova versione non funziona su questo computer; mantenuta quella attuale", "新しいバージョンはこのコンピューターで動作しないため、現在のものを維持しました", "새 버전이 이 컴퓨터에서 실행되지 않아 현재 버전을 유지했습니다", "新版本无法在此电脑上运行,已保留当前版本", "Новая версия не запускается на этом компьютере; оставлена текущая"],
    ["Não consegui procurar atualizações: {}", "Couldn't check for updates: {}", "No se pudo buscar actualizaciones: {}", "Impossible de rechercher des mises à jour : {}", "Suche nach Updates fehlgeschlagen: {}", "Impossibile cercare aggiornamenti: {}", "更新を確認できませんでした: {}", "업데이트를 확인하지 못했습니다: {}", "无法检查更新:{}", "Не удалось проверить обновления: {}"],
    ["A versão {} não tem o arquivo {}", "Version {} is missing the file {}", "A la versión {} le falta el archivo {}", "La version {} ne contient pas le fichier {}", "In Version {} fehlt die Datei {}", "Alla versione {} manca il file {}", "バージョン {} にファイル {} がありません", "버전 {}에 파일 {}이(가) 없습니다", "版本 {} 缺少文件 {}", "В версии {} нет файла {}"],
    ["A versão nova não tem a soma de verificação", "The new version has no checksum", "La versión nueva no tiene suma de verificación", "La nouvelle version n'a pas de somme de contrôle", "Die neue Version hat keine Prüfsumme", "La nuova versione non ha una somma di controllo", "新しいバージョンにチェックサムがありません", "새 버전에 체크섬이 없습니다", "新版本没有校验和", "У новой версии нет контрольной суммы"],
    ["O arquivo baixado veio corrompido; mantive a versão atual", "The downloaded file is corrupted; kept the current version", "El archivo descargado está dañado; se mantuvo la versión actual", "Le fichier téléchargé est corrompu ; la version actuelle est conservée", "Die heruntergeladene Datei ist beschädigt; die aktuelle Version bleibt erhalten", "Il file scaricato è danneggiato; mantenuta la versione attuale", "ダウンロードしたファイルが破損しているため、現在のバージョンを維持しました", "내려받은 파일이 손상되어 현재 버전을 유지했습니다", "下载的文件已损坏,已保留当前版本", "Скачанный файл повреждён; оставлена текущая версия"],
    // Janela
    ["Com o vidro, o sinap não aparece em prints e gravações", "With glass on, sinap is hidden from screenshots and recordings", "Con el cristal, sinap no aparece en capturas ni grabaciones", "Avec l'effet de verre, sinap n'apparaît pas dans les captures ni les enregistrements", "Mit Glaseffekt ist sinap auf Screenshots und Aufnahmen nicht zu sehen", "Con l'effetto vetro, sinap non appare in schermate e registrazioni", "ガラス使用中、sinap はスクリーンショットや録画に映りません", "유리 효과를 켜면 sinap이 스크린샷과 녹화에 나타나지 않습니다", "启用玻璃效果时,sinap 不会出现在截图和录屏中", "Со стеклом sinap не виден на снимках и записях экрана"],
    ["A janela do sinap já está aberta.", "The sinap window is already open.", "La ventana de sinap ya está abierta.", "La fenêtre de sinap est déjà ouverte.", "Das sinap-Fenster ist bereits geöffnet.", "La finestra di sinap è già aperta.", "sinap のウィンドウはすでに開いています。", "sinap 창이 이미 열려 있습니다.", "sinap 窗口已打开。", "Окно sinap уже открыто."],
    ["Nenhuma fonte de texto instalada no sistema.", "No fonts installed on this system.", "No hay fuentes de texto instaladas en el sistema.", "Aucune police installée sur le système.", "Auf diesem System sind keine Schriftarten installiert.", "Nessun carattere installato nel sistema.", "システムにフォントがインストールされていません。", "시스템에 설치된 글꼴이 없습니다.", "系统中没有安装字体。", "В системе не установлены шрифты."],
    ["Não achei um ambiente Wayland / X11. No terminal, use: sinap --terminal", "No Wayland / X11 session found. In a terminal, use: sinap --terminal", "No se encontró un entorno Wayland / X11. En la terminal, usa: sinap --terminal", "Aucune session Wayland / X11 trouvée. Dans un terminal, utilisez : sinap --terminal", "Keine Wayland / X11-Sitzung gefunden. Im Terminal: sinap --terminal", "Nessuna sessione Wayland / X11 trovata. Nel terminale usa: sinap --terminal", "Wayland / X11 環境が見つかりません。ターミナルでは sinap --terminal を使ってください", "Wayland / X11 세션을 찾을 수 없습니다. 터미널에서 사용: sinap --terminal", "未找到 Wayland / X11 环境。请在终端中使用:sinap --terminal", "Сеанс Wayland / X11 не найден. В терминале используйте: sinap --terminal"],
    ["Este ambiente não permite janelas flutuantes de aplicativos (falta layer-shell). Use: sinap --terminal", "This desktop doesn't support floating app windows (no layer-shell). Use: sinap --terminal", "Este entorno no permite ventanas flotantes de aplicaciones (falta layer-shell). Usa: sinap --terminal", "Cet environnement ne permet pas les fenêtres flottantes d'applications (layer-shell absent). Utilisez : sinap --terminal", "Diese Umgebung unterstützt keine schwebenden App-Fenster (layer-shell fehlt). Verwende: sinap --terminal", "Questo ambiente non supporta finestre fluttuanti di applicazioni (manca layer-shell). Usa: sinap --terminal", "この環境はフローティングウィンドウに対応していません (layer-shell がありません)。sinap --terminal を使ってください", "이 환경은 앱의 떠 있는 창을 지원하지 않습니다(layer-shell 없음). 사용: sinap --terminal", "此桌面环境不支持悬浮窗口(缺少 layer-shell)。请使用:sinap --terminal", "Эта среда не поддерживает плавающие окна (нет layer-shell). Используйте: sinap --terminal"],
    ["config.toml tem um erro; corrija para poder salvar", "config.toml has an error; fix it to be able to save", "config.toml tiene un error; corrígelo para poder guardar", "config.toml contient une erreur ; corrigez-la pour pouvoir enregistrer", "config.toml enthält einen Fehler; zum Speichern bitte korrigieren", "config.toml contiene un errore; correggilo per poter salvare", "config.toml にエラーがあります。保存するには修正してください", "config.toml에 오류가 있습니다. 저장하려면 수정하세요", "config.toml 有错误,请修正后再保存", "В config.toml ошибка; исправьте её, чтобы сохранять"],
    // Linha de comando
    ["Letra, capa e controles para qualquer player, numa janela flutuante ou no terminal", "Lyrics, cover and controls for any player, in a floating window or the terminal", "Letra, carátula y controles para cualquier reproductor, en una ventana flotante o en la terminal", "Paroles, pochette et commandes pour n'importe quel lecteur, dans une fenêtre flottante ou le terminal", "Liedtext, Cover und Steuerung für jeden Player, als schwebendes Fenster oder im Terminal", "Testo, copertina e controlli per qualsiasi lettore, in una finestra fluttuante o nel terminale", "あらゆるプレーヤーの歌詞・ジャケット・操作を、フローティングウィンドウまたはターミナルで", "모든 플레이어의 가사, 커버, 재생 제어를 떠 있는 창이나 터미널에서", "为任意播放器显示歌词、封面和控制,支持悬浮窗口或终端", "Текст, обложка и управление для любого плеера в плавающем окне или терминале"],
    ["Seguir só esta fonte (parte do nome, ex.: firefox)", "Follow only this player (part of its name, e.g. firefox)", "Seguir solo este reproductor (parte del nombre, p. ej. firefox)", "Suivre uniquement ce lecteur (partie du nom, ex. : firefox)", "Nur diesem Player folgen (Teil des Namens, z. B. firefox)", "Segui solo questo lettore (parte del nome, es. firefox)", "このプレーヤーだけに従う (名前の一部、例: firefox)", "이 플레이어만 따라가기 (이름 일부, 예: firefox)", "仅跟随此播放器(名称的一部分,如 firefox)", "Следить только за этим плеером (часть имени, напр. firefox)"],
    ["Listar as fontes abertas e sair", "List the open players and exit", "Mostrar los reproductores abiertos y salir", "Lister les lecteurs ouverts et quitter", "Geöffnete Player auflisten und beenden", "Elenca i lettori aperti ed esci", "開いているプレーヤーを一覧表示して終了", "열린 플레이어 목록을 표시하고 종료", "列出已打开的播放器并退出", "Показать открытые плееры и выйти"],
    ["Abrir a janela flutuante", "Open the floating window", "Abrir la ventana flotante", "Ouvrir la fenêtre flottante", "Schwebendes Fenster öffnen", "Apri la finestra fluttuante", "フローティングウィンドウを開く", "떠 있는 창 열기", "打开悬浮窗口", "Открыть плавающее окно"],
    ["Abrir no terminal (o padrão quando chamado de um)", "Open in the terminal (the default when run from one)", "Abrir en la terminal (predeterminado al ejecutarlo desde una)", "Ouvrir dans le terminal (par défaut lorsqu'il est lancé depuis un terminal)", "Im Terminal öffnen (Standard beim Start aus einem Terminal)", "Apri nel terminale (predefinito se avviato da un terminale)", "ターミナルで開く (ターミナルからの起動時の既定)", "터미널에서 열기 (터미널에서 실행할 때 기본값)", "在终端中打开(从终端运行时的默认方式)", "Открыть в терминале (по умолчанию при запуске из него)"],
    ["Procurar e instalar a versão mais nova", "Check for and install the latest version", "Buscar e instalar la versión más reciente", "Rechercher et installer la dernière version", "Neueste Version suchen und installieren", "Cerca e installa la versione più recente", "最新バージョンを確認してインストール", "최신 버전을 확인하고 설치", "检查并安装最新版本", "Найти и установить последнюю версию"],
    ["tocando", "playing", "reproduciendo", "en lecture", "spielt", "in riproduzione", "再生中", "재생 중", "播放中", "играет"],
    ["parado", "stopped", "detenido", "arrêté", "angehalten", "fermo", "停止", "정지됨", "已停止", "остановлен"],
    ["Nenhum player aberto.", "No players open.", "Ningún reproductor abierto.", "Aucun lecteur ouvert.", "Keine Player geöffnet.", "Nessun lettore aperto.", "開いているプレーヤーはありません。", "열린 플레이어가 없습니다.", "没有打开的播放器。", "Нет открытых плееров."],
    ["Nenhuma fonte aberta com \"{}\". Veja: sinap --fontes", "No open player matches \"{}\". See: sinap --fontes", "Ningún reproductor abierto con \"{}\". Mira: sinap --fontes", "Aucun lecteur ouvert ne correspond à « {} ». Voir : sinap --fontes", "Kein geöffneter Player passt zu „{}“. Siehe: sinap --fontes", "Nessun lettore aperto corrisponde a «{}». Vedi: sinap --fontes", "\"{}\" に一致するプレーヤーがありません。確認: sinap --fontes", "\"{}\"와(과) 일치하는 플레이어가 없습니다. 확인: sinap --fontes", "没有匹配“{}”的播放器。查看:sinap --fontes", "Нет открытого плеера с «{}». Смотрите: sinap --fontes"],
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Textos de `t("…")`, `tf("…")` no código, e os que chegam a `t` por uma tabela.
    fn used() -> Vec<String> {
        let mut out = vec![];
        let mut dirs = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                if e.path().is_dir() {
                    dirs.push(e.path());
                    continue;
                }
                if e.file_name() == "lang.rs" {
                    continue;
                }
                let src = std::fs::read_to_string(e.path()).unwrap_or_default();
                for call in ["t(", "tf("] {
                    for (i, _) in src.match_indices(call) {
                        if src[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                            continue;
                        }
                        if let Some(rest) = src[i + call.len()..].trim_start().strip_prefix('"') {
                            let end = rest.match_indices('"').find(|(j, _)| !rest[..*j].ends_with('\\')).unwrap().0;
                            out.push(rest[..end].replace("\\\"", "\""));
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn every_text_has_translations() {
        let used = used();
        assert!(used.len() > 60, "{}", used.len());
        for u in &used {
            assert!(TEXTS.iter().any(|t| t[0] == u), "falta traduzir: {u}");
        }
        for (i, t) in TEXTS.iter().enumerate() {
            let holes = |s: &str| s.matches("{}").count();
            assert!(t.iter().all(|s| !s.is_empty() && holes(s) == holes(t[0])), "{t:?}");
            assert!(TEXTS[..i].iter().all(|o| o[0] != t[0]), "repetido: {}", t[0]);
        }
    }

    #[test]
    fn finds_the_language_of_the_system() {
        for (l, want) in [
            ("pt_BR.UTF-8", "pt"),
            ("zh-Hans-CN", "zh"),
            ("ja_JP", "ja"),
            ("C", "en"),
            ("ko_KR.UTF-8", "ko"),
            ("pl_PL", "en"),
            ("", "en"),
        ] {
            assert_eq!(LANGUAGES[from_locale(l)].0, want, "{l}");
        }
    }

    #[test]
    fn fills_the_values_in_order() {
        assert_eq!(tf("{} sem tradução {}", &[&1, &4]), "1 sem tradução 4");
        assert_eq!(pick("nunca", 9), "никогда");
        assert_eq!(pick("KuGou", 9), "KuGou");
    }
}
