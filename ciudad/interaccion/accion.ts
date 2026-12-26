// Aplica a la ciudad lo que piden las visitas por medio de issues.
//
// Uso: node accion.ts issues.json estado.json respuestas.json
// `issues.json` es la salida de `gh issue list --json number,title`. El título de un issue lo
// escribe cualquiera: solo se acepta si coincide exactamente con una acción conocida.

import { readFileSync, writeFileSync } from "node:fs";

type Accion = "auto" | "arbol" | "globo" | "garua";
type Estado = { autos: number; arboles: number; globos: number; garua: boolean; visitas: number };
type Issue = { number: number; title: string };
type Respuesta = { numero: number; texto: string };

// Lo que cabe en el dibujo. Al llenarse, se empieza de nuevo.
const CABEN = { autos: 8, arboles: 22, globos: 5 };

const sumar = (e: Estado, cosa: keyof typeof CABEN): [Partial<Estado>, boolean] =>
  e[cosa] >= CABEN[cosa] ? [{ [cosa]: 1 }, true] : [{ [cosa]: e[cosa] + 1 }, false];

const acciones: Record<Accion, (e: Estado) => [Partial<Estado>, string, string]> = {
  auto: (e) => {
    const [cambio, lleno] = sumar(e, "autos");
    return lleno
      ? [cambio, "Había demasiado tránsito, así que tu auto se queda con la calle.", "There was too much traffic, so your car gets the street to itself."]
      : [cambio, "Tu auto ya circula por la ciudad.", "Your car is now driving around the city."];
  },
  arbol: (e) => {
    const [cambio, lleno] = sumar(e, "arboles");
    return lleno
      ? [cambio, "No cabía un árbol más. El tuyo es el primero de un parque nuevo.", "There was no room for another tree. Yours is the first in a new park."]
      : [cambio, "Tu árbol ya está plantado.", "Your tree has been planted."];
  },
  globo: (e) => {
    const [cambio, lleno] = sumar(e, "globos");
    return lleno
      ? [cambio, "Los otros globos aterrizaron. El cielo es tuyo.", "The other balloons have landed. The sky is yours."]
      : [cambio, "Tu globo ya está volando.", "Your balloon is in the air."];
  },
  garua: (e) => e.garua
    ? [{ garua: false }, "Se despejó el cielo.", "The sky cleared up."]
    : [{ garua: true }, "Empezó la garúa.", "It started to drizzle."],
};

const esAccion = (t: string): t is Accion => Object.hasOwn(acciones, t);

export function aplicar(estado: Estado, issues: Issue[]): { estado: Estado; respuestas: Respuesta[] } {
  const respuestas: Respuesta[] = [];
  for (const { number: numero, title } of [...issues].sort((a, b) => a.number - b.number)) {
    const pedido = /^ciudad: ([a-z]+)$/.exec(title.trim())?.[1] ?? "";
    if (!esAccion(pedido)) continue;
    const [cambio, es, en] = acciones[pedido](estado);
    estado = { ...estado, ...cambio, visitas: estado.visitas + 1 };
    respuestas.push({
      numero,
      texto: `${es} El dibujo puede tardar unos minutos en cambiar.\n\n${en} The drawing may take a few minutes to update.\n\n[s7ex-j](https://github.com/s7ex-j)`,
    });
  }
  return { estado, respuestas };
}

if (import.meta.main ?? process.argv[1]?.endsWith("accion.ts")) {
  const [, , issues, estado, respuestas] = process.argv;
  if (!issues || !estado || !respuestas) throw new Error("uso: accion.ts issues.json estado.json respuestas.json");
  const r = aplicar(JSON.parse(readFileSync(estado, "utf8")), JSON.parse(readFileSync(issues, "utf8")));
  writeFileSync(estado, JSON.stringify(r.estado, null, 2) + "\n");
  writeFileSync(respuestas, JSON.stringify(r.respuestas));
  console.log(`${r.respuestas.length} visita(s) aplicada(s)`);
}
