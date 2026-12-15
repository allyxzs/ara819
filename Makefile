# ARA 819 — Moda
.PHONY: build test demo colecao look ficha serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara819 demo

colecao: build
	./bin/ara819 colecao --tema "cerrado ao entardecer"

look: build
	./bin/ara819 look --ocasiao almoco

ficha: build
	./bin/ara819 ficha --peca vestido --tecido linho --preco 68

serve: build
	./bin/ara819 serve

grafico: build
	./bin/ara819 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara819 grafico /tmp/grafico-819.svg
	diff assets/grafico.svg /tmp/grafico-819.svg

clean:
	cargo clean
