//! O visual Frutiger Aero: uma paisagem com nuvens, água, grama e bolhas atrás de
//! painéis de vidro com espessura.

use super::draw::{Area, rounded};
use super::ink::*;
use crate::core::color::Rgb;
use tiny_skia::{BlendMode, FillRule, Paint, Path, PathBuilder, Pixmap, Shader, Stroke, Transform};

/// Horizontal, vertical (0 a 1) e raio em pixels lógicos.
const BUBBLES: [(f32, f32, f32); 13] = [
    (0.085, 0.50, 16.0),
    (0.17, 0.66, 7.0),
    (0.05, 0.70, 5.0),
    (0.13, 0.36, 4.0),
    (0.91, 0.44, 21.0),
    (0.80, 0.56, 9.0),
    (0.95, 0.63, 8.0),
    (0.86, 0.73, 12.0),
    (0.31, 0.79, 6.0),
    (0.70, 0.83, 7.0),
    (0.58, 0.36, 4.5),
    (0.25, 0.31, 7.0),
    (0.42, 0.68, 3.5),
];
/// Onde o céu encontra a água, e onde a água encontra a grama.
const HORIZON: f32 = 0.60;
const SHORE: f32 = 0.80;
const SUN: (f32, f32) = (0.74, 0.30);

// ---- paisagem -----------------------------------------------------------

/// O que há atrás de tudo no ponto (u, v), sem a grama e as bolhas.
fn scene(u: f32, v: f32, aspect: f32) -> Light {
    // Transições de cerca de um ponto, para as bordas não serrilharem.
    let past = |line: f32| ((v - line) / 0.004 + 0.5).clamp(0.0, 1.0);
    let shore = past(SHORE + (u * 3.1 + 0.6).sin() * 0.022 + (u * 7.0).sin() * 0.006);
    let mut c = [0.0; 3];
    if shore < 1.0 {
        c = if v > HORIZON { water(u, v, aspect) } else { sky(u, v, aspect) };
    }
    if v <= HORIZON && v > HORIZON - 0.12 {
        // Serras cobertas pela névoa, a mais distante primeiro.
        for (tall, rough, seed, near, far) in [
            (0.075, 5.0, 9.0, rgb(84, 158, 200), rgb(140, 205, 230)),
            (0.035, 9.0, 4.0, rgb(38, 128, 122), rgb(70, 160, 160)),
        ] {
            let ridge = HORIZON - tall * (0.25 + 1.1 * cloudy(u * aspect * rough + seed, seed, 4));
            let low = ((v - ridge) / (HORIZON - ridge)).clamp(0.0, 1.0);
            c = mix(c, mix(near, far, low), past(ridge));
        }
    }
    if shore > 0.0 {
        let deep = ((v - SHORE) / (1.0 - SHORE)).clamp(0.0, 1.0);
        let patch = cloudy(u * aspect * 9.0, v * 14.0, 3);
        let green = mix(rgb(112, 190, 52), rgb(18, 92, 34), deep.powf(0.7));
        c = mix(c, scaled(green, 0.78 + patch * 0.44), shore);
    }
    c
}

