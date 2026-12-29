//! Escuta o que o computador está tocando, para os temas que se mexem com a música.
//! O som só passa pela memória: vira alguns números e é descartado.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub const BANDS: usize = 20;
/// Sem ninguém pedindo por este tempo, para de escutar.
const FORGET: Duration = Duration::from_secs(3);
/// Leitura mais velha que isso não vale mais.
const FRESH: Duration = Duration::from_millis(500);
/// Silêncio seguido, em segundos, para concluir que não dá para ouvir este player.
const QUIET: f32 = 2.0;

/// O som neste instante. Tudo vai de 0 a 1.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sound {
    /// Dos graves aos agudos, e a marca do pico de cada faixa.
    pub bars: [f32; BANDS],
    pub peaks: [f32; BANDS],
    pub bass: f32,
    /// Salta para 1 na batida e cai em seguida.
    pub beat: f32,
}

#[derive(Default)]
struct State {
    asked: Option<Instant>,
    running: bool,
    retry: Option<Instant>,
    heard: Option<(Sound, Instant)>,
}

/// Começa a escutar no primeiro pedido e para sozinho quando os pedidos acabam.
#[derive(Default)]
pub struct Ear(Arc<Mutex<State>>);

fn open(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Ear {
    /// O som de agora; `None` enquanto não há o que ouvir.
    pub fn hear(&self) -> Option<Sound> {
        let now = Instant::now();
        let mut s = open(&self.0);
        s.asked = Some(now);
        if !s.running && s.retry.is_none_or(|t| now >= t) {
            s.running = true;
            let state = Arc::clone(&self.0);
            std::thread::spawn(move || listen(&state));
        }
        s.heard.filter(|(_, at)| at.elapsed() < FRESH).map(|(s, _)| s)
    }
}

fn listen(state: &Arc<Mutex<State>>) {
    let wanted = {
        let state = Arc::clone(state);
        move || open(&state).asked.is_some_and(|t| t.elapsed() < FORGET)
    };
    let (mut mind, mut any) = (None, false);
    capture(wanted, |samples, rate| {
        any = true;
        let mind = mind.get_or_insert_with(|| Mind::new(rate));
        if mind.push(samples) && mind.quiet < QUIET {
            open(state).heard = Some((mind.now, Instant::now()));
        }
    });
    let mut s = open(state);
    s.running = false;
    s.heard = None;
    // Nem começou: falta o PipeWire ou não há saída de som. Tenta bem depois.
    s.retry = Some(Instant::now() + Duration::from_secs(if any { 1 } else { 60 }));
}

/// Pede ao PipeWire uma cópia do que sai na caixa. `node.passive` e a falta de
/// `node.rate` importam: sem isso, escutar prenderia a taxa em que o player toca.
#[cfg(unix)]
fn capture(wanted: impl Fn() -> bool + Send + Sync + 'static, mut push: impl FnMut(&[f32], u32)) {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    const PROPS: &str = r#"{ stream.capture.sink = true, node.passive = true, node.rate = "", stream.monitor = true,
        node.name = "sinap", application.name = "sinap", media.name = "sinap" }"#;
    // Versões antigas não conhecem --raw e mandam um cabeçalho .au antes do som.
    let wanted = Arc::new(wanted);
    for raw in [true, false] {
        let mut c = Command::new("pw-record");
        c.args(raw.then_some("--raw")).args(["--format", "f32", "--channels", "1", "--rate", "48000"]);
        c.args(["--latency", "8192", "-P", PROPS, "-"]);
        // Se o Sinap cair, o gravador vai junto.
        // SAFETY: entre o fork e o exec só há esta chamada ao sistema.
        #[cfg(target_os = "linux")]
        unsafe {
            c.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
        let Ok(mut child) = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return };
        let Some(mut out) = child.stdout.take() else { return };
        // Parado, o PipeWire não manda nada e a leitura espera: quem encerra é este outro.
        let wanted = Arc::clone(&wanted);
        let guard = std::thread::spawn(move || {
            while wanted() && matches!(child.try_wait(), Ok(None)) {
                std::thread::sleep(Duration::from_millis(200));
            }
            let _ = child.kill();
            let _ = child.wait();
        });
        let (mut bytes, mut keep, mut skip, mut any) = ([0u8; 8192], 0, None, false);
        let mut samples = Vec::with_capacity(2048);
        while let Ok(n @ 1..) = out.read(&mut bytes[keep..]) {
            let n = n + keep;
            let (start, big) = *skip.get_or_insert_with(|| match bytes {
                [b'.', b's', b'n', b'd', a, b, c, d, ..] => (u32::from_be_bytes([a, b, c, d]) as usize, true),
                _ => (0, false),
            });
            let start = if any { 0 } else { start.min(n) };
            any = true;
            let whole = start + (n - start) / 4 * 4;
            samples.clear();
            samples.extend(
                bytes[start..whole]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| if big { f32::from_be_bytes(*b) } else { f32::from_le_bytes(*b) }),
            );
            push(&samples, 48_000);
            bytes.copy_within(whole..n, 0);
            keep = n - whole;
        }
        let _ = guard.join();
        if any {
            return;
        }
    }
}

