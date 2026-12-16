# Changelog

## 1.0.0 — 2026-12-16

- Lançamento do ARA 127 Oratória Essencial: falar em público com
  estrutura e confiança, de forma local e privada, em Rust
  (só stdlib, zero crates externas).
- Roteiro por blocos (abertura, contexto, ponto, exemplo,
  contraponto, fechamento) com tempo estimado por bloco e marcos
  acumulados pelo ritmo de fala; diferença para o alvo com margem
  de 10%; muletas de fala, frases longas, perguntas e transições
  detectadas; índice de preparo 0–100 com fórmula aberta; plano
  de treino em cinco ensaios. Ressalva explícita: estimativa pelo
  ritmo, o cronômetro do ensaio é a prova real.
- Interface: palco escuro vinho, vidro fosco e neon
  vermelho/rosa; herói é o cronômetro em anel. Montar/editar
  blocos, analisar e treinar com o temporizador destacando o
  bloco atual. Servidor só em `127.0.0.1:1270`, API JSON
  (`/api/health`, `/api/demo`, `POST /api/analisar`).
- CLI com `demo` determinística offline (roteiro fictício da
  horta comunitária, data de referência fixa), `analisar`,
  `grafico`, `serve`, `--version` e `--help`. 8 testes.
