# Reeve

A desktop save editor for **Medieval Dynasty** world saves (`.sav`), single player and multiplayer,
built with Rust, Tauri 2 and Svelte 5. Same framework and design language as Shroudwright.

It finds your saves on its own (Windows local app data, and the Proton prefix in every Steam library on
Linux). You can edit, per player:

- name, coins, health / stamina / food / water
- the six skills: level, XP, unspent points, talent ranks
- inventory: count, condition, add, remove, raw line edit

and for the village:

- dynasty reputation, the four technology point totals, the calendar
- resource and food storage
- the world's custom difficulty (XP and technology gain, days per season, damage, wear, switches)
- **anything else** on the All values page: every property in the file, searchable and editable

Nothing is written until you press **Save**. Before every write Reeve:

1. refuses while the game is running,
2. checks the file has not changed since you opened it,
3. rebuilds the save and checks it reads back the same,
4. backs up the original into its own app data folder,
5. writes atomically and reads the result back to verify it.

A save is only opened for editing if Reeve can rebuild it byte for byte, so values it doesn't model are
kept exactly. If the game rewrites the open save, Reeve reloads it, or blocks saving and asks you to reload
when you have pending edits.

**Multiplayer:** the host's world save holds every player's character. Edit the host's save, with the game
closed on the host's computer. **Steam Cloud** syncs the save folder, so close the game, edit, save, then
start the game.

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

Or with make: `make` builds `dist/reeve`, `make bundle` also copies this OS's installers into `dist/`,
`make test`, `make dev`, `make clean`.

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