fn sky(u: f32, v: f32, aspect: f32) -> Light {
    let up = (v / HORIZON).clamp(0.0, 1.0);
    let mut c = mix(rgb(4, 52, 142), rgb(18, 122, 214), step(0.0, 0.6, up));
    c = mix(c, rgb(138, 214, 246), step(0.45, 1.08, up));

    let (dx, dy) = ((u - SUN.0) * aspect, v - SUN.1);
    let far = dx.hypot(dy);
    // Raios em volta do sol, de larguras irregulares.
    let turn = dy.atan2(dx);
    let ray = noise(turn * 5.0 + 20.0, 1.5) * 0.6 + noise(turn * 13.0 + 50.0, 4.5) * 0.4;
    let sun = (-far * 7.0).exp() * 0.75 + (-far * 2.4).exp() * 0.30 * (0.45 + ray);

    // Nuvens num plano acima, que se apertam perto do horizonte.
    let depth = 1.0 / (HORIZON * 1.18 - v);
    let (px, py) = ((u - 0.5) * aspect * depth * 1.15 + 3.0, depth * 1.5);
    let bend = cloudy(px * 0.8, py * 0.8, 2) * 0.9;
    let thick = cloudy(px * 1.15 + bend, py * 1.15 + bend, 5);
    let lit = cloudy((px + 0.16) * 1.15 + bend, (py - 0.16) * 1.15 + bend, 4);
    let cover = step(0.50, 0.74, thick) * 0.9;
    let shade = (0.62 + (thick - lit) * 2.6).clamp(0.0, 1.0);
    c = mix(c, mix(rgb(112, 168, 214), [1.0; 3], shade), cover * (0.55 + 0.45 * (1.0 - up)));
    screen(c, scaled([1.0, 0.97, 0.86], sun))
}

fn water(u: f32, v: f32, aspect: f32) -> Light {
    let deep = (v - HORIZON) / (SHORE - HORIZON);
    let near = 0.05 + deep;
    // Ondas mais finas ao longe.
    let wave = cloudy(u * aspect * 5.0 / near, 6.0 / near, 3) - 0.5;
    let mirror =
        sky((u + wave * 0.05 * near).clamp(0.0, 1.0), (HORIZON * (1.0 - deep * 0.75) + wave * 0.16).max(0.0), aspect);
    let mut c = mix(rgb(20, 168, 196), rgb(4, 84, 142), step(0.0, 1.1, deep));
    c = mix(c, mirror, 0.50 - deep * 0.25);
    c = screen(c, scaled([0.8, 1.0, 1.0], (wave * 1.4).max(0.0) * 0.5));
    // Caminho do sol na água.
    let path = (-((u - SUN.0) * aspect / (0.07 + deep * 0.16)).powi(2)).exp();
    let spark = step(0.60, 0.80, noise(u * aspect * 34.0 / near.sqrt(), 26.0 / near));
    screen(c, scaled([1.0, 0.99, 0.9], path * (0.22 + spark * 0.7)))
}

