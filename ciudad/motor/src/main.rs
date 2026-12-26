//! Dibuja la ciudad de repos a partir de los datos del día y de lo que dejan las visitas.
//!
//! Uso: `ciudad <carpeta de datos> <carpeta de salida> [--solo-ciudad] [número de issue…]`
//!
//! Por cada número guarda en `visitas/` una foto de cerca de lo que dejó ese issue.

mod ciudad;
mod plano;

use base64::{engine::general_purpose::STANDARD, Engine};
use plano::{Color, Plano};
use resvg::{tiny_skia, usvg};
use serde::{de::DeserializeOwned, Deserialize};
use std::{collections::HashMap, error::Error, fs, path::Path, sync::Arc, thread};

type Res<T> = Result<T, Box<dyn Error>>;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    Casa,
    Arbol,
    Auto,
    Globo,
}

/// Algo que dejó una visita: qué es, de quién y en qué issue lo pidió.
#[derive(Deserialize)]
pub struct Cosa {
    pub tipo: Tipo,
    pub de: String,
    pub numero: u32,
}

#[derive(Deserialize)]
pub struct Estado {
    pub garua: bool,
    pub cosas: Vec<Cosa>,
}

#[derive(Deserialize)]
pub struct Semana {
    pub commits: u32,
}

#[derive(Deserialize)]
pub struct Resumen {
    pub semanas: Vec<Semana>,
    pub commits: HashMap<String, u32>,
}

pub struct Mundo {
    pub estado: Estado,
    pub resumen: Resumen,
    /// Imagen de Term lista para incrustar en el SVG.
    pub term: String,
}

const CUADROS: usize = 40;
const MS_POR_CUADRO: usize = 100;

