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
- **Added / completed dates** — active todos show when they were added; completed
  ones show when they were finished (un-completing brings the added date back).
- **Live search** — just start typing to filter the current group.
- **Show / hide completed** — toggle finished tasks out of the way.
- **Sensible ordering** — incomplete first, then priority (xtra-high → high →
  none → low), then due date.
- **Plain-JSON storage** — your data is a readable file you own.
- **Selectable styles** — `minimal`, `rounded`, `panel`, `compact` (see below).
- **Follows your theme** — point it at a color file (e.g. your window-manager's
  theme) and todui uses those colors; otherwise it uses the terminal's palette.

## Install

todui is a single self-contained binary. You build it once with Rust's package
manager, Cargo, and you're done.

### 1. Get Rust (if you don't have it)

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then restart your shell (or `source "$HOME/.cargo/env"`).

### 2. Install todui

```sh
cargo install --git https://github.com/OWNER/todui
```

That compiles todui and drops the binary at `~/.cargo/bin/todui`.

### 3. Make sure it's on your PATH

`cargo install` puts binaries in `~/.cargo/bin`. If `todui` isn't found, add it:

```sh
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.profile   # or ~/.zshrc / ~/.bashrc
```

Verify:

```sh
todui --version
```

<details>
<summary>Alternative: build from a clone</summary>

```sh
git clone https://github.com/OWNER/todui
cd todui
cargo install --path .   # installs to ~/.cargo/bin
# ...or just run it from the checkout:
cargo run --release
```
</details>

### Uninstall

```sh
cargo uninstall todui
```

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

## Styles & theming

todui ships four visual styles — run `todui --styles` to list them, or try one
without committing:

```sh
todui --style rounded
```

| Style | Look |
|---|---|
| `minimal` | flat, borderless, reverse-highlight — clean and quiet |
| `rounded` | rounded border panel with an accent selection bar |
| `panel`   | thick bordered panel, filled surface, accent pill tabs |
| `compact` | dense, borderless, accent bar — fits the most on screen |

Colors are read from a theme file if you configure one. Any file made of
`key = "#rrggbb"` lines works — todui looks for `foreground`, `background`,
`accent`, `dim`, `urgent`, `surface`, `highlight`, `color0`…`color15`, and a few
others. This makes it trivial to match a desktop theme. For example, to follow an
i3/sway color theme that gets rewritten on theme switch:

```toml
# ~/.config/todui/config.toml
style  = "minimal"
colors = "~/.config/i3/themes/current/theme/colors.toml"
```

With no `colors` set, todui uses the terminal's own 16-color palette, so it still
matches whatever theme your terminal is using.

## Config & data

| What | Where | Override |
|---|---|---|
| Tasks | `$XDG_DATA_HOME/todui/todos.json` (`~/.local/share/todui/todos.json`) | `$TODUI_DATA_FILE` |
| Config | `$XDG_CONFIG_HOME/todui/config.toml` (`~/.config/todui/config.toml`) | `$TODUI_CONFIG` |

A commented config file is written automatically on first run.

## Tiling WM integration

To launch it floating from i3/sway, bind a key to run `todui` in your terminal.
Example for i3:

```
bindsym $mod+d exec --no-startup-id alacritty --class todui -e todui
```

## License

MIT — see [LICENSE](LICENSE).
