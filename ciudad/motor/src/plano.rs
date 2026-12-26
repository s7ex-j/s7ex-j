//! Dibujo isométrico: convierte cajas, ventanas y letreros en SVG.

use std::fmt::Write;

pub type Punto = (f32, f32);

#[derive(Clone, Copy, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8);

impl Color {
    pub const fn hex(n: u32) -> Self {
        Color((n >> 16) as u8, (n >> 8) as u8, n as u8)
    }

    /// `k` > 0 aclara hacia el blanco, `k` < 0 oscurece hacia el negro.
    pub fn tono(self, k: f32) -> Self {
        let f = |v: u8| if k < 0.0 { v as f32 * (1.0 + k) } else { v as f32 + (255.0 - v as f32) * k } as u8;
        Color(f(self.0), f(self.1), f(self.2))
    }

    pub fn mezcla(self, otro: Color, k: f32) -> Self {
        let f = |a: u8, b: u8| (a as f32 * (1.0 - k) + b as f32 * k) as u8;
        Color(f(self.0, otro.0), f(self.1, otro.1), f(self.2, otro.2))
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

/// Azar repetible (mulberry32): el mismo número dibuja siempre lo mismo.
pub struct Azar(pub u32);

impl Azar {
    pub fn sig(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = (self.0 ^ self.0 >> 15).wrapping_mul(1 | self.0);
        t = t.wrapping_add((t ^ t >> 7).wrapping_mul(61 | t)) ^ t;
        (t ^ t >> 14) as f32 / 4_294_967_296.0
    }
}

pub struct Plano {
    pub svg: String,
    pub ancho: u32,
    pub alto: u32,
    pub u: f32,
    pub origen: Punto,
    pub noche: bool,
    /// Cuánto apaga la noche los colores, de 0 a 1.
    pub sombra: f32,
    /// Recorte (x, y, ancho, alto) que se amplía hasta llenar la imagen.
    pub vista: Option<(f32, f32, f32, f32)>,
}

impl Plano {
    pub fn nuevo(ancho: u32, alto: u32, noche: bool) -> Self {
        Plano { svg: String::new(), ancho, alto, u: 24.0, origen: (0.0, 0.0), noche, sombra: 0.42, vista: None }
    }

    pub fn cerrar(&self) -> String {
        let (x, y, w, h) = self.vista.unwrap_or((0.0, 0.0, self.ancho as f32, self.alto as f32));
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{}" height="{}" viewBox="{x} {y} {w} {h}">{}</svg>"#,
            self.ancho, self.alto, self.svg
        )
    }

    pub fn agregar(&mut self, s: std::fmt::Arguments) {
        self.svg.write_fmt(s).expect("escribir en memoria no falla");
    }

    /// Pasa de coordenadas de la ciudad (a, b, altura) a la pantalla.
    pub fn iso(&self, a: f32, b: f32, z: f32) -> Punto {
        (self.origen.0 + (a - b) * self.u * 0.866, self.origen.1 + (a + b) * self.u * 0.5 - z * self.u)
    }

    /// De noche todo se va hacia el azul.
    fn ambiente(&self, c: Color) -> Color {
        if self.noche { c.mezcla(Color::hex(0x0B1030), self.sombra) } else { c }
    }

    pub fn poli(&mut self, c: Color, puntos: &[Punto]) {
        let c = self.ambiente(c);
        self.poli_luz(c, 1.0, puntos);
    }

    /// Como `poli`, pero sin que la noche lo apague.
    pub fn poli_luz(&mut self, c: Color, alfa: f32, puntos: &[Punto]) {
        self.svg.push_str("<path d=\"M");
        for (x, y) in puntos {
            self.agregar(format_args!("{x:.1} {y:.1} "));
        }
        // El borde del mismo color tapa las rendijas entre caras.
        if alfa < 1.0 {
            self.agregar(format_args!("Z\" fill=\"{c}\" fill-opacity=\"{alfa}\"/>"));
        } else {
            self.agregar(format_args!("Z\" fill=\"{c}\" stroke=\"{c}\" stroke-width=\".7\"/>"));
        }
    }

    pub fn elipse(&mut self, c: Color, alfa: f32, (x, y): Punto, rx: f32, ry: f32) {
        let c = self.ambiente(c);
        self.agregar(format_args!(
            r#"<ellipse cx="{x:.1}" cy="{y:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{c}" fill-opacity="{alfa}"/>"#
        ));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn caja(&mut self, a: f32, b: f32, w: f32, d: f32, z: f32, h: f32, c: Color) {
        let t = z + h;
        let techo = [self.iso(a, b, t), self.iso(a + w, b, t), self.iso(a + w, b + d, t), self.iso(a, b + d, t)];
        let izq = [self.iso(a, b + d, t), self.iso(a + w, b + d, t), self.iso(a + w, b + d, z), self.iso(a, b + d, z)];
        let der = [self.iso(a + w, b, t), self.iso(a + w, b + d, t), self.iso(a + w, b + d, z), self.iso(a + w, b, z)];
        self.poli(c.tono(0.32), &techo);
        self.poli(c.tono(-0.05), &izq);
        self.poli(c.tono(-0.26), &der);
    }

    /// Ventanas en las dos caras visibles. `t` va de 0 a 1 en cada vuelta de la animación.
    #[allow(clippy::too_many_arguments)]
    pub fn ventanas(&mut self, a: f32, b: f32, w: f32, d: f32, z: f32, h: f32, columnas: u32, filas: u32, t: f32, semilla: u32) {
        let mut r = Azar(semilla);
        let encendidas = if self.noche { 0.62 } else { 0.3 };
        for derecha in [false, true] {
            let s = if derecha { d } else { w } / columnas as f32;
            for i in 0..columnas {
                for j in 0..filas {
                    let (i, j) = (i as f32, j as f32);
                    let (u0, u1) = ((i + 0.24) * s, (i + 0.76) * s);
                    let (z0, z1) = (z + (j + 0.28) * h / filas as f32, z + (j + 0.78) * h / filas as f32);
                    let (azar, fase) = (r.sig(), r.sig());
                    let luz = azar < encendidas && (std::f32::consts::TAU * (t + fase)).sin() > -0.8;
                    let p = |u, z| if derecha { self.iso(a + w, b + u, z) } else { self.iso(a + u, b + d, z) };
                    let puntos = [p(u0, z0), p(u1, z0), p(u1, z1), p(u0, z1)];
                    if luz {
                        self.poli_luz(Color::hex(0xFFE08A), 1.0, &puntos);
                    } else {
                        self.poli(Color::hex(0x2F4A68), &puntos);
                    }
                }
            }
        }
    }

    /// Letrero apoyado en la cara izquierda del edificio.
    pub fn letrero(&mut self, a: f32, b: f32, largo: f32, z: f32, alto: f32, texto: &str) {
        let (x, y) = self.iso(a, b, z);
        let (w, u) = (largo * self.u, self.u);
        let cabe = (w - 8.0) / (texto.chars().count() as f32 * u * alto * 0.645 * 0.76);
        let tam = u * alto * 0.645 * cabe.min(1.0);
        self.agregar(format_args!(
            r##"<g transform="matrix(.866 .5 0 1 {x:.1} {y:.1})"><rect y="{:.1}" width="{w:.1}" height="{:.1}" fill="#12263a"/><text x="{:.1}" y="{:.1}" font-family="Sora" font-weight="800" font-size="{tam:.1}" text-anchor="middle" fill="#fff">{texto}</text></g>"##,
            -u * alto, u * alto, w / 2.0, -u * alto / 2.0 + tam * 0.36
        ));
    }

    pub fn texto(&mut self, x: f32, y: f32, tam: f32, peso: u32, c: Color, t: &str) {
        self.agregar(format_args!(
            r#"<text x="{x}" y="{y}" font-family="Sora" font-weight="{peso}" font-size="{tam}" fill="{c}">{t}</text>"#
        ));
    }

    pub fn arbol(&mut self, a: f32, b: f32, s: f32) {
        let (x, y) = self.iso(a, b, 0.0);
        self.elipse(Color::hex(0x0F3B3C), 0.16, (x, y), 9.0 * s, 5.0 * s);
        let tronco = [(x - 1.5 * s, y - 10.0 * s), (x + 1.5 * s, y - 10.0 * s), (x + 1.5 * s, y), (x - 1.5 * s, y)];
        self.poli(Color::hex(0x7A5238), &tronco);
        self.elipse(Color::hex(0x2F9E75), 1.0, (x, y - 17.0 * s), 9.0 * s, 9.0 * s);
        self.elipse(Color::hex(0x57C796), 1.0, (x - 2.5 * s, y - 20.0 * s), 5.5 * s, 5.5 * s);
    }

    /// Auto a lo largo del eje `a`. `ida` dice hacia dónde apuntan los faros.
    pub fn auto(&mut self, a: f32, b: f32, c: Color, ida: bool) {
        if self.noche {
            let (x0, x1) = if ida { (a + 1.05, a + 2.3) } else { (a, a - 1.25) };
            let haz = [self.iso(x0, b + 0.12, 0.05), self.iso(x0, b + 0.38, 0.05), self.iso(x1, b + 0.6, 0.02), self.iso(x1, b - 0.1, 0.02)];
            self.poli_luz(Color::hex(0xFFE9A8), 0.3, &haz);
        }
        self.caja(a, b, 1.05, 0.5, 0.08, 0.3, c);
        self.caja(a + 0.25, b + 0.06, 0.55, 0.38, 0.38, 0.24, Color::hex(0xD9F1FF));
    }
}
