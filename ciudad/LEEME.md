# La ciudad de repos

Código que dibuja la ciudad de mi perfil y escribe los README.

| Carpeta | Lenguaje | Qué hace |
|---|---|---|
| `datos/` | Python y SQL | Reúne la actividad pública y la resume |
| `analisis/` | R | Calcula el ritmo de trabajo |
| `interaccion/` | TypeScript | Aplica lo que piden las visitas |
| `motor/` | Rust | Dibuja y anima la ciudad |
| `plantilla/` | Go | Escribe los README y revisa enlaces |
| `portada/` | | El cuarto de Term, ya renderizado con three.js, y capturas de los proyectos |

Los README se generan: para cambiar un texto, edita `plantilla/README.es.tmpl` y `plantilla/README.en.tmpl`. Para agregar un proyecto, edita `REPOS` en `motor/src/ciudad.rs` y las dos plantillas.

## Probarlo en tu PC

Necesitas Python 3.11, R, Rust, Go y Bash, más `pip install duckdb`.

```bash
ciudad/dibujar.sh salida
```

## El barrio de las visitas

Cada visita recibe un lote con su usuario. El barrio suma una manzana cada cuatro lotes, hasta 24, y la imagen crece con él; después sale lo más antiguo. Todo vive en la rama `output`, en `ciudad/datos/estado.json`.

Para sacar algo de la ciudad: **Actions → Dibujar la ciudad → Run workflow** y escribe el número del issue que lo pidió.

La letra es Sora, con licencia SIL Open Font License 1.1. Term es un personaje de s7ex-j: todos los derechos reservados.
