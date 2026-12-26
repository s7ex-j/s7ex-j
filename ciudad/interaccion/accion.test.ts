import assert from "node:assert/strict";
import { test } from "node:test";
import { aplicar } from "./accion.ts";

const inicial = { autos: 8, arboles: 3, globos: 0, garua: false, visitas: 0 };

test("aplica las visitas en orden de llegada", () => {
  const r = aplicar(inicial, [{ number: 9, title: "ciudad: arbol" }, { number: 4, title: "ciudad: garua" }]);
  assert.deepEqual(r.estado, { ...inicial, arboles: 4, garua: true, visitas: 2 });
  assert.deepEqual(r.respuestas.map((x) => x.numero), [4, 9]);
});

test("empieza de nuevo cuando ya no caben más", () => {
  assert.equal(aplicar(inicial, [{ number: 1, title: "ciudad: auto" }]).estado.autos, 1);
});

test("ignora títulos que no son una acción", () => {
  const raros = ["ciudad: $(rm -rf ~)", "ciudad: constructor", "Ciudad: auto; echo", "hola"];
  const r = aplicar(inicial, raros.map((title, number) => ({ number, title })));
  assert.deepEqual(r, { estado: inicial, respuestas: [] });
});
