# meow – a cat todo list for your terminal

[🇷🇺 Русский](README.md) · [🇬🇧 English](README.en.md)

A cute, keyboard-driven todo list with a bongo cat sidekick. Runs in your terminal,
supports tags, search, pinning, scheduling, and saves everything in
`~/.local/share/meowdo/meowdo.json`.

This is a Rust rewrite of the original [meowdo](https://github.com/Sycorlax/Meowdo) by Sycorlax.

## Features

- **tasks** — add, edit, delete, mark done
- **descriptions** — each task can have a multi-line description (`m` — edit, `v` — view)
- **notes** — separate NOTES tab for free-form multi-line notes (`Tab` — switch)
- **scheduler** — hide a task until its time (`S`); it lives in the SCHEDULED tab and appears on top when the deadline arrives
- **pinning** — keep important tasks on top
- **tags** — assign tags, filter by 1–6, color-coded marking
- **search** — live filtering via `/`
- **progress bar** — shows how many tasks are done
- **bongo cat** — changes mood depending on the number of active tasks
- **celebration** — all tasks done? cat party!
- **persistence** — data is saved in `~/.local/share/meowdo/meowdo.json`
- **vim-style keys** — `j`/`k`, `g`/`G`, `PgUp`/`PgDn`
- **mouse support** — click to select, wheel to navigate
- **8 color themes** — including monochrome and light variants

## Dependencies

- Rust 1.100.1+ (edition 2024)
- ncurses header libraries

### Installing ncurses (examples)

| OS | Command |
| ---- | --------- |
| Arch Linux | `sudo pacman -S ncurses` |
| Debian/Ubuntu | `sudo apt install libncurses-dev` |
| macOS (Homebrew) | `brew install ncurses` |
| Fedora | `sudo dnf install ncurses-devel` |

## Installation

### From source

```bash
git clone https://github.com/yourusername/Meow.git
cd Meow
cargo build --release
```

The program is built; the binary is in `target/release/meow`.

**Do not run as root** — the program writes to `~/.local/share/meowdo/`.

## Usage

```bash
./target/release/meow
```

### Command-line options

- `--theme <name>` — pick a color theme (overrides the saved one)
- `--data <path>` — alternative data directory

## Default key bindings

| Key | Action |
| ----- | -------- |
| `Tab` | switch TASKS → SCHEDULED → NOTES (Shift-Tab — back) |
| `j` / `↓` | down |
| `k` / `↑` | up |
| `J` / `K` | move selected task/note down / up |
| `g` / `G` | to top / bottom |
| `PgUp` / `PgDn` | page up / down |
| `n` | new task / note / scheduled task |
| `e` | edit selected task / note |
| `m` | edit task description; note in NOTES tab |
| `Enter` | open note — edit if empty, else view |
| `v` | view description / note full-screen |
| `Space` | toggle done/not done |
| `p` | toggle pinning |
| `t` | assign / clear tag |
| `S` | schedule task (hide until deadline) |
| `u` | release scheduled task now |
| `d` | delete selected task / note |
| `D` | delete ALL tasks / notes |
| `/` | search |
| `Esc` | clear search + tag filter |
| `1` … `6` | filter by tag (color-coded) |
| `0` | show all tasks |
| `T` | switch color theme |
| `q` | quit |

## Mouse support

meow supports mice in xterm-compatible terminals (and inside tmux with `set -g mouse on`):

| Action | Result |
| -------- | -------- |
| click on task / note row | select it |
| double-click on task / note | open note (edit if empty, else view) |
| scroll wheel | move selection up / down |
| click on tab in top panel | switch tab |

## Themes

meow ships eight color themes. Press `T` to switch on the fly or pick at launch:

```bash
./meow --theme gruvbox
MEOW_THEME=nord ./meow
```

| Theme | Look |
| ------- | ------ |
| `meow` | classic ANSI palette — follows your terminal's colors (default) |
| `midnight` | contrasty bright colors, for dark backgrounds |
| `dracula` | purple/pink/cyan on `#282a36` |
| `gruvbox` | warm retro palette on `#282828` |
| `nord` | cool nordic blues on `#2e3440` |
| `solarized-light` | muted palette for light backgrounds |
| `white` | monochrome — black-and-white, white text/borders/bars everywhere |
| `green` | monochrome green — classic green phosphor terminal look |

The chosen theme is saved in `meowdo.json` and restored on next launch.
Priority: `--theme` > `MEOW_THEME` > saved theme > `meow`.
Terminals without 256-color support automatically fall back to the 8-color version of each theme.

## Scheduling tasks

Press `S` on a task (or `n` in the SCHEDULED tab) and enter a time. Accepted formats:

| Input | Meaning |
| ------- | --------- |
| `+30m`, `+2h`, `+3d`, `+1w` | relative to now (combines: `+1d 2h`) |
| `18:30` | today at 18:30 (tomorrow if already passed) |
| `today 18:30` / `tomorrow 09:00` | explicit day |
| `2026-11-25` / `2026-11-25 09:00` | explicit date |

Scheduled tasks are hidden from the TASKS list, search, and tag filters; they live in the
SCHEDULED tab (nearest first) with a countdown. When the deadline arrives, they appear at the top
of the TASKS list — the app checks the clock every 30 seconds while open, so no cron or
external script is needed. `u` releases a scheduled task immediately.

## Data storage

- **Directory:** `~/.local/share/meowdo/`
- **File:** `meowdo.json`

### Format

```json
{
  "version": 1,
  "theme": "meow",
  "tasks": [
    {
      "pinned": false, "done": false,
      "tag": "work", "text": "review PR",
      "desc": "multi\nline description",
      "created": 1678896000, "done_at": 1678899600,
      "sched_at": 0
    }
  ],
  "notes": [
    { "text": "free-form multiline note", "created": 1678896000 }
  ]
}
```

`sched_at` is a unix-timestamp: while it is in the future, the task is hidden in the SCHEDULED tab
and becomes visible in the TASKS list only once the time has passed.

### Migrating from older versions

Older meowdo versions stored tasks in plain text `todos.txt` (per line
`<P|->|<x| >|<tag>|<text>|<created_ts>|<done_ts>`). If `meowdo.json` is missing but `todos.txt`
is present, meow imports it automatically on first run and writes `meowdo.json`. The old
`todos.txt` is left untouched as a backup.

## Notes

- Tags are case-insensitive (stored lowercase)
- Maximum 1024 tasks and 512 notes
- Task descriptions and notes support up to 8 lines of 64 characters each

## Troubleshooting

### 🐱 Cat not visible, only strange characters

If the cat looks like `\xe2\xa0\x80\xe2\xa0\x80...` or random characters, your terminal is not in UTF-8.
The cat art uses the Unicode Braille font, requiring UTF-8 encoding.

**Quick fix:**

```bash
export LANG=en_US.UTF-8
export LC_ALL=en_US.UTF-8
./meow
```

**Permanent fix** (add to `~/.bashrc` or `~/.zshrc`):

```bash
echo 'export LANG=en_US.UTF-8' >> ~/.bashrc
echo 'export LC_ALL=en_US.UTF-8' >> ~/.bashrc
source ~/.bashrc
```

### 🎨 Themes look the same / colors seem limited?

meow picks the palette from what your terminal reports. If `tput colors` prints `8`,
only the 8-color version of each theme is used. Check:

```bash
tput colors
```

If your terminal actually supports more colors (most do), set a richer TERM for the session:

```bash
export TERM=xterm-256color
./meow
```

### ❌ «ncurses.h: No such file or directory»

Missing ncurses headers. See the [Dependencies](#dependencies) section above.

## Acknowledgements

- [Sycorlax](https://github.com/Sycorlax/Meowdo) — original meowdo design and implementation
- [Bertieio](https://github.com/Bertieio/) — packaging and AUR maintenance (original)
- [Dusk](https://github.com/XDuskAshes/) — Nix flake and package support (original)

## License

[GPL-3.0](LICENSE) — see the LICENSE file.

---

Made with 💖 and 😺