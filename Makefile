# ARA 246 — Newsletters Pessoais
.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara246 demo
serve: build
	./bin/ara246 serve
grafico: build
	./bin/ara246 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara246 grafico /tmp/grafico-246.svg
	diff assets/grafico.svg /tmp/grafico-246.svg
	./bin/ara246 demo > /dev/null
	./bin/ara246 analisar exemplo/carta-exemplo.json > /dev/null
clean:
	cargo clean
