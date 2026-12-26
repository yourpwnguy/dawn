# dawn build helper.
#
# Build, check, preview, and install targets for local use. The greeter still
# expects a greetd config and system paths set up separately, as documented in
# docs/installation.md.

CARGO ?= cargo
BIN := target/release/dawn
PREFIX ?= /usr/local
DESTDIR ?=
# Preview a showcase theme by default. Point CONFIG at any theme config.
CONFIG ?= examples/themes/kinich/config.toml
PREVIEW ?= dawn-preview.png

.PHONY: all build release install test lint audit fmt fmt-check check-config preview clean help

all: build

# The release binary is what the greeter runs. `--locked` keeps CI and local
# builds on the versions recorded in Cargo.lock.
build:
	$(CARGO) build --release --locked

release: build

install:
	@test -x $(BIN) || { echo "missing $(BIN); run make build first" >&2; exit 1; }
	install -Dm755 $(BIN) $(DESTDIR)$(PREFIX)/bin/dawn

test:
	$(CARGO) test --locked

lint:
	$(CARGO) clippy --all-targets --locked -- -D warnings

# Same policy CI enforces: advisories, bans, licenses, and sources against
# deny.toml. Install the tool once with `cargo install cargo-deny --locked`.
audit:
	$(CARGO) deny check

fmt:
	$(CARGO) fmt

fmt-check:
	$(CARGO) fmt --check

check-config: build
	$(BIN) --config src/default-config.toml --check-config

preview: build
	$(BIN) --config $(CONFIG) --screenshot $(PREVIEW) --size 1920x1080

clean:
	$(CARGO) clean

help:
	@printf '%s\n' \
		'dawn make targets:' \
		'  build            release build with Cargo.lock' \
		'  install          install the built binary to PREFIX/bin' \
		'  test             cargo test' \
		'  lint             cargo clippy with warnings denied' \
		'  audit            cargo deny check (advisories, licenses, sources)' \
		'  fmt              format the tree' \
		'  fmt-check        check formatting in CI' \
		'  check-config     validate the built-in default config' \
		'  preview          render CONFIG to PREVIEW' \
		'  clean            cargo clean' \
		'' \
		'Install with make install or copy target/release/dawn elsewhere.' \
		'See docs/installation.md for greetd and theme setup.'
