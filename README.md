# Reeve

A desktop save editor for **Medieval Dynasty** world saves (`.sav`), single player and multiplayer,
built with Rust, Tauri 2 and Svelte 5. Same framework and design language as Shroudwright.

**Download:** Windows and Linux builds are on the [Releases page](https://github.com/sopleb/Medieval-Dynasty-Save-Editor/releases).
On Windows, pick the setup `.exe` or `.msi` to install, or `_x64_portable.exe` to run it without installing.

It finds your saves on its own (Windows local app data, and the Proton prefix in every Steam library on
Linux). You can edit, per player:

- name, coins, health / stamina / food / water
- the six skills: level, XP, unspent points, talent ranks
- inventory: count, condition, repair all (to a new item's condition), clear stolen, add, remove, raw line edit

and for the village:

- dynasty reputation, the four technology point totals, the calendar
- resource and food storage
- relationships: every NPC with family links, affection per player, and mood
- the world's custom difficulty (XP and technology gain, days per season, damage, wear, switches)
- **anything else** on the All values page: every property in the file, searchable and editable

Nothing is written until you press **Save**. Before every write Reeve:

1. checks the file has not changed since you opened it (the game saving in between blocks the write),
2. rebuilds the save and checks it reads back the same,
3. backs up the original into its own app data folder,
4. writes atomically and reads the result back to verify it.

Saving while the game is running is allowed: Medieval Dynasty only touches the file when it saves, so you
can edit, save, and load the save from the game's menu. Don't let the game save over it before you load it.

Coins are stored in tenths (`Coin 6890` is 689.0 in game). Reeve shows and edits them as the game does.

A save is only opened for editing if Reeve can rebuild it byte for byte, so values it doesn't model are
kept exactly. If the game rewrites the open save, Reeve reloads it, or blocks saving and asks you to reload
when you have pending edits.

**Multiplayer:** the host's world save holds every player's character. Edit the host's save on the host's
computer.

## Windows and Linux

Reeve runs on both. It finds saves in `%LOCALAPPDATA%\Medieval_Dynasty\Saved\SaveGames` on Windows, and in the
Proton prefix of every Steam library on Linux. Steam (for naming multiplayer players) is found through the
registry on Windows. The Windows build needs the WebView2 runtime, which Windows 10 and 11 already have.
Saves from the Xbox / Game Pass version are stored differently and aren't supported.

- **Build for Windows on Linux:** `make windows` → `dist/reeve.exe` (needs `cargo-xwin`, clang and lld, and
  `rustup target add x86_64-pc-windows-msvc` once).
- **Build on Windows:** `.\build.ps1` → `dist\reeve.exe`; `.\build.ps1 -Bundle` also makes the `.msi` and setup
  `.exe` installers. Needs Rust (MSVC toolchain), Node 22+ and pnpm.

## Develop

Requirements: Rust (stable), Node 22+, pnpm, and the [Tauri 2 prerequisites](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev          # run the app
pnpm dev                # UI only, in a browser, against a mock backend with a made-up village
pnpm check              # type check
cd src-tauri && MD_SAVES=/path/to/SaveGames cargo test   # tests; the real-save tests run when MD_SAVES is set
pnpm tauri build        # release bundle
```

Or with make: `make` builds `dist/reeve`, `make windows` builds `dist/reeve.exe`, `make bundle` also copies
this OS's installers into `dist/`, `make test`, `make dev`, `make clean`.

## Releasing

GitHub Actions (`.github/workflows/`):

- **CI** (`ci.yml`), on every push to `main` and every pull request, on Linux and Windows: Svelte type check,
  frontend build, `cargo fmt`, clippy with warnings as errors, and the tests.
- **Release** (`release.yml`), on a `v*` tag (or run by hand): checks that the tag, `tauri.conf.json`,
  `Cargo.toml` and `package.json` agree, then builds the Linux (`.deb`, `.rpm`, `.AppImage`, Arch package) and
  Windows (`.msi`, setup `.exe`, plus a portable `.exe`) builds into a **draft** release. Review it on GitHub, then publish.

To cut a release, bump the version in all three files, commit, then:

```sh
git tag v0.2.0 && git push origin main v0.2.0
```

Every action is pinned to a commit SHA (Renovate keeps the pins current), workflows are read-only by
default, and the release build uses no cache. The release job needs **Settings → Actions → General →
Workflow permissions → Read and write** (or the
default token with `contents: write`, which the workflow requests). Builds aren't code-signed, so Windows
SmartScreen will warn on first run.

## Item table

`src-tauri/data/items.json` (619 items: id, English name, category, weight, price, DLC, new condition) is
generated from an item export (`items.csv` + `items_full.json`) by:

```sh
python3 -I tools/import-items.py ../medieval-dynasty-item-ids
```

Rerun it after a game update that adds items.

## Layout

| Path | What |
| --- | --- |
| `src-tauri/src/gvas/` | UE4 GVAS reader/writer, byte-exact round trip |
| `src-tauri/src/model.rs` | Players, skills, items, village: read from the tree, paths for edits |
| `src-tauri/src/tree.rs` | All values page: list, search, typed edits by path |
| `src-tauri/src/session.rs` | Open save, undo/redo, change list, page edits |
| `src-tauri/src/persist.rs` | Backup + atomic, verified save |
| `src-tauri/src/discovery.rs` | Save auto-detection |
| `src/` | Svelte UI; `src/lib/api/types.ts` is the UI ↔ Rust contract |
| `docs/FORMAT.md` | The save format, as verified |

Medieval Dynasty is © Render Cube / Toplitz Productions. This is an unofficial fan tool and is not
affiliated with them. Back up your saves.

## License

MIT © sopleb
