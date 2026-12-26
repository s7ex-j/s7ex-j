//! La ciudad completa, las tarjetas de cada repo y la avenida de semanas.

use crate::plano::{Azar, Color, Plano, Punto};
use crate::{Cosa, Mundo, Tipo};
use std::f32::consts::TAU;

pub struct Repo {
    pub nombre: &'static str,
    pub archivo: &'static str,
    pub letrero: &'static str,
    pub color: Color,
    /// (título, descripción) en español e inglés.
    pub textos: [(&'static str, &'static str); 2],
}

macro_rules! repo {
    ($n:literal, $a:literal, $l:literal, $c:literal, $es:expr, $en:expr) => {
        Repo { nombre: $n, archivo: $a, letrero: $l, color: Color::hex($c), textos: [$es, $en] }
    };
}

pub const REPOS: [Repo; 8] = [
    repo!("dashboard-demanda-delivery", "dashboard", "DASHBOARD", 0x3B82C4,
        ("Dashboard de demanda", "456,548 pedidos en SQL y Power BI"), ("Demand dashboard", "456,548 orders in SQL and Power BI")),
    repo!("demanda-delivery-v2", "elasticidad", "ELASTICIDAD", 0xE2557B,
        ("Elasticidad en delivery", "Qué pasa cuando sube el precio"), ("Delivery elasticity", "What happens when prices rise")),
    repo!("A.N.D.R.E-Modelo-predictivo-mundiales", "andre", "A.N.D.R.E.", 0xF2B134,
        ("A.N.D.R.E.", "60.6 % de acierto en 4,098 partidos"), ("A.N.D.R.E.", "60.6% right over 4,098 matches")),
    repo!("Dophamine", "dophamine", "DOPHAMINE", 0x25A872,
        ("Dophamine", "Entreno, comida y peso en una app"), ("Dophamine", "Training, food and weight in one app")),
    repo!("theyso", "theyso", "THEYSO", 0x7A63D1,
        ("Theyso", "Tu PC con agentes, desde el celular"), ("Theyso", "Your PC's agents, from your phone")),
    repo!("plantillas-latex-ieee-apa7", "latex", "LATEX", 0xEF7B52,
        ("Plantillas LaTeX", "IEEE y APA 7 listas para usar"), ("LaTeX templates", "IEEE and APA 7, ready to use")),
    repo!("telar", "telar", "TELAR", 0x20A4A8,
        ("Telar", "Webs con idea propia, también en 3D"), ("Telar", "Web pages with their own idea, 3D too")),
    repo!("mussc", "mussc", "MUSSC", 0xD9583B,
        ("Mussc", "Ensaya en grupo desde un audio"), ("Mussc", "Band practice from any audio file")),
];

const AUTOS: [Color; 6] = [
    Color::hex(0xE2557B), Color::hex(0xFFD35C), Color::hex(0x3B82C4), Color::hex(0xFFFFFF), Color::hex(0x20A4A8), Color::hex(0xEF7B52),
];
const BLANCO: Color = Color::hex(0xFFFFFF);
const TINTA: Color = Color::hex(0x22313F);

fn commits(m: &Mundo, i: usize) -> f32 {
    m.resumen.commits.get(REPOS[i].nombre).copied().unwrap_or(0) as f32
}

/// Altura según los commits de seis meses. Crece menos cuanto más hay, para que ninguno se salga del dibujo.
fn altura(m: &Mundo, i: usize) -> f32 {
    let mayor = (0..REPOS.len()).map(|j| commits(m, j)).fold(20.0, f32::max);
    2.4 + 5.6 * (commits(m, i) / mayor).powf(0.75)
}

fn mas_alto(m: &Mundo) -> usize {
    (0..REPOS.len()).max_by(|a, b| altura(m, *a).total_cmp(&altura(m, *b))).unwrap_or(0)
}

const LADO: f32 = 2.6;