/// O Windows entrega uma cópia da saída padrão, no formato do misturador.
#[cfg(windows)]
fn capture(wanted: impl Fn() -> bool, push: impl FnMut(&[f32], u32)) {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    // SAFETY: a thread é só desta função, e fecha o COM que abriu.
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() {
            let _ = loopback(wanted, push);
            CoUninitialize();
        }
    }
}

#[cfg(windows)]
unsafe fn loopback(wanted: impl Fn() -> bool, mut push: impl FnMut(&[f32], u32)) -> windows::core::Result<()> {
    use windows::Win32::Media::Audio::*;
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
    // SAFETY: o formato e os blocos de som vêm do Windows e valem até serem devolvidos.
    unsafe {
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let client: IAudioClient = all.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let (tag, bits) = ((*format).wFormatTag, (*format).wBitsPerSample);
        let (rate, channels) = ((*format).nSamplesPerSec, usize::from((*format).nChannels).max(1));
        // 3 é ponto flutuante; no formato estendido, o mesmo número abre o subformato.
        let float = bits == 32
            && (tag == 3 || tag == 0xFFFE && { (*format.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat }.data1 == 3);
        let ready = if float {
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, format, None)
        } else {
            Err(windows::Win32::Foundation::E_NOTIMPL.into())
        };
        CoTaskMemFree(Some(format.cast()));
        ready?;
        let tap: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        let (mut mono, mut last) = (Vec::new(), Instant::now());
        // Sem nada chegando, volta a perguntar qual é a saída: ela pode ter mudado.
        while wanted() && last.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(8));
            while tap.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
                tap.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                mono.clear();
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    mono.resize(frames as usize, 0.0);
                } else {
                    let all = std::slice::from_raw_parts(data.cast::<f32>(), frames as usize * channels);
                    mono.extend(all.chunks_exact(channels).map(|c| c.iter().sum::<f32>() / channels as f32));
                }
                tap.ReleaseBuffer(frames)?;
                push(&mono, rate);
                last = Instant::now();
            }
        }
        client.Stop()
    }
}

/// Amostras por análise, e de quantas em quantas ela é refeita.
const SPAN: usize = 2048;
const HOP: usize = 512;

/// Transforma o som em faixas de frequência e batidas.
struct Mind {
    now: Sound,
    /// Segundos seguidos de silêncio.
    quiet: f32,
    /// Só uma a cada tantas amostras: placas de 96 ou 192 kHz não acrescentam nada aqui.
    skip: u32,
    turn: u32,
    sum: f32,
    past: Vec<f32>,
    fresh: usize,
    window: Vec<f32>,
    /// Limites das faixas, em posições da transformada.
    edges: [usize; BANDS + 1],
    low: (usize, usize),
    /// Segundos por análise.
    tick: f32,
    /// O mais forte dos últimos segundos, no todo e nos graves.
    top: f32,
    top_low: f32,
    was: f32,
    rise: f32,
    /// A batida mais forte dos últimos segundos.
    best: f32,
    since: f32,
}

