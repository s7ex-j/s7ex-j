-- Resume los CSV de recolectar.py en resumen.json (DuckDB).
-- Se ejecuta dentro de la carpeta de datos.

CREATE TEMP TABLE commits AS
SELECT repo, CAST(fecha AS TIMESTAMPTZ) AS fecha
FROM read_csv('commits.csv', header = true, columns = {'repo': 'VARCHAR', 'fecha': 'VARCHAR'});

CREATE TEMP TABLE semanas AS
WITH calendario AS (
    SELECT CAST(unnest(generate_series(
        date_trunc('week', current_date) - INTERVAL 25 WEEK,
        date_trunc('week', current_date),
        INTERVAL 1 WEEK
    )) AS DATE) AS semana
)
SELECT
    c.semana,
    count(k.fecha) AS commits,
    c.semana < date_trunc('week', current_date) AS completa
FROM calendario c
LEFT JOIN commits k ON CAST(date_trunc('week', k.fecha) AS DATE) = c.semana
GROUP BY c.semana;

COPY (
    SELECT
        (SELECT list({'semana': CAST(semana AS VARCHAR), 'commits': commits, 'completa': completa} ORDER BY semana)
         FROM semanas) AS semanas,
        (SELECT map_from_entries(list((repo, n) ORDER BY repo))
         FROM (SELECT repo, count(*) AS n FROM commits GROUP BY repo)) AS commits,
        (SELECT map_from_entries(list((repo, coalesce(version, '')) ORDER BY repo))
         FROM read_csv('repos.csv', header = true, columns = {'repo': 'VARCHAR', 'version': 'VARCHAR'})) AS versiones
) TO 'resumen.json' (FORMAT json);