/// Dibuja el edificio del repo `i` y devuelve la altura de su azotea.
fn edificio(p: &mut Plano, m: &Mundo, i: usize, a: f32, b: f32, t: f32, con_term: bool) -> f32 {
    let (h, c, w) = (altura(m, i), REPOS[i].color, LADO);
    let sombra = [p.iso(a + w, b + 0.1, 0.0), p.iso(a + w + h * 0.3, b + 0.1 + h * 0.1, 0.0), p.iso(a + w + h * 0.3, b + w + h * 0.1, 0.0), p.iso(a + w, b + w, 0.0)];
    p.poli_luz(Color::hex(0x0F2B3C), 0.16, &sombra);
    p.caja(a - 0.15, b - 0.15, w + 0.3, w + 0.3, 0.0, 0.18, Color::hex(0xD8DEE6));
    let semilla = i as u32 * 7 + 3;
    let filas = |h: f32| (h * 1.25).round().max(1.0) as u32;
    if i % 3 == 1 {
        let h1 = h * 0.6;
        p.caja(a, b, w, w, 0.18, h1, c);
        p.ventanas(a, b, w, w, 1.0, h1 - 1.0, 4, filas(h1 - 1.0), t, semilla);
        p.caja(a + 0.4, b + 0.4, w - 0.8, w - 0.8, 0.18 + h1, h - h1, c.tono(0.2));
        p.ventanas(a + 0.4, b + 0.4, w - 0.8, w - 0.8, 0.3 + h1, h - h1 - 0.3, 3, filas(h - h1 - 0.3), t, semilla + 1);
    } else {
        p.caja(a, b, w, w, 0.18, h, c);
        p.ventanas(a, b, w, w, 1.0, h - 1.0, 4, filas(h - 1.0), t, semilla);
    }
    p.letrero(a + 0.12, b + w, w - 0.24, 0.95, 0.62, REPOS[i].letrero);
    let z = 0.18 + h;
    if con_term {
        let (x, y) = p.iso(a + w / 2.0, b + w / 2.0, z);
        let s = p.u * 4.4;
        let y = y - s * 0.89 + (TAU * t).sin() * 3.0;
        p.agregar(format_args!(r#"<image x="{:.1}" y="{y:.1}" width="{s:.1}" height="{s:.1}" xlink:href="{}"/>"#, x - s / 2.0, m.term));
    } else {
        azotea(p, i, a, b, z);
    }
    z
}

/// Cada azotea lleva algo que dice de qué va el proyecto.
fn azotea(p: &mut Plano, i: usize, a: f32, b: f32, z: f32) {
    let madera = Color::hex(0x7A5238);
    match REPOS[i].archivo {
        "dashboard" => {
            for (j, h) in [0.5, 0.9, 1.4].into_iter().enumerate() {
                p.caja(a + 0.4 + j as f32 * 0.65, b + 1.0, 0.45, 0.45, z, h, Color::hex(0xFFD35C));
            }
        }
        "elasticidad" => {
            for (j, h) in [1.5, 0.85, 0.5, 0.35].into_iter().enumerate() {
                p.caja(a + 0.62 + j as f32 * 0.36, b + 1.15, 0.3, 0.3, z, h, BLANCO);
            }
        }
        "andre" => {
            let (x, y) = p.iso(a + 1.3, b + 1.3, z + 0.75);
            let u = p.u;
            p.elipse(BLANCO, 1.0, (x, y), u * 0.75, u * 0.75);
            p.elipse(TINTA, 1.0, (x, y), u * 0.2, u * 0.2);
            for k in 0..5 {
                let g = k as f32 * TAU / 5.0 + 0.3;
                p.elipse(TINTA, 1.0, (x + g.cos() * u * 0.52, y + g.sin() * u * 0.52), u * 0.14, u * 0.14);
            }
        }
        "dophamine" => {
            p.caja(a + 0.25, b + 1.1, 0.35, 0.6, z, 1.0, TINTA);
            p.caja(a + 0.6, b + 1.3, 1.4, 0.2, z + 0.4, 0.2, Color::hex(0xCFD8E3));
            p.caja(a + 2.0, b + 1.1, 0.35, 0.6, z, 1.0, TINTA);
        }
        "theyso" => {
            p.caja(a + 0.8, b + 1.1, 0.95, 0.2, z, 1.7, TINTA);
            let pantalla = [p.iso(a + 0.9, b + 1.3, z + 0.2), p.iso(a + 1.65, b + 1.3, z + 0.2), p.iso(a + 1.65, b + 1.3, z + 1.55), p.iso(a + 0.9, b + 1.3, z + 1.55)];
            p.poli_luz(Color::hex(0x8FF0D6), 1.0, &pantalla);
        }
        "latex" => {
            for k in 0..4 {
                let k = k as f32;
                p.caja(a + 0.6 + k * 0.1, b + 0.6 + k * 0.1, 1.1, 1.1, z + k * 0.14, 0.12, if k == 2.0 { REPOS[i].color } else { BLANCO });
            }
        }
        "telar" => {
            p.caja(a + 0.4, b + 1.2, 0.15, 0.15, z, 1.6, madera);
            for (k, c) in [0xFFD35C, 0xE2557B, 0xFFFFFF].into_iter().enumerate() {
                p.caja(a + 0.6, b + 1.25, 1.35, 0.06, z + 0.2 + k as f32 * 0.42, 0.34, Color::hex(c));
            }
            p.caja(a + 2.0, b + 1.2, 0.15, 0.15, z, 1.6, madera);
            p.caja(a + 0.4, b + 1.2, 1.75, 0.15, z + 1.5, 0.15, madera);
        }
        _ => {
            p.caja(a + 0.7, b + 1.2, 0.5, 0.4, z, 0.35, BLANCO);
            p.caja(a + 1.05, b + 1.2, 0.15, 0.15, z + 0.3, 1.2, BLANCO);
            p.caja(a + 1.65, b + 1.2, 0.5, 0.4, z, 0.35, BLANCO);
            p.caja(a + 2.0, b + 1.2, 0.15, 0.15, z + 0.3, 1.2, BLANCO);
            p.caja(a + 1.05, b + 1.2, 1.1, 0.15, z + 1.45, 0.28, BLANCO);
        }
    }
}

fn cielo(p: &mut Plano, t: f32) {
    let (w, h) = (p.ancho as f32, p.alto as f32);
    let (arriba, abajo) = if p.noche { ("#0b1030", "#2b2f63") } else { ("#bfe9f5", "#f3fbf4") };
    p.agregar(format_args!(
        r#"<defs><linearGradient id="c" x2="0" y2="1"><stop stop-color="{arriba}"/><stop offset="1" stop-color="{abajo}"/></linearGradient></defs><rect width="{w}" height="{h}" fill="url(#c)"/>"#
    ));
    if p.noche {
        let mut r = Azar(11);
        for k in 0..70 {
            let (x, y, s) = (r.sig() * w, r.sig() * h * 0.6, 0.8 + r.sig() * 1.3);
            let brillo = 0.45 + 0.4 * (TAU * (t * 2.0 + k as f32 / 9.0)).sin();
            p.agregar(format_args!(r##"<circle cx="{x:.1}" cy="{y:.1}" r="{s:.1}" fill="#fff" fill-opacity="{brillo:.2}"/>"##));
        }
        p.agregar(format_args!(r##"<circle cx="150" cy="104" r="44" fill="#f7ecc9"/><circle cx="134" cy="94" r="8" fill="#e6d8ab"/><circle cx="166" cy="118" r="11" fill="#e6d8ab"/><circle cx="160" cy="86" r="5" fill="#e6d8ab"/>"##));
    } else {
        p.agregar(format_args!(r##"<circle cx="150" cy="104" r="46" fill="#ffe08a"/><circle cx="150" cy="104" r="36" fill="#fff0b8"/>"##));
    }
    let alfa = if p.noche { 0.13 } else { 0.85 };
    for (k, (x, y, s)) in [(290.0, 190.0, 1.0), (1120.0, 110.0, 1.1), (1010.0, 210.0, 0.7), (60.0, 330.0, 0.8)].into_iter().enumerate() {
        let dx = (TAU * t + k as f32).sin() * 12.0;
        p.agregar(format_args!(r##"<g fill="#fff" fill-opacity="{alfa}" transform="translate({:.1} {y}) scale({s})"><path d="M-62 24a24 24 0 0 1 14-44 36 36 0 0 1 66-10 28 28 0 0 1 40 26 15 15 0 0 1 2 28z"/></g>"##, x + dx));
    }
}

fn globo(p: &mut Plano, (x, y): Punto, s: f32, c: Color) {
    p.agregar(format_args!(
        r##"<g transform="translate({x:.1} {y:.1}) scale({s})"><path d="M-34-6a34 34 0 1 1 68 0c0 20-20 32-24 44h-20c-4-12-24-24-24-44z" fill="{c}"/><path d="M-13-6a13 34 0 1 1 26 0c0 20-6 32-8 44h-10c-2-12-8-24-8-44z" fill="#fff" fill-opacity=".75"/><path d="M-9 38l3 14M9 38l-3 14" stroke="#5b4636" stroke-width="1.6"/><rect x="-8" y="51" width="16" height="12" rx="2" fill="#7a5238"/></g>"##
    ));
}

/// El barrio de visitas: manzanas de cuatro lotes que se suman delante de la ciudad.
const LOTES: usize = 4;
const MANZANAS: usize = 6;
const LARGO: f32 = 5.1;
const FONDO: f32 = 6.0;
const INICIO: f32 = 10.0;

/// Siempre queda al menos un lote libre a la vista, hasta llegar al tope.
fn manzanas(m: &Mundo) -> usize {
    (m.estado.cosas.len() / LOTES + 1).min(MANZANAS)
}

fn lote(k: usize) -> (f32, f32) {
    (-1.6 + (k % LOTES) as f32 * LARGO, INICIO + (k / LOTES) as f32 * FONDO)
}

fn calle(p: &mut Plano, a: f32, b: f32, w: f32, d: f32) {
    let q = [p.iso(a, b, 0.0), p.iso(a + w, b, 0.0), p.iso(a + w, b + d, 0.0), p.iso(a, b + d, 0.0)];
    p.poli(Color::hex(0x5B6B7F), &q);
}

fn linea(p: &mut Plano, b: f32) {
    for k in 0..20 {
        let a = -1.4 + k as f32;
        let q = [p.iso(a, b - 0.03, 0.0), p.iso(a + 0.4, b - 0.03, 0.0), p.iso(a + 0.4, b + 0.03, 0.0), p.iso(a, b + 0.03, 0.0)];
        p.poli(Color::hex(0xEEF3F7), &q);
    }
}

/// La imagen crece con el barrio: la escala no cambia hasta que ya no cabe a lo ancho.
pub fn ciudad(m: &Mundo, noche: bool, t: f32) -> Plano {
    let filas = manzanas(m);
    let (u, fin) = (26.5, INICIO + filas as f32 * FONDO);
    let (izq, der) = ((fin + 1.6) * u * 0.866, 20.4 * u * 0.866);
    let ancho = (izq + der + 150.0).max(1280.0) as u32 / 2 * 2;
    let arriba = 250.0;
    let alto = (arriba + (18.8 + fin) * u * 0.5 + 0.7 * u + 26.0) as u32 / 2 * 2;
    let mut p = Plano::nuevo(ancho, alto, noche);
    cielo(&mut p, t);
    p.u = u;
    p.origen = ((ancho as f32 + izq - der) / 2.0, arriba);
    globo(&mut p, (ancho as f32 - 330.0, 110.0 + (TAU * t).sin() * 9.0), 0.8, AUTOS[2]);

    p.caja(-1.6, -1.6, 20.4, fin + 1.6, -0.7, 0.7, Color::hex(0x6CC18F));
    for b in [3.1, 7.9] {
        calle(&mut p, -1.6, b, 20.4, 1.0);
        linea(&mut p, b + 0.5);
    }
    for a in [3.1, 7.7, 12.3] {
        calle(&mut p, a, -1.6, 1.0, 11.6);
    }

    // Los más altos van en la fila de atrás.
    let mut orden: Vec<usize> = (0..REPOS.len()).collect();
    orden.sort_by(|a, b| altura(m, *b).total_cmp(&altura(m, *a)));
    let reina = mas_alto(m);
    for fila in 0..2 {
        let b = fila as f32 * 4.6 + 0.2;
        for (k, i) in [orden[fila * 4 + 1], orden[fila * 4], orden[fila * 4 + 2], orden[fila * 4 + 3]].into_iter().enumerate() {
            let a = k as f32 * 4.6 + 0.2;
            edificio(&mut p, m, i, a, b, t, i == reina);
            p.arbol(a + 2.72, b + 2.72, 0.85);
        }
        transito(&mut p, fila, t);
    }
    for (a, b) in [(17.5, 0.3), (18.3, 0.75), (17.5, 1.2), (18.3, 1.65), (17.5, 4.8), (18.3, 5.25), (17.5, 5.7)] {
        p.arbol(a, b, 1.0);
    }

    for f in 0..filas {
        for k in f * LOTES..(f + 1) * LOTES {
            terreno(&mut p, k, m.estado.cosas.get(k), t);
        }
        let b = INICIO + f as f32 * FONDO + FONDO - 1.05;
        calle(&mut p, -1.6, b, 20.4, 1.0);
        linea(&mut p, b + 0.5);
        let ida = f % 2 == 0;
        let avance = (t * 19.2 + f as f32 * 5.3 + 2.0) % 19.2;
        p.auto(if ida { -1.5 + avance } else { 17.6 - avance }, b + if ida { 0.48 } else { 0.03 }, AUTOS[(f + 1) % 6], ida);
    }
    if let Some(c) = m.estado.cosas.last() {
        marca(&mut p, m.estado.cosas.len() - 1, c.tipo, t);
    }
    if m.estado.garua {
        lluvia(&mut p, t);
    }
    p
}

/// Un color fijo para cada visita.
fn color_de(c: &Cosa) -> Color {
    let n = c.de.bytes().fold(c.numero, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    [0xE2557B, 0xF2B134, 0x3B82C4, 0xEF7B52, 0x20A4A8, 0x7A63D1, 0xD9583B].map(Color::hex)[(n % 7) as usize]
}

fn terreno(p: &mut Plano, k: usize, cosa: Option<&Cosa>, t: f32) {
    let (a, b) = lote(k);
    let suelo = if cosa.is_some() { 0xA9DDB4 } else { 0xD9CDA6 };
    p.caja(a + 0.15, b + 0.15, LARGO - 0.3, FONDO - 1.35, 0.0, 0.1, Color::hex(suelo));
    let (cx, cy) = (a + LARGO / 2.0, b + 2.05);
    match cosa {
        Some(c) => {
            let color = color_de(c);
            p.sombra = 0.16;
            match c.tipo {
                Tipo::Casa => casa(p, cx - 1.35, cy - 1.15, color),
                Tipo::Arbol => {
                    p.arbol(cx - 1.5, cy + 0.3, 1.5);
                    p.arbol(cx + 0.1, cy, 3.3);
                }
                Tipo::Auto => auto_estacionado(p, cx - 1.7, cy - 0.7, color),
                Tipo::Globo => {
                    let (x, y) = p.iso(cx, cy, 0.1);
                    let dy = (TAU * t + k as f32).sin() * 5.0;
                    p.caja(cx - 0.4, cy - 0.4, 0.8, 0.8, 0.1, 0.15, Color::hex(0x7A5238));
                    p.agregar(format_args!(r##"<path d="M{x:.1} {:.1}V{:.1}" stroke="#e9dcc0" stroke-width="2"/>"##, y - 3.0, y - 22.0 + dy));
                    globo(p, (x, y - 96.0 + dy), 1.2, color);
                }
            }
            let nombre: String = if c.de.chars().count() > 14 { c.de.chars().take(13).chain(['…']).collect() } else { c.de.clone() };
            cartel(p, a, b, &nombre);
            p.sombra = 0.42;
        }
        None => cartel(p, a, b, "+"),
    }
}

fn cartel(p: &mut Plano, a: f32, b: f32, texto: &str) {
    let largo = if texto == "+" { 1.3 } else { LARGO - 0.9 };
    let (a, b) = (a + (LARGO - largo) / 2.0, b + FONDO - 1.75);
    for x in [a + 0.2, a + largo - 0.35] {
        p.caja(x, b, 0.15, 0.12, 0.1, 0.35, Color::hex(0x7A5238));
    }
    p.caja(a, b, largo, 0.14, 0.4, 1.02, Color::hex(0x12263A));
    p.letrero(a, b + 0.14, largo, 0.4, 1.02, texto);
}

fn casa(p: &mut Plano, a: f32, b: f32, c: Color) {
    let (w, d, h) = (2.7, 2.1, 1.7);
    p.caja(a, b, w, d, 0.1, h, Color::hex(0xFFF3DC));
    let z = 0.1 + h;
    // Techo a dos aguas con la cumbrera a lo largo de `a`.
    let (al, m) = (0.2, b + d / 2.0);
    let (c1, c2) = (p.iso(a - al, m, z + 1.25), p.iso(a + w + al, m, z + 1.25));
    let frontis = [p.iso(a + w, b, z), p.iso(a + w, b + d, z), p.iso(a + w, m, z + 1.1)];
    p.poli(Color::hex(0xFFF3DC).tono(-0.26), &frontis);
    let atras = [c1, c2, p.iso(a + w + al, b - al, z - 0.1), p.iso(a - al, b - al, z - 0.1)];
    let frente = [c1, c2, p.iso(a + w + al, b + d + al, z - 0.1), p.iso(a - al, b + d + al, z - 0.1)];
    p.poli(c.tono(0.25), &atras);
    p.poli(c, &frente);
    let cara = |p: &Plano, x0: f32, x1: f32, z0: f32, z1: f32| [p.iso(a + x0, b + d, z0), p.iso(a + x1, b + d, z0), p.iso(a + x1, b + d, z1), p.iso(a + x0, b + d, z1)];
    let puerta = cara(p, 1.05, 1.65, 0.1, 1.25);
    p.poli(Color::hex(0x7A5238), &puerta);
    for x in [0.3, 1.95] {
        let v = cara(p, x, x + 0.5, 0.65, 1.2);
        p.poli_luz(Color::hex(if p.noche { 0xFFE08A } else { 0x8FC7E8 }), 1.0, &v);
    }
    let lado = [p.iso(a + w, b + 0.7, 0.65), p.iso(a + w, b + 1.4, 0.65), p.iso(a + w, b + 1.4, 1.25), p.iso(a + w, b + 0.7, 1.25)];
    p.poli_luz(Color::hex(if p.noche { 0xFFE08A } else { 0x8FC7E8 }), 1.0, &lado);
    p.arbol(a + w + 0.75, b + d + 0.1, 1.2);
}

fn auto_estacionado(p: &mut Plano, a: f32, b: f32, c: Color) {
    let negro = Color::hex(0x1B2430);
    p.caja(a - 0.3, b - 0.35, 4.0, 2.2, 0.1, 0.05, Color::hex(0x8592A3));
    p.caja(a, b, 3.4, 1.5, 0.45, 0.65, c);
    p.caja(a + 0.75, b + 0.12, 1.75, 1.26, 1.1, 0.62, c.tono(0.1));
    let vidrio = Color::hex(if p.noche { 0x8FB8E8 } else { 0xCFEBFA });
    for (x0, x1) in [(0.88, 1.55), (1.68, 2.36)] {
        let v = [p.iso(a + x0, b + 1.38, 1.16), p.iso(a + x1, b + 1.38, 1.16), p.iso(a + x1, b + 1.38, 1.62), p.iso(a + x0, b + 1.38, 1.62)];
        p.poli_luz(vidrio, 1.0, &v);
    }
    let parabrisas = [p.iso(a + 2.5, b + 0.24, 1.16), p.iso(a + 2.5, b + 1.26, 1.16), p.iso(a + 2.5, b + 1.26, 1.62), p.iso(a + 2.5, b + 0.24, 1.62)];
    p.poli_luz(vidrio.tono(-0.15), 1.0, &parabrisas);
    for y in [0.15, 1.0] {
        let faro = [p.iso(a + 3.4, b + y, 0.75), p.iso(a + 3.4, b + y + 0.35, 0.75), p.iso(a + 3.4, b + y + 0.35, 0.95), p.iso(a + 3.4, b + y, 0.95)];
        p.poli_luz(Color::hex(0xFFF0B8), 1.0, &faro);
    }
    // Ruedas en el plano del costado.
    for x in [0.75, 2.65] {
        let (px, py) = p.iso(a + x, b + 1.52, 0.5);
        let r = 0.36 * p.u;
        p.agregar(format_args!(
            r##"<g transform="matrix(.866 .5 0 1 {px:.1} {py:.1})"><circle r="{r:.1}" fill="{negro}"/><circle r="{:.1}" fill="#c9d3de"/></g>"##,
            r * 0.45
        ));
    }
}

/// Flecha que rebota sobre la visita más reciente.
fn marca(p: &mut Plano, k: usize, tipo: Tipo, t: f32) {
    let (a, b) = lote(k);
    let alto = match tipo {
        Tipo::Casa => 3.6,
        Tipo::Arbol => 4.3,
        Tipo::Auto => 2.2,
        Tipo::Globo => 5.6,
    };
    let (x, y) = p.iso(a + LARGO / 2.0, b + 2.05, alto);
    let y = y - (TAU * t * 2.0).sin().abs() * 10.0;
    p.agregar(format_args!(
        r##"<path d="M{x:.1} {y:.1}l-13-16h7v-16h12v16h7z" fill="#ffd84d" stroke="#12263a" stroke-width="2.5" stroke-linejoin="round"/>"##
    ));
}

/// Acercamiento a un lote, o a la azotea de Term si todavía no hay visitas.
pub fn de_cerca(m: &Mundo, numero: Option<u32>, noche: bool) -> Plano {
    let mut p = ciudad(m, noche, 0.12);
    let pos = match numero {
        Some(n) => m.estado.cosas.iter().position(|c| c.numero == n),
        None => m.estado.cosas.len().checked_sub(1),
    };
    let (x, y) = match pos {
        Some(k) => {
            let (a, b) = lote(k);
            p.iso(a + LARGO / 2.0, b + 2.6, 1.6)
        }
        None => p.iso(6.0, 2.0, 6.0),
    };
    let (w, h) = (500.0, 250.0);
    let borde = |v: f32, tope: f32| v.clamp(0.0, tope);
    p.vista = Some((borde(x - w / 2.0, p.ancho as f32 - w), borde(y - h / 2.0, p.alto as f32 - h), w, h));
    (p.ancho, p.alto) = (1280, 640);
    p
}

/// La ciudad entera al doble de tamaño, para verla con calma.
pub fn grande(m: &Mundo, noche: bool) -> Plano {
    let mut p = ciudad(m, noche, 0.12);
    p.vista = Some((0.0, 0.0, p.ancho as f32, p.alto as f32));
    (p.ancho, p.alto) = (p.ancho * 2, p.alto * 2);
    p
}

/// Un auto por carril; todos dan una vuelta exacta por ciclo.
fn transito(p: &mut Plano, fila: usize, t: f32) {
    let base = 3.13 + fila as f32 * 4.8;
    for (k, ida) in [(fila, false), (fila + 3, true)] {
        let avance = (t * 19.2 + k as f32 * 4.7) % 19.2;
        p.auto(if ida { -1.5 + avance } else { 17.6 - avance }, base + if ida { 0.42 } else { 0.0 }, AUTOS[k], ida);
    }
}

fn lluvia(p: &mut Plano, t: f32) {
    let (w, h) = (p.ancho as f32, p.alto as f32);
    let c = if p.noche { "#a9b8ea" } else { "#5f8fb3" };
    p.agregar(format_args!(r#"<g stroke="{c}" stroke-width="1.6" stroke-opacity=".5" stroke-linecap="round">"#));
    let mut r = Azar(23);
    for _ in 0..170 {
        let (x, y0, veces) = (r.sig() * (w + 60.0), r.sig(), 2.0 + (r.sig() * 2.0).floor());
        let y = ((y0 + t * veces) % 1.0) * (h + 40.0) - 20.0;
        p.agregar(format_args!(r#"<path d="M{:.1} {y:.1}l-3 13"/>"#, x - y * 0.12));
    }
    p.svg.push_str("</g>");
}

/// Parte un texto en renglones de hasta `max` letras.
fn renglones(texto: &str, max: usize) -> Vec<String> {
    let mut v: Vec<String> = vec![String::new()];
    for palabra in texto.split(' ') {
        let ultimo = v.last_mut().expect("siempre hay un renglón");
        if !ultimo.is_empty() && ultimo.chars().count() + palabra.chars().count() >= max {
            v.push(palabra.to_string());
        } else {
            if !ultimo.is_empty() {
                ultimo.push(' ');
            }
            ultimo.push_str(palabra);
        }
    }
    v
}

pub fn tarjeta(m: &Mundo, i: usize, idioma: usize, noche: bool) -> Plano {
    let c = REPOS[i].color;
    let mut p = Plano::nuevo(640, 320, noche);
    let fondo = if noche { c.mezcla(Color::hex(0x10142E), 0.82) } else { c.tono(0.8) };
    p.agregar(format_args!(r#"<rect width="640" height="320" fill="{fondo}"/>"#));
    let h = altura(m, i);
    p.u = (238.0 / (h + 3.4)).min(34.0);
    p.origen = (478.0, 306.0 - 3.6 * p.u);
    let piso = [p.iso(-1.3, -1.3, 0.0), p.iso(3.9, -1.3, 0.0), p.iso(3.9, 3.9, 0.0), p.iso(-1.3, 3.9, 0.0)];
    p.poli_luz(if noche { c.mezcla(Color::hex(0x10142E), 0.6) } else { c.tono(0.58) }, 1.0, &piso);
    edificio(&mut p, m, i, 0.0, 0.0, 0.2, i == mas_alto(m));
    let s = p.u / 30.0;
    p.arbol(3.4, 3.1, s);
    p.arbol(-0.8, 3.3, s);

    let (titulo, detalle) = REPOS[i].textos[idioma];
    let (tinta, suave) = if noche { (BLANCO, Color::hex(0xC9D3EA)) } else { (Color::hex(0x12263A), Color::hex(0x29465E)) };
    let mut y = 74.0;
    for r in renglones(titulo, 15) {
        p.texto(34.0, y, 36.0, 800, tinta, &r);
        y += 43.0;
    }
    for r in renglones(detalle, 24) {
        p.texto(34.0, y, 21.0, 400, suave, &r);
        y += 29.0;
    }
    let n = commits(m, i) as u32;
    let pie = match (idioma, n) {
        (0, 1) => "1 commit en 6 meses".into(),
        (0, _) => format!("{n} commits en 6 meses"),
        (_, 1) => "1 commit in 6 months".into(),
        _ => format!("{n} commits in 6 months"),
    };
    p.texto(34.0, 290.0, 17.0, 800, if noche { c.tono(0.35) } else { c.tono(-0.45) }, &pie);
    p
}

/// Una semana por lote: el edificio mide los commits y el lote vacío es una semana sin ninguno.
pub fn avenida(m: &Mundo, noche: bool) -> Plano {
    let mut p = Plano::nuevo(1280, 270, noche);
    p.agregar(format_args!(r#"<rect width="1280" height="270" fill="{}"/>"#, if noche { "#161b3a" } else { "#e6f6ee" }));
    let mayor = m.resumen.semanas.iter().map(|s| s.commits).max().unwrap_or(1).max(10) as f32;
    p.u = 17.5;
    let paso = 1200.0 / m.resumen.semanas.len().max(1) as f32;
    for (i, s) in m.resumen.semanas.iter().enumerate() {
        p.origen = (40.0 + paso * (i as f32 + 0.5), 226.0);
        if s.commits == 0 {
            p.caja(0.0, 0.0, 1.25, 1.25, 0.0, 0.12, Color::hex(0xA9CDBB));
            continue;
        }
        let h = 1.0 + 9.8 * (s.commits as f32 / mayor).sqrt();
        p.caja(0.0, 0.0, 1.25, 1.25, 0.0, h, REPOS[i % REPOS.len()].color);
        p.ventanas(0.0, 0.0, 1.25, 1.25, 0.2, h - 0.3, 2, (h * 1.1).round() as u32, 0.2, i as u32 + 40);
    }
    p
}

pub fn boton(texto: &str, icono: &str, fondo: Color, tinta: Color) -> Plano {
    let largo = texto.chars().count() as f32 * 17.2;
    let inicio = if icono.is_empty() { 30.0 } else { 74.0 };
    let w = (inicio + largo + 30.0) as u32;
    let mut p = Plano::nuevo(w, 76, false);
    p.agregar(format_args!(
        r#"<rect y="4" width="{w}" height="72" rx="18" fill="{}"/><rect width="{w}" height="70" rx="18" fill="{fondo}"/><g transform="translate(24 17)">{icono}</g>"#,
        fondo.tono(-0.3)
    ));
    p.agregar(format_args!(
        r#"<text x="{}" y="45" font-family="Sora" font-weight="800" font-size="27" text-anchor="middle" fill="{tinta}">{texto}</text>"#,
        inicio + largo / 2.0
    ));
    p
}
