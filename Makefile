BINARY   := restium
VERSION  ?= dev
.PHONY: all build test lint clean cross docker-multiarch
all: lint test build
build:
	cargo build --release
	mkdir -p bin
	cp target/release/$(BINARY) bin/$(BINARY)
test:
	cargo test
lint:
	cargo clippy --all-targets -- -D warnings
	cargo fmt --check
clean:
	cargo clean
	rm -rf bin/
cross: ## Requires: cargo install cargo-zigbuild
	cargo zigbuild --release --target x86_64-unknown-linux-musl
	cargo zigbuild --release --target aarch64-unknown-linux-musl
docker-build:
	docker build -t ghcr.io/kitstream/restium:$(VERSION) .
docker-multiarch: ## Multi-arch build; use with --push (requires registry login) — --load only supports single platform
	docker buildx build --platform linux/amd64,linux/arm64 -t ghcr.io/kitstream/restium:$(VERSION) .
docker-push:
	docker push ghcr.io/kitstream/restium:$(VERSION)
