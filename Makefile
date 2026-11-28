.PHONY: test wasm manifest serve clean

test:
	cargo test

manifest:
	python3 -c "import os, json; print(json.dumps(sorted([f for f in os.listdir('samples') if f.endswith('.mol')])))" > samples/manifest.json

wasm: manifest
	wasm-pack build --target web --out-dir web/pkg

serve: wasm
	python3 -m http.server 8080

clean:
	rm -rf target web/pkg
