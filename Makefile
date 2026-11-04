# Version used to generate the icons; changing it may change their contents.
SVGO_VERSION = 3.3.5
SVGO = .svgo/node_modules/.bin/svgo

generate: $(SVGO)
	SVGO=$(abspath $(SVGO)) cargo run --release --bin generator --features _generator

# Installs svgo locally, in .svgo, for the generator.
svgo: $(SVGO)

$(SVGO):
	npm install --prefix .svgo --no-save svgo@$(SVGO_VERSION)

submodules:
	git submodule init
	git submodule update

test:
	cargo test --features _testing,lucide
	# With leafy (not the doc tests, written for yew).
	cargo test --lib --no-default-features --features leafy,_testing,lucide

.PHONY: generate svgo submodules test