impl Mind {
    fn new(rate: u32) -> Self {
        let skip = (rate / 44_100).max(1);
        let rate = rate as f32 / skip as f32;
        let at = |hz: f32| ((hz * SPAN as f32 / rate).round() as usize).clamp(1, SPAN / 2 - 1);
        let mut edges = std::array::from_fn(|i| at(50.0 * (14_000.0f32 / 50.0).powf(i as f32 / BANDS as f32)));
        for i in 1..edges.len() {
            edges[i] = edges[i].max(edges[i - 1] + 1);
        }
        Self {
            now: Sound::default(),
            quiet: 0.0,
            skip,
            turn: 0,
            sum: 0.0,
            past: vec![0.0; SPAN],
            fresh: 0,
            window: (0..SPAN).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SPAN as f32).cos()).collect(),
            edges,
            low: (at(40.0), at(130.0) + 1),
            tick: HOP as f32 / rate,
            top: 0.0,
            top_low: 0.0,
            was: 0.0,
            rise: 0.0,
            best: 0.0,
            since: 1.0,
        }
    }

    /// `true` quando `now` mudou.
    fn push(&mut self, samples: &[f32]) -> bool {
        let mut changed = false;
        for s in samples {
            self.sum += if s.is_finite() { *s } else { 0.0 };
            self.turn += 1;
            if self.turn < self.skip {
                continue;
            }
            self.past[SPAN - HOP + self.fresh] = self.sum / self.skip as f32;
            (self.turn, self.sum) = (0, 0.0);
            self.fresh += 1;
            if self.fresh == HOP {
                self.think();
                self.past.copy_within(HOP.., 0);
                self.fresh = 0;
                changed = true;
            }
        }
        changed
    }

    fn think(&mut self) {
        let new = &self.past[SPAN - HOP..];
        let loud = new.iter().fold(0.0f32, |a, s| a.max(s.abs()));
        self.quiet = if loud < 1e-4 { self.quiet + self.tick } else { 0.0 };

        let mut re: Vec<f32> = self.past.iter().zip(&self.window).map(|(s, w)| s * w).collect();
        let mut im = vec![0.0; SPAN];
        fourier(&mut re, &mut im);
        let power = |i: usize| re[i].hypot(im[i]) * 4.0 / SPAN as f32;

        // A música tem mais força nos graves; a inclinação equilibra as faixas.
        let bands: [f32; BANDS] = std::array::from_fn(|i| {
            let most = (self.edges[i]..self.edges[i + 1]).map(power).fold(0.0, f32::max);
            most * (i as f32 * 0.20).exp()
        });
        // Volume baixo rende o mesmo que alto: a régua é o trecho recente.
        let slow = (-self.tick / 12.0).exp();
        self.top = bands.iter().fold(self.top * slow, |a, b| a.max(*b)).max(0.002);
        for (i, b) in bands.into_iter().enumerate() {
            let level = (1.0 + (b / self.top).max(1e-5).log10() * 20.0 / 54.0).clamp(0.0, 1.0);
            let bar = &mut self.now.bars[i];
            *bar = if level > *bar { *bar + (level - *bar) * 0.75 } else { (*bar - self.tick * 2.6).max(level) };
            self.now.peaks[i] = (self.now.peaks[i] - self.tick * 0.45).max(*bar);
        }

        // Batida: os graves crescem de repente, bem mais do que vinham crescendo.
        let low = (self.low.0..self.low.1).map(power).fold(0.0, f32::max);
        self.top_low = (self.top_low * slow).max(low).max(0.002);
        let low = low / self.top_low;
        self.now.bass += (low - self.now.bass) * if low > self.now.bass { 0.7 } else { 0.16 };
        let up = (low - self.was).max(0.0);
        self.was = low;
        self.since += self.tick;
        self.now.beat *= (-self.tick * 6.5).exp();
        // Um chiado também mexe um pouco nos graves; perto do bumbo, é quase nada.
        self.best = (self.best * slow).max(up);
        if up > (self.best * 0.4).max(0.10) && up > self.rise * 2.5 && self.since > 0.22 {
            self.now.beat = 1.0;
            self.since = 0.0;
        }
        self.rise += (up - self.rise) * 0.03;
    }
}

