// Aplica a la ciudad lo que piden las visitas por medio de issues.
//
// Uso: node accion.ts issues.json estado.json respuestas.json
//      node accion.ts --quitar 12 estado.json       (saca de la ciudad lo que dejó el issue 12)
//
// `issues.json` es la salida de `gh issue list --json number,title,author`. El título de un issue lo
// escribe cualquiera: solo se acepta si coincide exactamente con una acción conocida.

import { readFileSync, writeFileSync } from "node:fs";

type Tipo = "casa" | "arbol" | "auto" | "globo";
type Cosa = { tipo: Tipo; de: string; numero: number };
type Estado = { garua: boolean; visitas: number; cosas: Cosa[] };
type Issue = { number: number; title: string; author: { login: string } };
type Respuesta = { numero: number; texto: string; foto: boolean };

// Lotes del barrio de visitas, y cuántos puede ocupar una misma persona.
const LOTES = 24;
const POR_PERSONA = 3;
const IMAGENES = "https://raw.githubusercontent.com/s7ex-j/s7ex-j/output/ciudad";

const frases: Record<Tipo, [string, string]> = {
  casa: ["Tu casa ya está construida", "Your house has been built"],
  arbol: ["Tu árbol ya está plantado", "Your tree has been planted"],
  auto: ["Tu auto ya está estacionado", "Your car is parked"],
  globo: ["Tu globo ya está en el aire", "Your balloon is in the air"],
};

const esTipo = (t: string): t is Tipo => Object.hasOwn(frases, t);

/** Agrega la cosa y desocupa lotes: primero los más antiguos de la misma persona, luego los de todos. */
function ocupar(cosas: Cosa[], nueva: Cosa): Cosa[] {
  const suyas = cosas.filter((c) => c.de === nueva.de);
  const sobran = new Set(suyas.slice(0, Math.max(0, suyas.length - POR_PERSONA + 1)));
  return [...cosas.filter((c) => !sobran.has(c)), nueva].slice(-LOTES);
}

export function aplicar(estado: Estado, issues: Issue[]): { estado: Estado; respuestas: Respuesta[] } {
  const respuestas: Respuesta[] = [];
  for (const { number: numero, title, author } of [...issues].sort((a, b) => a.number - b.number)) {
    const pedido = /^ciudad: ([a-z]+)$/.exec(title.trim())?.[1] ?? "";
    let es: string, en: string, foto = false;
    if (esTipo(pedido)) {
      const de = author.login.replace(/[^A-Za-z0-9-]/g, "").slice(0, 39);
      estado = { ...estado, cosas: ocupar(estado.cosas, { tipo: pedido, de, numero }) };
      [es, en] = frases[pedido];
      es += ", con tu usuario en el letrero. Así se ve de cerca:";
      en += ", with your username on the sign. Here it is up close:";
      foto = true;
    } else if (pedido === "garua") {
      estado = { ...estado, garua: !estado.garua };
      [es, en] = estado.garua ? ["Empezó la garúa.", "It started to drizzle."] : ["Se despejó el cielo.", "The sky cleared up."];
    } else {
      continue;
    }
    estado = { ...estado, visitas: estado.visitas + 1 };
    const imagen = foto ? `\n\n![${es.split(",")[0]}](${IMAGENES}/visitas/${numero}.png)` : "";
    respuestas.push({
      numero,
      foto,
      texto: `${es}\n\n${en}${imagen}\n\n[Ver toda la ciudad · See the whole city](${IMAGENES}/ciudad-grande-noche.png). En mi perfil puede tardar unos minutos en cambiar · It may take a few minutes to update on [my profile](https://github.com/s7ex-j).`,
    });
  }
  return { estado, respuestas };
}

export const quitar = (estado: Estado, numero: number): Estado => ({
  ...estado,
  cosas: estado.cosas.filter((c) => c.numero !== numero),
});

if (process.argv[1]?.endsWith("accion.ts")) {
  const leer = (ruta: string) => JSON.parse(readFileSync(ruta, "utf8"));
  const guardar = (ruta: string, v: unknown) => writeFileSync(ruta, JSON.stringify(v, null, 2) + "\n");
  const [a, b, c] = process.argv.slice(2);
  if (!a || !b || !c) throw new Error("uso: accion.ts issues.json estado.json respuestas.json | --quitar N estado.json");
  if (a === "--quitar") {
    guardar(c, quitar(leer(c), Number(b)));
  } else {
    const r = aplicar(leer(b), leer(a));
    guardar(b, r.estado);
    guardar(c, r.respuestas);
    console.log(`${r.respuestas.length} visita(s) aplicada(s)`);
  }
}
