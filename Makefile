.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1411 demo
serve: build
	./bin/ara1411 serve
grafico: build
	./bin/ara1411 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1411 grafico /tmp/ara1411-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1411-grafico-check.svg
	./bin/ara1411 demo > /dev/null
	./bin/ara1411 plan exemplo/lancamentos.json > /dev/null
clean:
	cargo clean