/// A paisagem inteira, para uma janela de `w` por `h` pixels reais.
/// `draft` sai bem mais depressa, para enquanto o tamanho muda.
pub fn view(w: u32, h: u32, scale: f32, draft: bool) -> Option<Pixmap> {
    let mut pm = Pixmap::new(w, h)?;
    let aspect = w as f32 / h as f32;
    // Tudo o que é suave sai de uma imagem menor; a conta é cara para 4K.
    let small = (if draft { 150.0 } else { 560.0 } / w.max(h) as f32).min(1.0);
    let (sw, sh) = (((w as f32 * small) as usize).max(2), ((h as f32 * small) as usize).max(2));
    let mut dots = vec![[0.0; 3]; sw * sh];
    rows(&mut dots, sw, |y, row| {
        for (x, c) in row.iter_mut().enumerate() {
            *c = scene((x as f32 + 0.5) / sw as f32, (y as f32 + 0.5) / sh as f32, aspect);
        }
    });
    let soft = Soft { w: sw, h: sh, dots };
    rows(pm.data_mut(), w as usize * 4, |y, row| {
        for (x, px) in row.chunks_exact_mut(4).enumerate() {
            let c = soft.at((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
            // Um grão mínimo evita degraus visíveis no degradê.
            let grain = hash(x as i32, y as i32) - 0.5;
            put(px, c.map(|v| v + grain / 255.0));
        }
    });

    let t = Transform::from_scale(scale, scale);
    let (lw, lh) = (w as f32 / scale, h as f32 / scale);
    let grow = (lw.min(lh) / 320.0).clamp(0.62, 3.2);
    ribbons(&mut pm, lw, lh, grow, t);
    bokeh(&mut pm, lw, lh, grow, t);
    meadow(&mut pm, lw, lh, grow, t);
    for (x, y, r) in BUBBLES {
        bubble(&mut pm, &soft, lw * x * scale, lh * y * scale, r * grow * scale);
    }
    Some(pm)
}

/// Feixes de fios de luz, que se abrem e se cruzam.
fn ribbons(pm: &mut Pixmap, w: f32, h: f32, grow: f32, t: Transform) {
    for (base, swing, spread, count, c) in
        [(0.50, 0.20, 0.15, 16, [210, 250, 255]), (0.44, -0.15, 0.11, 11, [190, 255, 214])]
    {
        for i in 0..count {
            let f = i as f32 / (count - 1) as f32;
            let y = |at: f32, bend: f32| h * (base + at * swing + (f - 0.5) * spread * bend);
            let mut p = PathBuilder::new();
            p.move_to(-4.0, y(0.7, 1.5));
            p.cubic_to(w * 0.30, y(-1.0, 0.15), w * 0.58, y(1.1, 0.7 + f * 0.5), w + 4.0, y(-0.8, 1.9));
            let Some(p) = p.finish() else { continue };
            let a = 0.14 + 0.30 * (1.0 - (f * 2.0 - 1.0).abs());
            let mut light = paint(Some(Shader::SolidColor(color((c, a)))));
            light.blend_mode = BlendMode::Screen;
            pm.stroke_path(&p, &light, &Stroke { width: 0.9 * grow.sqrt(), ..Default::default() }, t, None);
        }
    }
}

/// Luzes fora de foco e o reflexo do sol na lente.
fn bokeh(pm: &mut Pixmap, w: f32, h: f32, grow: f32, t: Transform) {
    let mut disc = |x: f32, y: f32, r: f32, c: Rgb, a: f32| {
        let Some(p) = PathBuilder::from_circle(x, y, r) else { return };
        let stops = [(0.0, (c, a * 0.45)), (0.82, (c, a * 0.7)), (0.95, (c, a * 1.5)), (1.0, (c, 0.0))];
        let mut light = glow(x, y, r, &stops);
        light.blend_mode = BlendMode::Screen;
        pm.fill_path(&p, &light, FillRule::Winding, t, None);
    };
    for i in 0..13 {
        let (a, b, s) = (hash(i, 11), hash(i, 23), hash(i, 37));
        let c = [[200, 245, 255], [214, 255, 190], [255, 255, 235]][i as usize % 3];
        disc(w * a, h * (0.28 + b * 0.62), (4.0 + s * 15.0) * grow, c, 0.08 + 0.10 * hash(i, 41));
    }
    let (sx, sy) = (w * SUN.0, h * SUN.1);
    for (f, r, c) in [
        (0.45, 8.0, [255, 240, 190]),
        (0.8, 4.0, [170, 255, 220]),
        (1.25, 13.0, [160, 215, 255]),
        (1.6, 6.0, [255, 220, 200]),
    ] {
        disc(sx + (w * 0.5 - sx) * f * 1.5, sy + (h * 0.55 - sy) * f * 1.5, r * grow, c, 0.16);
    }
}

/// Grama fio a fio, do fundo para a frente, e algumas margaridas.
fn meadow(pm: &mut Pixmap, w: f32, h: f32, grow: f32, t: Transform) {
    let line = |x: f32| h * (SHORE + (x / w * 3.1 + 0.6).sin() * 0.022 + (x / w * 7.0).sin() * 0.006);
    let blades = (w / (1.9 * grow)) as i32;
    for (layer, down_by, tall, dark, bright) in [
        (0, 0.015, 9.0, [52, 138, 40], [156, 218, 84]),
        (1, 0.075, 14.0, [26, 112, 34], [120, 204, 60]),
        (2, 0.150, 19.0, [14, 84, 30], [92, 184, 50]),
        (3, 0.235, 25.0, [6, 58, 24], [70, 162, 44]),
    ] {
        if layer >= 1 {
            for i in 0..3 {
                let x = w * (hash(i, 60 + layer) * 0.94 + 0.03);
                let y = line(x) + h * down_by - tall * grow * (0.55 + 0.4 * hash(i, 70 + layer));
                daisy(pm, x, y, (2.4 + 0.8 * layer as f32) * grow, line(x) + h * (down_by + 0.03), t);
            }
        }
        for i in 0..blades {
            let r = |k: i32| hash(i, 100 * layer + k);
            let x = (i as f32 + r(1) * 1.6) / blades as f32 * w;
            let foot = line(x) + h * (down_by + 0.03) + r(2) * 3.0;
            let size = tall * grow * (0.45 + 0.75 * r(3));
            let lean = (r(4) - 0.42) * size * 0.8;
            let half = (0.55 + 0.75 * r(5)) * grow.sqrt() * (0.8 + 0.18 * layer as f32);
            let mut p = PathBuilder::new();
            p.move_to(x - half, foot);
            p.quad_to(x - half * 0.7 + lean * 0.15, foot - size * 0.6, x + lean, foot - size);
            p.quad_to(x + half * 0.9 + lean * 0.25, foot - size * 0.5, x + half, foot);
            p.close();
            let Some(p) = p.finish() else { continue };
            let vary = 0.8 + 0.4 * r(6);
            let tint = |c: Rgb| c.map(|v| (f32::from(v) * vary).min(255.0) as u8);
            let fill = down(foot - size, foot, &[(0.0, (tint(bright), 1.0)), (1.0, (tint(dark), 1.0))]);
            pm.fill_path(&p, &fill, FillRule::Winding, t, None);
        }
    }
}

fn daisy(pm: &mut Pixmap, x: f32, y: f32, r: f32, foot: f32, t: Transform) {
    let mut stem = PathBuilder::new();
    stem.move_to(x, y);
    stem.quad_to(x + r * 0.5, (y + foot) / 2.0, x - r * 0.2, foot);
    if let Some(p) = stem.finish() {
        let green = paint(Some(Shader::SolidColor(color(([58, 140, 44], 1.0)))));
        pm.stroke_path(&p, &green, &Stroke { width: r * 0.22, ..Default::default() }, t, None);
    }
    for i in 0..9 {
        let turn = Transform::from_rotate_at(i as f32 * 40.0, x, y);
        // Vista um pouco de lado.
        let flat = Transform::from_translate(0.0, y * 0.25).pre_scale(1.0, 0.75);
        let petal =
            tiny_skia::Rect::from_xywh(x - r * 0.24, y - r, r * 0.48, r * 0.95).and_then(PathBuilder::from_oval);
        if let Some(p) = petal {
            let white = down(y - r, y, &[(0.0, ([255; 3], 1.0)), (1.0, ([196, 214, 232], 1.0))]);
            pm.fill_path(&p, &white, FillRule::Winding, t.pre_concat(flat).pre_concat(turn), None);
        }
    }
    if let Some(p) = PathBuilder::from_circle(x, y, r * 0.3) {
        let gold =
            glow(x - r * 0.1, y - r * 0.1, r * 0.4, &[(0.0, ([255, 236, 110], 1.0)), (1.0, ([236, 150, 12], 1.0))]);
        pm.fill_path(&p, &gold, FillRule::Winding, t, None);
    }
}

/// Bolha de sabão: mostra a paisagem invertida, com película colorida na borda e
/// o reflexo de uma janela.
fn bubble(pm: &mut Pixmap, soft: &Soft, cx: f32, cy: f32, r: f32) {
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let data = pm.data_mut();
    for y in ((cy - r - 1.0) as i32).max(0)..((cy + r + 2.0) as i32).min(h) {
        for x in ((cx - r - 1.0) as i32).max(0)..((cx + r + 2.0) as i32).min(w) {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r);
            let d = dx.hypot(dy);
            let cover = ((1.0 - d) * r + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let d = d.min(1.0);
            let i = (y * w + x) as usize * 4;
            let was = take(&data[i..i + 4]);
            let bent = |k: f32| (cx - dx * r * k, cy - dy * r * k);
            let (bx, by) = bent(1.3);
            let seen = soft.at((bx / w as f32).clamp(0.0, 1.0), (by / h as f32).clamp(0.0, 1.0));
            let mut c = mix(was, seen, 0.22 + 0.25 * d * d);
            // Película: a cor gira com o ângulo e a espessura.
            let rim = d.powi(5);
            let turn = dy.atan2(dx) * 1.5 + d * 7.0 + cx * 0.05;
            let film: Light = std::array::from_fn(|k| 0.62 + 0.38 * (turn + k as f32 * 2.1).cos());
            c = screen(c, scaled(film, rim * 0.62));
            c = screen(c, scaled([1.0; 3], step(0.90, 0.98, d) * (0.30 + 0.35 * (-dy).max(0.0) + 0.25 * dy.max(0.0))));
            // Janela refletida no alto à esquerda, com a cruz do caixilho.
            let (a, b) = (dx * 0.8 + dy * 0.6, -dx * 0.6 + dy * 0.8);
            let pane = step(0.50, 0.56, d) * step(0.86, 0.80, d) * step(-0.36, -0.42, a) * step(0.42, 0.34, b.abs());
            let bars = step(0.02, 0.05, b.abs());
            c = screen(c, scaled([1.0; 3], pane * bars * 0.85));
            // Luz que sai do outro lado.
            let back = (-((d - 0.74) / 0.10).powi(2)).exp() * step(0.55, 0.95, (dx * 0.6 + dy * 0.8) / d.max(0.01));
            c = screen(c, scaled([0.9, 1.0, 1.0], back * 0.5));
            put(&mut data[i..i + 4], mix(was, c, cover));
        }
    }
}

// ---- vidro --------------------------------------------------------------

/// A paisagem com a barra do alto (`head` de altura), a placa de vidro da letra e
/// a moldura da janela, quando ela tem cantos.
pub fn glazed(view: &Pixmap, head: f32, slab: Option<Area>, frame: Option<f32>, scale: f32) -> Option<Pixmap> {
    let mut pm = view.clone();
    let (w, h) = (pm.width(), pm.height());
    let block = ((5.0 * scale) as u32).max(1);
    let (bw, bh) = ((w / block).max(2), (h / block).max(2));
    // Média por blocos: o fundo visto por um vidro fosco.
    let mut dots = vec![[0.0; 3]; (bw * bh) as usize];
    let skip = 1 + block as usize / 6;
    rows(&mut dots, bw as usize, |by, row| {
        for (bx, dot) in row.iter_mut().enumerate() {
            let (bx, by) = (bx as u32, by as u32);
            let (mut sum, mut n) = ([0.0; 3], 0.0);
            for y in (by * h / bh..(by + 1) * h / bh).step_by(skip) {
                for x in (bx * w / bw..(bx + 1) * w / bw).step_by(skip) {
                    let i = (y * w + x) as usize * 4;
                    let c = take(&view.data()[i..i + 4]);
                    sum = std::array::from_fn(|k| sum[k] + c[k]);
                    n += 1.0;
                }
            }
            *dot = scaled(sum, 1.0 / f32::max(n, 1.0));
        }
    });
    let frost = Soft { w: bw as usize, h: bh as usize, dots };

    let (lw, lh) = (w as f32 / scale, h as f32 / scale);
    let all = Area::new(0.0, 0.0, lw, lh);
    rows(pm.data_mut(), w as usize * 4, |y, row| {
        let y = (y as f32 + 0.5) / scale;
        for (x, px) in row.chunks_exact_mut(4).enumerate() {
            let x = (x as f32 + 0.5) / scale;
            let mut c = take(px);
            if y < head + 7.0 {
                c = bar(c, &frost, (x / lw, y / lh), y, head);
            }
            if let Some(a) = slab {
                c = plate(c, &frost, (x / lw, y / lh), a, edge(a, 9.0, x, y), y);
            }
            if let Some(r) = frame {
                // Fio claro na borda e a luz que o vidro grosso prende por dentro.
                let d = -edge(all, r, x, y);
                c = mix(c, rgb(6, 40, 86), (1.0 - d).clamp(0.0, 1.0) * 0.75);
                c = screen(c, scaled([0.9, 1.0, 1.0], (1.0 - (d - 1.5).abs()).clamp(0.0, 1.0) * 0.62));
                c = screen(c, scaled([0.6, 0.9, 1.0], (1.0 - d / 7.0).clamp(0.0, 1.0).powi(2) * 0.22));
            }
            put(px, c);
        }
    });
    Some(pm)
}

/// Barra escura e lustrosa, com o corte de luz no meio e um clarão embaixo.
fn bar(c: Light, frost: &Soft, at: (f32, f32), y: f32, head: f32) -> Light {
    if y >= head {
        return scaled(c, 1.0 - 0.42 * (1.0 - (y - head) / 7.0).powi(2));
    }
    let f = y / head;
    let mut c = mix(frost.at(at.0, at.1), rgb(2, 34, 92), 0.56);
    // O corte sobe um pouco no meio da janela.
    let cut = 0.47 + 0.07 * (at.0 * 2.0 - 1.0).powi(2);
    let lit = screen(c, scaled([0.78, 0.93, 1.0], 0.40 - 0.24 * f / cut));
    c = mix(scaled(c, 0.82), lit, ((cut - f) * head + 0.5).clamp(0.0, 1.0));
    let low = ((f - 0.55) / 0.45).max(0.0).powi(2);
    c = screen(c, scaled([0.08, 0.72, 0.95], low * 0.66 * (1.0 - (at.0 * 2.0 - 1.0).powi(2) * 0.7)));
    let line = |d: f32| (1.0 - (y - (head - d)).abs()).clamp(0.0, 1.0);
    c = screen(c, scaled([0.75, 0.97, 1.0], line(1.6) * 0.55));
    mix(c, rgb(2, 22, 52), line(0.5) * 0.8)
}

/// Placa de vidro com sombra, borda em dois fios e reflexo curvo.
fn plate(c: Light, frost: &Soft, at: (f32, f32), a: Area, d: f32, y: f32) -> Light {
    if d > 0.5 {
        return scaled(c, 1.0 - 0.45 * (1.0 - d / 6.0).clamp(0.0, 1.0).powi(2));
    }
    // Por dentro a paisagem continua visível, mais escura e um pouco fosca.
    // Multiplicar, em vez de misturar com azul, escurece sem desbotar.
    let through = mix(c, frost.at(at.0, at.1), 0.22);
    let mut g: Light = std::array::from_fn(|i| through[i] * [0.50, 0.67, 0.80][i]);
    let f = (y - a.y) / a.h;
    let curve = a.y + (a.h * 0.40).min(70.0) * (1.0 - 0.45 * at.0 * at.0);
    let lit = (0.24 - 0.17 * (y - a.y) / (curve - a.y)) * (curve - y + 0.5).clamp(0.0, 1.0);
    g = screen(g, scaled([0.80, 0.95, 1.0], lit));
    g = screen(g, scaled([0.15, 0.75, 0.85], f.clamp(0.0, 1.0).powi(4) * 0.22));
    let line = |at: f32| (1.0 - (d + at).abs()).clamp(0.0, 1.0);
    g = screen(g, scaled([0.6, 0.9, 1.0], (1.0 + d / 6.0).clamp(0.0, 1.0).powi(2) * 0.20));
    g = screen(g, scaled([0.95, 1.0, 1.0], line(1.6) * (0.62 - 0.30 * f)));
    g = mix(g, rgb(2, 26, 60), line(0.4) * 0.65);
    mix(c, g, (0.5 - d).clamp(0.0, 1.0))
}

// ---- peças da interface -------------------------------------------------

/// Desenha as peças de vidro por cima da paisagem, em pixels lógicos.
pub struct Brush<'a> {
    pub pm: &'a mut Pixmap,
    pub scale: f32,
}

impl Brush<'_> {
    fn fill(&mut self, p: Option<Path>, paint: &Paint) {
        if let Some(p) = p {
            let t = Transform::from_scale(self.scale, self.scale);
            self.pm.fill_path(&p, paint, FillRule::Winding, t, None);
        }
    }

    fn line(&mut self, a: Area, r: f32, c: (Rgb, f32), width: f32) {
        if let Some(p) = rounded(a, r) {
            let (t, s) = (Transform::from_scale(self.scale, self.scale), Stroke { width, ..Default::default() });
            self.pm.stroke_path(&p, &paint(Some(Shader::SolidColor(color(c)))), &s, t, None);
        }
    }

    pub fn shadow(&mut self, a: Area, r: f32, strength: f32) {
        for i in 0..4 {
            let a = Area { y: a.y + 1.0, ..grown(a, 0.5 + i as f32) };
            self.line(a, r + i as f32, ([0, 14, 40], strength * (1.0 - i as f32 / 4.0)), 1.2);
        }
    }

    /// Cápsula escura onde ficam os botões do player.
    pub fn dock(&mut self, a: Area) {
        let r = a.h / 2.0;
        self.shadow(a, r, 0.28);
        let body = [
            (0.0, ([116, 160, 200], 0.95)),
            (0.48, ([34, 78, 128], 0.95)),
            (0.52, ([6, 32, 72], 0.95)),
            (1.0, ([24, 116, 176], 0.95)),
        ];
        self.fill(rounded(a, r), &down(a.y, a.y + a.h, &body));
        self.line(grown(a, -0.5), r - 0.5, ([220, 245, 255], 0.55), 0.9);
    }

    /// Botão em forma de gota; `over` acende com o mouse em cima.
    pub fn orb(&mut self, a: Area, c: Rgb, over: bool) {
        let (x, y, r) = (a.x + a.w / 2.0, a.y + a.h / 2.0, a.w.min(a.h) / 2.0);
        let ring = |r: f32| PathBuilder::from_circle(x, y, r);
        let part = |f: f32| c.map(|v| (f32::from(v) * f).min(255.0) as u8);
        if over {
            self.fill(ring(r * 1.5), &glow(x, y, r * 1.5, &[(0.55, (c, 0.75)), (1.0, (c, 0.0))]));
        }
        // Aro de metal, corpo escuro no alto e aceso embaixo.
        self.fill(ring(r), &down(y - r, y + r, &[(0.0, ([248, 252, 255], 1.0)), (1.0, ([96, 134, 172], 1.0))]));
        self.fill(
            ring(r - 1.0),
            &down(y - r, y + r, &[(0.0, (part(0.62), 1.0)), (0.55, (part(0.34), 1.0)), (1.0, (c, 1.0))]),
        );
        let light = c.map(|v| v.saturating_add(120));
        let k = if over { 1.0 } else { 0.8 };
        self.fill(ring(r - 1.0), &glow(x, y + r * 0.95, r * 1.15, &[(0.0, (light, k)), (1.0, (light, 0.0))]));
        let cap = tiny_skia::Rect::from_xywh(x - r * 0.72, y - r * 0.86, r * 1.44, r * 0.92);
        let shine = down(y - r * 0.86, y + r * 0.06, &[(0.0, ([255; 3], 0.92)), (1.0, ([255; 3], 0.14))]);
        self.fill(cap.and_then(PathBuilder::from_oval), &shine);
    }

    /// Realce de item, como o de uma lista do Windows 7: vidro aceso com dois fios.
    pub fn pill(&mut self, a: Area, r: f32, strength: f32) {
        let c = |c: Rgb, k: f32| (c, k * strength);
        let body = [
            (0.0, c([210, 246, 255], 0.62)),
            (0.49, c([110, 206, 245], 0.40)),
            (0.51, c([28, 140, 214], 0.46)),
            (1.0, c([84, 226, 246], 0.62)),
        ];
        self.fill(rounded(a, r), &down(a.y, a.y + a.h, &body));
        self.line(grown(a, -0.4), r, c([4, 54, 110], 0.55), 0.8);
        self.line(grown(a, -1.3), r - 1.0, c([240, 253, 255], 0.75), 0.9);
    }

    /// Linha do tempo: um sulco no vidro com líquido verde dentro.
    pub fn tube(&mut self, a: Area, part: f32) {
        let r = a.h / 2.0;
        self.fill(rounded(a, r), &down(a.y, a.y + a.h, &[(0.0, ([0, 12, 34], 0.80)), (1.0, ([20, 80, 130], 0.60))]));
        self.line(Area { y: a.y + 0.5, ..a }, r, ([190, 230, 255], 0.35), 0.6);
        let full = Area { w: (a.w * part).max(a.h), ..a };
        let green = [
            (0.0, ([226, 255, 170], 1.0)),
            (0.45, ([128, 224, 48], 1.0)),
            (0.55, ([64, 176, 10], 1.0)),
            (1.0, ([172, 246, 84], 1.0)),
        ];
        self.fill(rounded(full, r), &down(a.y, a.y + a.h, &green));
        // A ponta brilha.
        let (x, y) = (full.x + full.w - r, a.y + r);
        let tip = [(0.0, ([255, 255, 230], 1.0)), (0.35, ([200, 255, 120], 0.65)), (1.0, ([140, 255, 60], 0.0))];
        self.fill(PathBuilder::from_circle(x, y, a.h * 1.9), &glow(x, y, a.h * 1.9, &tip));
    }

    /// Capa como uma foto sob vidro: reflexo cortado em curva e moldura clara.
    pub fn photo(&mut self, side: f32, r: f32) {
        let mut p = PathBuilder::new();
        p.move_to(0.0, 0.0);
        p.line_to(side, 0.0);
        p.line_to(side, side * 0.30);
        p.quad_to(side * 0.55, side * 0.42, 0.0, side * 0.66);
        p.close();
        self.fill(p.finish(), &down(0.0, side * 0.66, &[(0.0, ([255; 3], 0.58)), (1.0, ([255; 3], 0.10))]));
        let a = Area::new(0.0, 0.0, side, side);
        self.line(grown(a, -1.6), r - 1.6, ([0, 20, 50], 0.45), 0.8);
        self.line(grown(a, -0.7), r - 0.7, ([250, 254, 255], 0.95), 1.4);
    }
}