fn leer<T: DeserializeOwned>(ruta: &Path) -> Res<T> {
    let texto = fs::read_to_string(ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
    Ok(serde_json::from_str(&texto).map_err(|e| format!("{}: {e}", ruta.display()))?)
}

fn pintar(p: &Plano, opciones: &usvg::Options) -> Result<tiny_skia::Pixmap, String> {
    let arbol = usvg::Tree::from_str(&p.cerrar(), opciones).map_err(|e| e.to_string())?;
    let mut lienzo = tiny_skia::Pixmap::new(p.ancho, p.alto).ok_or("tamaño inválido")?;
    resvg::render(&arbol, tiny_skia::Transform::identity(), &mut lienzo.as_mut());
    Ok(lienzo)
}

/// Reparte los cuadros entre los núcleos y los junta en un WebP animado.
fn animar(m: &Mundo, noche: bool, opciones: &usvg::Options, ruta: &Path) -> Res<()> {
    use webp_animation::{Encoder, EncoderOptions, EncodingConfig, EncodingType, LossyEncodingConfig};
    let hilos = thread::available_parallelism()?.get();
    let mut cuadros: Vec<Option<Result<tiny_skia::Pixmap, String>>> = (0..CUADROS).map(|_| None).collect();
    thread::scope(|s| {
        for (n, tanda) in cuadros.chunks_mut(CUADROS.div_ceil(hilos)).enumerate() {
            let inicio = n * CUADROS.div_ceil(hilos);
            s.spawn(move || {
                for (i, c) in tanda.iter_mut().enumerate() {
                    let t = (inicio + i) as f32 / CUADROS as f32;
                    *c = Some(pintar(&ciudad::ciudad(m, noche, t), opciones));
                }
            });
        }
    });
    let error = |e| format!("webp: {e:?}");
    let config = EncodingConfig { encoding_type: EncodingType::Lossy(LossyEncodingConfig::default()), quality: 78.0, method: 4 };
    let medida = ciudad::ciudad(m, noche, 0.0);
    let mut enc = Encoder::new_with_options((medida.ancho, medida.alto), EncoderOptions { encoding_config: Some(config), ..Default::default() }).map_err(error)?;
    for (i, c) in cuadros.into_iter().flatten().enumerate() {
        enc.add_frame(c?.data(), (i * MS_POR_CUADRO) as i32).map_err(error)?;
    }
    fs::write(ruta, &*enc.finalize((CUADROS * MS_POR_CUADRO) as i32).map_err(error)?)?;
    Ok(())
}

const AUTO: &str = r##"<path d="M2 24h34v-8l-7-2-5-8H12l-5 8-5 2z" fill="#fff"/><circle cx="11" cy="26" r="5" fill="#12263a"/><circle cx="28" cy="26" r="5" fill="#12263a"/>"##;
const CASA: &str = r##"<path d="M19 2L1 18h5v17h26V18h5z" fill="#fff"/><path d="M15 23h8v12h-8z" fill="#12263a"/>"##;
const ARBOL: &str = r##"<circle cx="19" cy="13" r="13" fill="#fff"/><path d="M16 22h6v14h-6z" fill="#12263a"/>"##;
const GLOBO: &str = r##"<path d="M6 13a13 13 0 1 1 26 0c0 7-7 10-9 15h-8c-2-5-9-8-9-15z" fill="#fff"/><path d="M15 30h8v6h-8z" fill="#12263a"/>"##;
const GOTA: &str = r##"<path d="M19 0c6 10 12 16 12 23a12 12 0 0 1-24 0c0-7 6-13 12-23z" fill="#fff"/>"##;

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [datos, salida, resto @ ..] = args.as_slice() else {
        return Err("uso: ciudad <datos> <salida> [--solo-ciudad]".into());
    };
    let (datos, salida) = (Path::new(datos), Path::new(salida));
    fs::create_dir_all(salida)?;

    let mundo = Mundo {
        estado: leer(&datos.join("estado.json"))?,
        resumen: leer(&datos.join("resumen.json"))?,
        term: format!("data:image/png;base64,{}", STANDARD.encode(include_bytes!("../fuentes/term.png"))),
    };
    let mut fuentes = usvg::fontdb::Database::new();
    fuentes.load_font_data(include_bytes!("../fuentes/sora-400.ttf").to_vec());
    fuentes.load_font_data(include_bytes!("../fuentes/sora-800.ttf").to_vec());
    let opciones = usvg::Options { fontdb: Arc::new(fuentes), ..Default::default() };

    for (tema, noche) in [("noche", true), ("dia", false)] {
        animar(&mundo, noche, &opciones, &salida.join(format!("ciudad-{tema}.webp")))?;
    }
    let guardar = |p: Plano, nombre: String| -> Res<()> { Ok(pintar(&p, &opciones)?.save_png(salida.join(nombre + ".png"))?) };
    for (tema, noche) in [("noche", true), ("dia", false)] {
        guardar(ciudad::de_cerca(&mundo, None, noche), format!("cerca-{tema}"))?;
        guardar(ciudad::grande(&mundo, noche), format!("ciudad-grande-{tema}"))?;
    }
    fs::create_dir_all(salida.join("visitas"))?;
    for numero in resto.iter().filter_map(|a| a.parse().ok()) {
        guardar(ciudad::de_cerca(&mundo, Some(numero), true), format!("visitas/{numero}"))?;
    }
    if resto.iter().any(|a| a == "--solo-ciudad") {
        return Ok(());
    }

    for (tema, noche) in [("noche", true), ("dia", false)] {
        guardar(ciudad::avenida(&mundo, noche), format!("avenida-{tema}"))?;
        for (idioma, clave) in ["es", "en"].into_iter().enumerate() {
            for (i, r) in ciudad::REPOS.iter().enumerate() {
                guardar(ciudad::tarjeta(&mundo, i, idioma, noche), format!("repo-{}-{clave}-{tema}", r.archivo))?;
            }
        }
    }
    let (blanco, oscuro) = (Color::hex(0xFFFFFF), Color::hex(0x12263A));
    for (archivo, texto, color) in [("linkedin", "LinkedIn", 0x2D64B3), ("researchgate", "ResearchGate", 0x127A6C), ("orcid", "ORCID", 0x5F7F1C), ("instagram", "Instagram", 0xB8356A)] {
        guardar(ciudad::boton(texto, "", Color::hex(color), blanco), format!("enlace-{archivo}"))?;
    }
    for (archivo, es, en, icono, color) in [
        ("casa", "Construir casa", "Build a house", CASA, 0xB79BFF),
        ("auto", "Dejar auto", "Leave a car", AUTO, 0xF2B134),
        ("arbol", "Plantar árbol", "Plant a tree", ARBOL, 0x3DBE88),
        ("globo", "Soltar globo", "Launch a balloon", GLOBO, 0xF58AA6),
        ("garua", "Garúa", "Drizzle", GOTA, 0x7DB7E8),
    ] {
        guardar(ciudad::boton(es, icono, Color::hex(color), oscuro), format!("boton-{archivo}-es"))?;
        guardar(ciudad::boton(en, icono, Color::hex(color), oscuro), format!("boton-{archivo}-en"))?;
    }
    Ok(())
}
