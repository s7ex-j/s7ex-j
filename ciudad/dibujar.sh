#!/usr/bin/env bash
# Recorre todo el proceso: datos → resumen → tendencia → dibujo → README.
# Uso: ciudad/dibujar.sh <carpeta de salida> [--clones carpeta]
set -euo pipefail

salida=$(realpath -m "$1"); shift
aqui=$(cd "$(dirname "$0")" && pwd)
datos="$salida/datos"
mkdir -p "$datos"
[ -f "$datos/estado.json" ] || cp "$aqui/interaccion/estado.inicial.json" "$datos/estado.json"

python3 "$aqui/datos/recolectar.py" "$datos" "$@"
(cd "$datos" && python3 -c 'import duckdb, sys; duckdb.execute(open(sys.argv[1], encoding="utf-8").read())' "$aqui/datos/resumen.sql")
python3 -c 'import csv, json, sys
w = csv.DictWriter(sys.stdout, ["semana", "commits", "completa"]); w.writeheader()
w.writerows(json.load(open(sys.argv[1]))["semanas"])' "$datos/resumen.json" > "$datos/semanas.csv"
Rscript --vanilla "$aqui/analisis/ritmo.R" "$datos/semanas.csv" "$datos/ritmo.json"
cargo run --quiet --release --manifest-path "$aqui/motor/Cargo.toml" -- "$datos" "$salida"
(cd "$aqui/plantilla" && go run . -datos "$datos" -destino "$aqui/..")
