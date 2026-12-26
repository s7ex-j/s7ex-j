// Arma README.md y README.es.md con los datos del día y revisa sus enlaces.
//
//	go run . -datos salida/datos -destino ..
//	go run . -revisar -destino ..
package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"html"
	"log"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"sync"
	"text/template"
	"time"
)

type resumen struct {
	Semanas []struct {
		Commits  int
		Completa bool
	}
	Versiones map[string]string
}

// destinos relaciona cada plantilla con el README que produce.
var destinos = map[string]string{"README.en.tmpl": "README.md", "README.es.tmpl": "README.es.md"}

const (
	generado = "https://raw.githubusercontent.com/s7ex-j/s7ex-j/output/ciudad/"
	fijo     = "https://raw.githubusercontent.com/s7ex-j/s7ex-j/main/ciudad/portada/"
)

func doble(base, formato, ancho, alt string) string {
	return fmt.Sprintf(`<picture><source media="(prefers-color-scheme: dark)" srcset="%[1]s-noche.%[2]s"><img src="%[1]s-dia.%[2]s" width="%[3]s" alt="%[4]s"></picture>`,
		base, formato, ancho, html.EscapeString(alt))
}

func leer(ruta string, v any) error {
	b, err := os.ReadFile(ruta)
	if err != nil {
		return err
	}
	return json.Unmarshal(b, v)
}

func armar(datos, destino string) error {
	var r resumen
	var ritmo struct{ Estado string }
	if err := errors.Join(leer(filepath.Join(datos, "resumen.json"), &r), leer(filepath.Join(datos, "ritmo.json"), &ritmo)); err != nil {
		return err
	}
	funciones := template.FuncMap{
		// version devuelve " · v1.2.3", o nada si el repo no tiene versiones publicadas.
		"version": func(repo string) string {
			if v := r.Versiones[repo]; v != "" {
				return " · " + v
			}
			return ""
		},
		"ritmo": func(sube, estable, baja string) string {
			return map[string]string{"sube": sube, "estable": estable, "baja": baja}[ritmo.Estado]
		},
		// commits suma las últimas n semanas completas.
		"commits": func(n int) int {
			total := 0
			for i := len(r.Semanas) - 1; i >= 0 && n > 0; i-- {
				if r.Semanas[i].Completa {
					total += r.Semanas[i].Commits
					n--
				}
			}
			return total
		},
		"accion": func(clave string) string {
			return "https://github.com/s7ex-j/s7ex-j/issues/new?title=ciudad%3A+" + clave
		},
		"img": func(archivo string) string { return generado + archivo },
		// tema muestra una imagen de noche o de día, según el modo de GitHub.
		"tema": func(archivo, formato, ancho, alt string) string {
			return doble(generado+archivo, formato, ancho, alt)
		},
		"captura": func(archivo string) string { return fijo + "capturas/" + archivo + ".webp" },
		"portada": func(archivo, ancho, alt string) string { return doble(fijo+archivo, "webp", ancho, alt) },
	}
	for plantilla, archivo := range destinos {
		t, err := template.New(plantilla).Funcs(funciones).Option("missingkey=error").ParseFiles(plantilla)
		if err != nil {
			return err
		}
		var b bytes.Buffer
		if err := t.Execute(&b, nil); err != nil {
			return err
		}
		if err := os.WriteFile(filepath.Join(destino, archivo), b.Bytes(), 0o644); err != nil {
			return err
		}
	}
	return nil
}

var enlace = regexp.MustCompile(`https://[^\s"')<>\]]+`)

// revisar pide cada enlace y devuelve los que responden 404 o 410.
// Otros códigos no cuentan: varios sitios bloquean a los programas.
func revisar(destino string) ([]string, error) {
	vistos := map[string]bool{}
	for _, archivo := range destinos {
		b, err := os.ReadFile(filepath.Join(destino, archivo))
		if err != nil {
			return nil, err
		}
		for _, u := range enlace.FindAllString(string(b), -1) {
			vistos[strings.SplitN(u, "#", 2)[0]] = true
		}
	}
	var (
		cliente = http.Client{Timeout: 20 * time.Second}
		grupo   sync.WaitGroup
		candado sync.Mutex
		cupo    = make(chan struct{}, 6)
		rotos   []string
	)
	for u := range vistos {
		grupo.Add(1)
		go func() {
			defer grupo.Done()
			cupo <- struct{}{}
			defer func() { <-cupo }()
			resp, err := cliente.Get(u)
			if err != nil {
				log.Printf("sin respuesta: %s (%v)", u, err)
				return
			}
			resp.Body.Close()
			if resp.StatusCode == http.StatusNotFound || resp.StatusCode == http.StatusGone {
				candado.Lock()
				rotos = append(rotos, u)
				candado.Unlock()
			}
		}()
	}
	grupo.Wait()
	fmt.Printf("%d enlaces revisados, %d rotos\n", len(vistos), len(rotos))
	return rotos, nil
}

func main() {
	datos := flag.String("datos", "", "carpeta con resumen.json y ritmo.json")
	destino := flag.String("destino", "..", "carpeta de los README")
	soloRevisar := flag.Bool("revisar", false, "revisa los enlaces en vez de armar")
	flag.Parse()

	if *soloRevisar {
		rotos, err := revisar(*destino)
		if err != nil {
			log.Fatal(err)
		}
		if len(rotos) > 0 {
			log.Fatalf("enlaces rotos:\n%s", strings.Join(rotos, "\n"))
		}
		return
	}
	if err := armar(*datos, *destino); err != nil {
		log.Fatal(err)
	}
}
