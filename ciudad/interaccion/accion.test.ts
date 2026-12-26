import assert from "node:assert/strict";
import { test } from "node:test";
import { aplicar, quitar } from "./accion.ts";

const vacia = { garua: false, visitas: 0, cosas: [] };
const issue = (number: number, title: string, login = "ana") => ({ number, title, author: { login } });

test("aplica las visitas en orden de llegada y anota de quién son", () => {
  const r = aplicar(vacia, [issue(9, "ciudad: casa", "beto"), issue(4, "ciudad: garua")]);
  assert.deepEqual(r.estado, { garua: true, visitas: 2, cosas: [{ tipo: "casa", de: "beto", numero: 9 }] });
  assert.deepEqual(r.respuestas.map((x) => [x.numero, x.foto]), [[4, false], [9, true]]);
});

test("nadie ocupa más de tres lotes", () => {
  const r = aplicar(vacia, [issue(1, "ciudad: auto", "beto"), ...[2, 3, 4, 5].map((n) => issue(n, "ciudad: arbol"))]);
  assert.deepEqual(r.estado.cosas.map((c) => c.numero), [1, 3, 4, 5]);
});

test("cuando se llena el barrio, sale lo más antiguo", () => {
  const r = aplicar(vacia, Array.from({ length: 30 }, (_, n) => issue(n, "ciudad: globo", `u${n}`)));
  assert.equal(r.estado.cosas.length, 24);
  assert.equal(r.estado.cosas[0].numero, 6);
});

test("ignora títulos que no son una acción", () => {
  const raros = ["ciudad: $(rm -rf ~)", "ciudad: constructor", "Ciudad: auto; echo", "hola"];
  assert.deepEqual(aplicar(vacia, raros.map((t, n) => issue(n, t))), { estado: vacia, respuestas: [] });
});

test("se puede quitar lo que dejó una visita", () => {
  const { estado } = aplicar(vacia, [issue(1, "ciudad: casa"), issue(2, "ciudad: auto")]);
  assert.deepEqual(quitar(estado, 1).cosas.map((c) => c.numero), [2]);
});
