# ARA 127 · Oratória Essencial

![Demonstração do ARA 127: o cronômetro de treino avançando e o bloco ativo descendo pelo roteiro](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 127: microfone rosa em anel de cronômetro sobre fundo vinho">

> **Abertura que prende, exemplo que prova, fechamento que fica.**

Falar em público com estrutura e confiança, sem sair da máquina.
O 127 monta a sua fala como **roteiro por blocos** — abertura,
contexto, ponto, exemplo, contraponto e fechamento — estima o
**tempo de cada bloco** pelo seu ritmo de fala, aponta **muletas**
(“né”, “tipo”, “então”…) e **frases longas demais para respirar**,
e resume o preparo num **índice transparente**, com plano de treino
e cronômetro que destaca o bloco da vez enquanto você ensaia.

É Rust puro, só biblioteca padrão, zero crates externas. A
estimativa de tempo é pelo ritmo (palavras/minuto) — **o
cronômetro do ensaio é a prova real**. O roteiro nunca sai do seu
computador.

## O que ele faz

- **Blocos com função**: cada trecho do roteiro tem tipo (abertura,
  contexto, ponto, exemplo, contraponto, fechamento), título e
  texto; a análise confere se a estrutura está completa e na ordem.
- **Marcos do cronômetro**: tempo estimado por bloco e acumulado
  (0:00 → 0:23 → 0:48…), para você saber onde deveria estar em
  cada minuto da fala.
- **Tempo × alvo**: diferença para o tempo combinado, com margem de
  10% considerada “dentro do alvo” e sugestão de corte ou reforço.
- **Fluidez**: muletas de fala contadas uma a uma (troque por pausa
  silenciosa), frases com mais de 25 palavras e perguntas retóricas.
- **Transições entre blocos** detectadas (“por exemplo”, “por outro
  lado”, “para fechar”…): o público precisa sentir a virada.
- **Índice de preparo 0–100 com fórmula aberta**: tempo no alvo 30,
  estrutura 30 (abertura 10, fechamento 10, exemplo 5, contraponto
  5), transições 15, fluidez 25.
- **Plano de treino** em cinco ensaios, do cronometrado à abertura
  decorada.
- **Palco web com cronômetro-herói**: monte/edite os blocos,
  analise e treine com o temporizador destacando o bloco atual
  pelos marcos estimados.

## A demonstração (offline, valores reais)

A demo analisa um roteiro fictício de apresentação da horta
comunitária do bairro ([`exemplo/roteiro.json`](exemplo/roteiro.json)),
alvo de 2:30 a 130 palavras/minuto:

```console
$ ./bin/ara127 demo
ARA 127 · Oratória Essencial — demonstração (offline, roteiro fictício)
Abertura que prende, exemplo que prova, fechamento que fica.
Data de referência fixa: 2026-12-16

“Apresentar a horta comunitária do bairro (roteiro fictício de demonstração)”
6 blocos · 315 palavras · ritmo de 130 palavras/min
Tempo estimado 2:25 · alvo 2:30 · diferença -0:05 (dentro do alvo)
Índice de preparo 96/100 · muletas 0 · frases longas 0 · perguntas 3

Roteiro por blocos (marcos do cronômetro):
  [01] ABERTURA     A pergunta inicial           50 palavras · 0:23 (0:00 → 0:23)
  [02] CONTEXTO     O terreno parado             55 palavras · 0:25 (0:23 → 0:48)
  [03] PONTO        A proposta em três partes    54 palavras · 0:25 (0:48 → 1:13)
  [04] EXEMPLO      O bairro vizinho conseguiu   52 palavras · 0:24 (1:13 → 1:37)
  [05] CONTRAPONTO  E se ninguém cuidar?         56 palavras · 0:26 (1:37 → 2:03)
  [06] FECHAMENTO   O convite                    48 palavras · 0:22 (2:03 → 2:25)

Sugestões:
  🎤 Roteiro redondo: tempo, estrutura e fluidez no lugar. Agora é treino.

Plano de treino:
  · Ensaio 1 — leitura cronometrada: fale o roteiro inteiro mirando 2:25 (alvo 2:30).
  · Ensaio 2 — só a abertura, três vezes seguidas, até sair sem olhar.
  · Ensaio 3 — grave o áudio no celular e conte as muletas ouvindo.
  · Ensaio 4 — de pé, com o cronômetro da página: confira se cada bloco termina perto do marco (6 blocos).
  · Dia da fala — chegue 10 minutos antes, água por perto, primeira frase decorada.

Estimativa local pelo ritmo de fala — o cronômetro do ensaio é a prova real.
```

Seis blocos, 315 palavras, **2:25 estimados** contra 2:30 de alvo e
índice de preparo **96/100**: estrutura completa, zero muletas,
zero frases longas. Agora é treino.

![O palco vinho do ARA 127: cronômetro em anel neon e blocos do roteiro com marcos](assets/print.png)

![Gráfico de tempo por bloco, gerado pelo próprio código](assets/grafico.svg)

O gráfico é gerado pelo próprio agente (`./bin/ara127 grafico`),
de forma determinística, byte a byte.

## Como rodar

Requer Rust/cargo (só stdlib; nenhuma crate é baixada).

```console
./bin/ara127 demo                        # demonstração offline
./bin/ara127 demo --json                 # a mesma demo em JSON
./bin/ara127 analisar exemplo/roteiro.json
./bin/ara127 analisar meu-roteiro.json --json
./bin/ara127 grafico                     # imprime o SVG do gráfico
./bin/ara127 serve                       # palco em http://127.0.0.1:1270/
./bin/ara127 --version                   # ara127 1.0.0
./bin/ara127 help                        # ajuda completa
```

O formato do roteiro:

```json
{"titulo": "Minha fala", "alvo_min": 5, "ritmo_ppm": 130,
  "blocos": [
    {"tipo": "abertura", "titulo": "A pergunta", "texto": "..."},
    {"tipo": "ponto", "titulo": "A proposta", "texto": "..."},
    {"tipo": "fechamento", "titulo": "O convite", "texto": "..."}
  ]}
```

Na página (escura vinho, vidro fosco, neon vermelho/rosa), o herói
é o cronômetro em anel: aperte **Treinar**, fale em voz alta e veja
o bloco ativo acender conforme os marcos. Dá para editar tipo,
título e texto de cada bloco, adicionar/remover blocos e reanalisar
sem sair da máquina.

## API JSON (só 127.0.0.1:1270)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara127","porta":1270,...}` |
| `GET /api/demo` | análise do roteiro de demonstração |
| `POST /api/analisar` | roteiro JSON → análise completa com marcos |

## Testes

```console
make check   # 8 testes + gráfico byte a byte + demo + exemplo
```

Os testes cobrem parse do roteiro, tempo por bloco, muletas/frases
longas, demo/gráfico determinísticos, JSON aninhado e o servidor
(health/demo/POST/página, erros 400/404/405).

## Privacidade

Local e privado por construção: servidor só em `127.0.0.1:1270`, sem
rede externa, sem CDN, sem telemetria, sem conta. O roteiro fica na
memória do processo e some quando ele fecha.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