/// Transformada rápida de Fourier; o tamanho é uma potência de 2.
fn fourier(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let (sin, cos) = (-std::f64::consts::TAU / len as f64).sin_cos();
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0f64, 0.0f64);
            for a in start..start + len / 2 {
                let b = a + len / 2;
                let (r, i) = (wr as f32, wi as f32);
                let (x, y) = (re[b] * r - im[b] * i, re[b] * i + im[b] * r);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                re[a] += x;
                im[a] += y;
                (wr, wi) = (wr * cos - wi * sin, wr * sin + wi * cos);
            }
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bumbo duas vezes por segundo sobre um acorde contínuo.
    fn drum(rate: u32, volume: f32) -> Vec<f32> {
        let tone = |t: f32, hz: f32| (std::f32::consts::TAU * hz * t).sin();
        let at = |i: u32| {
            let t = i as f32 / rate as f32;
            let b = t % 0.5;
            let chord = (tone(t, 330.0) + tone(t, 415.0) + tone(t, 3000.0)) * 0.08;
            (tone(b, 60.0) * (-b * 18.0).exp() * 0.8 + chord) * volume
        };
        (0..rate * 6).map(at).collect()
    }

    fn beats(rate: u32, volume: f32) -> usize {
        let (mut mind, mut n) = (Mind::new(rate), 0);
        for part in drum(rate, volume).chunks(256) {
            let was = mind.now.beat;
            n += usize::from(mind.push(part) && mind.now.beat > was);
        }
        n
    }

    #[test]
    fn finds_every_beat_at_any_rate_and_volume() {
        for (rate, volume) in [(44_100, 1.0), (48_000, 1.0), (48_000, 0.05), (96_000, 0.5), (192_000, 0.5)] {
            let n = beats(rate, volume);
            assert!((11..=13).contains(&n), "{rate} Hz, volume {volume}: {n} batidas");
        }
    }

    #[test]
    fn a_steady_note_has_no_beat_and_lights_its_own_band() {
        let mut mind = Mind::new(48_000);
        let note: Vec<f32> =
            (0..96_000).map(|i| (i as f32 / 48_000.0 * 1000.0 * std::f32::consts::TAU).sin()).collect();
        mind.push(&note);
        assert!(mind.now.beat < 0.01, "{}", mind.now.beat);
        let most = (0..BANDS).max_by(|a, b| mind.now.bars[*a].total_cmp(&mind.now.bars[*b])).unwrap();
        let hz = |i: usize| mind.edges[i] as f32 * 48_000.0 / SPAN as f32;
        assert!(hz(most) <= 1020.0 && hz(most + 1) >= 980.0, "faixa {most}");
    }

    #[test]
    fn silence_is_noticed() {
        let mut mind = Mind::new(48_000);
        mind.push(&vec![0.0; 48_000 * 3]);
        assert!(mind.quiet > QUIET && mind.now.bars.iter().all(|b| *b < 0.01));
    }

    /// Escuta de verdade: precisa de algo tocando. `cargo test -- --ignored --nocapture ouve`
    #[test]
    #[ignore = "usa o som do computador"]
    fn ouve() {
        let (ear, mut n, mut was, mut some) = (Ear::default(), 0, 0.0, 0);
        for _ in 0..500 {
            if let Some(s) = ear.hear() {
                some += 1;
                n += usize::from(s.beat > was + 0.3);
                was = s.beat;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        println!("leituras {some}, batidas {n}");
        assert!(some > 0, "nada ouvido");
    }
}
