# todui

A fast, keyboard-driven todo list for your terminal. Groups (tabs), priorities,
smart due dates, instant search — all in a single self-contained binary that
follows your terminal's color theme.

```
 Tasks (2)   Work (0)                                    /milk · hiding done
────────────────────────────────────────────────────────────────────────────
 [ ] H  buy milk                                                          Fri
 [ ] L  call dentist                                                  2d overdue
 [x]    renew passport                                                  today

 j/; group  k/l move  ⏎ done  type=search  ^N new  ^E edit  ^P prio  ^D due …
```

## Features

- **Groups / tabs** — organize todos into named groups, created on the fly.
- **Priorities** — optional `low` / `high` / `xtra-high`, shown as colored tags.
- **Smart due dates** — type `fri`, `tmw`, `next week fri`, `in 3 days`, `22 jun`,
  `2026-06-22`, or just `22`. Overdue items are highlighted.
- **Live search** — just start typing to filter the current group.
- **Show / hide completed** — toggle finished tasks out of the way.
- **Sensible ordering** — incomplete first, then by priority, then by due date.
- **Plain-JSON storage** — your data is a readable file you own.
- **Themes for free** — uses the terminal's 16-color palette, so it matches
  whatever color scheme your terminal already uses.

## Install

### From source (requires a Rust toolchain)

```sh
cargo install --git https://github.com/shawn/todui
```

or clone and install locally:

```sh
git clone https://github.com/shawn/todui
cd todui
cargo install --path .
```

This puts the `todui` binary in `~/.cargo/bin` (make sure that's on your `PATH`).

## Usage

Run `todui` to launch. Everything is keyboard-driven:

| Key | Action |
|---|---|
| `j` / `←` | previous group |
| `;` / `→` | next group |
| `k` / `↓` | move down |
| `l` / `↑` | move up |
| `Enter` | toggle complete |
| *(type)* | live search in the current group |
| `Esc` | clear search / cancel input |
| `Ctrl+N` | new task |
| `Ctrl+E` | edit task text |
| `Ctrl+P` | cycle priority (none → low → high → xtra-high) |
| `Ctrl+D` | set / clear due date |
| `Ctrl+X` / `Del` | delete task |
| `Ctrl+T` | new group |
| `Ctrl+R` | rename group |
| `Ctrl+W` | delete group |
| `Ctrl+H` / `Tab` | show / hide completed |
| `Ctrl+Q` | quit |

> The vim-style keys (`j k l ;`) match the focus bindings used by tiling WMs like
> i3/sway. Because plain typing searches, those four letters are reserved for
> navigation — every other printable character starts a search.

### Due-date syntax

`today` · `tmw` / `tomorrow` · `mon`…`sun` · `next fri` · `next week` ·
`next week fri` · `in 3 days` / `3d` · `2w` · `in 1 month` · `22 jun` ·
`jun 22 2027` · `22/06` · `2026-06-22` · `22` (bare day-of-month).

Submit an empty due date to clear it.

## Data

State is stored as JSON at:

- `$XDG_DATA_HOME/todui/todos.json` (typically `~/.local/share/todui/todos.json`)

Override the location with the `TODUI_DATA_FILE` environment variable.

## Tiling WM integration

To launch it floating from i3/sway, bind a key to run `todui` in your terminal.
Example for i3:

```
bindsym $mod+d exec --no-startup-id alacritty --class todui -e todui
```

## License

MIT — see [LICENSE](LICENSE).
