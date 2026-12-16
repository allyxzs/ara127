# ARA 127 — Oratória Essencial
export PATH := $(HOME)/.cargo/bin:$(PATH)
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara127 demo

serve: build
	./bin/ara127 serve

grafico: build
	./bin/ara127 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara127 grafico /tmp/ara127-grafico-check.svg
	diff assets/grafico.svg /tmp/ara127-grafico-check.svg
	./bin/ara127 demo > /dev/null
	./bin/ara127 analisar exemplo/roteiro.json > /dev/null

clean:
	cargo clean
