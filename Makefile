# Reeve build targets. Output goes to dist/.
#
#   make            release binary -> dist/reeve
#   make bundle     binary plus installers for this OS (deb, rpm, AppImage / msi, nsis / dmg) -> dist/
#   make test       Rust tests (set MD_SAVES=/path/to/SaveGames to include the real-save tests) + type check
#   make dev        run the app with hot reload
#   make clean      remove dist/ and build output

APP      := reeve
DIST     := dist
RELEASE  := src-tauri/target/release
EXE      := $(if $(filter Windows_NT,$(OS)),.exe,)

.PHONY: all build bundle deps test dev clean

all: build

node_modules: package.json pnpm-lock.yaml
	pnpm install --frozen-lockfile
	@touch node_modules

deps: node_modules

build: deps
	pnpm tauri build --no-bundle
	@mkdir -p $(DIST)
	cp $(RELEASE)/$(APP)$(EXE) $(DIST)/
	@echo "Built $(DIST)/$(APP)$(EXE)"

bundle: deps
	pnpm tauri build
	@mkdir -p $(DIST)
	cp $(RELEASE)/$(APP)$(EXE) $(DIST)/
	find $(RELEASE)/bundle -maxdepth 2 -type f \( -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" -o -name "*.msi" -o -name "*.exe" -o -name "*.dmg" \) -exec cp {} $(DIST)/ \;
	@ls -1 $(DIST)

test: deps
	cd src-tauri && cargo test
	pnpm check

dev: deps
	pnpm tauri dev

clean:
	rm -rf $(DIST) build .svelte-kit
	cd src-tauri && cargo clean
