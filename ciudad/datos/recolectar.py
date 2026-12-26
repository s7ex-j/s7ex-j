#!/usr/bin/env python3
"""Reúne la actividad pública de una cuenta de GitHub en dos CSV.

Con la API:       python recolectar.py salida/
Con repos ya clonados, sin red:   python recolectar.py salida/ --clones carpeta/

Solo lee repositorios públicos. Usa GITHUB_TOKEN si existe, para no agotar el límite.
"""

from __future__ import annotations

import argparse
import csv
import json
import os
import subprocess
import urllib.error
import urllib.request
from datetime import datetime, timedelta, timezone
from pathlib import Path

USUARIO = "s7ex-j"
SEMANAS = 26


def api(ruta: str):
    pedido = urllib.request.Request(f"https://api.github.com{ruta}", headers={"Accept": "application/vnd.github+json"})
    if token := os.environ.get("GITHUB_TOKEN"):
        pedido.add_header("Authorization", f"Bearer {token}")
    with urllib.request.urlopen(pedido, timeout=30) as r:
        return json.load(r)


def paginas(ruta: str):
    for n in range(1, 11):
        lote = api(f"{ruta}&per_page=100&page={n}")
        yield from lote
        if len(lote) < 100:
            return


def desde_api(desde: datetime):
    for repo in paginas(f"/users/{USUARIO}/repos?type=owner"):
        if repo["fork"] or repo["private"]:
            continue
        nombre = repo["name"]
        try:
            version = api(f"/repos/{USUARIO}/{nombre}/releases/latest")["tag_name"]
        except urllib.error.HTTPError as e:
            if e.code != 404:
                raise
            version = ""
        ruta = f"/repos/{USUARIO}/{nombre}/commits?author={USUARIO}&since={desde:%Y-%m-%dT%H:%M:%SZ}"
        fechas = [c["commit"]["author"]["date"] for c in paginas(ruta)] if repo["size"] else []
        yield nombre, version, fechas


def desde_clones(carpeta: Path, desde: datetime):
    def git(repo: Path, *args: str) -> str:
        return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout

    for repo in sorted(p for p in carpeta.iterdir() if (p / ".git").exists()):
        etiquetas = git(repo, "tag", "--sort=-v:refname").split()
        fechas = git(repo, "log", f"--author={USUARIO}@", f"--since={desde:%Y-%m-%d}", "--format=%aI").split()
        yield repo.name, etiquetas[0] if etiquetas else "", fechas


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("salida", type=Path)
    p.add_argument("--clones", type=Path)
    a = p.parse_args()

    desde = datetime.now(timezone.utc) - timedelta(weeks=SEMANAS)
    repos = list(desde_clones(a.clones, desde) if a.clones else desde_api(desde))
    if not repos:
        raise SystemExit("No se encontró ningún repositorio público")

    a.salida.mkdir(parents=True, exist_ok=True)
    tablas = {
        "repos.csv": (["repo", "version"], [(n, v) for n, v, _ in repos]),
        "commits.csv": (["repo", "fecha"], [(n, f) for n, _, fechas in repos for f in fechas]),
    }
    for archivo, (cabecera, filas) in tablas.items():
        with open(a.salida / archivo, "w", newline="", encoding="utf-8") as f:
            w = csv.writer(f)
            w.writerow(cabecera)
            w.writerows(filas)
        print(f"{archivo}: {len(filas)} filas")


if __name__ == "__main__":
    main()
