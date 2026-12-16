# ARA 995 — Simulação de Universos
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara995 demo

grafico: build
	./bin/ara995 grafico assets/grafico.svg

serve: build
	./bin/ara995 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara995 grafico /tmp/grafico-995.svg
	diff assets/grafico.svg /tmp/grafico-995.svg
	./bin/ara995 simular exemplo/universo.json > /dev/null
	./bin/ara995 niveis exemplo/universo.json > /dev/null

clean:
	cargo clean
