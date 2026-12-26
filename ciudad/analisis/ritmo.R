# Suaviza los commits semanales y dice si el ritmo sube, baja o se mantiene.
# Uso: Rscript ritmo.R semanas.csv ritmo.json   (solo R base)
#
# Los commits son conteos con más varianza que una Poisson, por eso quasipoisson.
# La semana en curso queda fuera: está incompleta y siempre parecería una caída.

args <- commandArgs(trailingOnly = TRUE)
d <- read.csv(args[1])
d <- d[order(d$semana), ]
d <- d[tolower(d$completa) == "true", ]
d$t <- seq_len(nrow(d))

if (sum(d$commits) == 0) {
  tendencia <- rep(0, nrow(d))
  estado <- "estable"
} else {
  curva <- glm(commits ~ splines::ns(t, df = 4), family = quasipoisson, data = d)
  tendencia <- unname(fitted(curva))

  # Compara las últimas 8 semanas con las 8 anteriores, con prueba sobre el cociente de medias.
  reciente <- tail(d, 16)
  reciente$mitad <- rep(c(0, 1), each = 8)
  cambio <- summary(glm(commits ~ mitad, family = quasipoisson, data = reciente))$coefficients
  clara <- "mitad" %in% rownames(cambio) && is.finite(cambio["mitad", 4]) && cambio["mitad", 4] < 0.1
  estado <- if (!clara) "estable" else if (cambio["mitad", 1] > 0) "sube" else "baja"
}

writeLines(
  sprintf('{"estado":"%s","tendencia":[%s]}', estado, paste(sprintf("%.3f", tendencia), collapse = ",")),
  args[2]
)