#[cfg(test)]
mod tests {
    use super::{Area, glazed, view};

    #[test]
    fn covers_every_size() {
        for (w, h, scale) in [(1, 1, 1.0), (40, 9, 1.0), (340, 220, 1.0), (425, 275, 1.25), (680, 440, 2.0)] {
            let land = view(w, h, scale, false).unwrap();
            let slab = Area::new(5.0, 60.0, w as f32 / scale - 10.0, h as f32 / scale - 65.0);
            let done = glazed(&land, 57.0, Some(slab), Some(14.0), scale).unwrap();
            assert!(land.data().chunks_exact(4).chain(done.data().chunks_exact(4)).all(|p| p[3] == 255), "{w}x{h}");
        }
    }

    /// `cargo test --release cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn cost() {
        for (w, h, scale) in [(340, 220, 1.0), (340, 480, 1.0), (1920, 1080, 1.0), (3840, 2160, 2.0)] {
            let t = std::time::Instant::now();
            let land = view(w, h, scale, false).unwrap();
            let a = t.elapsed();
            let slab = Area::new(5.0, 60.0, w as f32 / scale - 10.0, h as f32 / scale - 65.0);
            glazed(&land, 57.0, Some(slab), None, scale).unwrap();
            let b = t.elapsed() - a;
            let t = std::time::Instant::now();
            view(w, h, scale, true).unwrap();
            println!("{w}x{h}: paisagem {a:?}, vidro {b:?}, rascunho {:?}", t.elapsed());
        }
    }
}
