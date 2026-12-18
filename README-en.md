# meow – a cat-themed to-do list for the terminal

[🇷🇺 Русский](README.md) · [🇬🇧 English](README-en.md)

A cute, keyboard-driven to-do list with a bongocat as your companion.
Runs in the terminal, supports tags, search, pinning, scheduling, and saves
everything to `~/.local/share/meowdo/meowdo.json`.

This is a Rust rewrite of the original [meowdo](https://github.com/Sycorlax/Meowdo) by Sycorlax.

## Features

- **tasks** - add, edit, delete, mark done
- **descriptions** - every task can have a multiline description (`m` — edit, `v` — view)
- **notes** - a separate NOTES tab for free-form multiline notes (`Tab` — switch)
- **scheduler** - hide a task until its time (`S`); it lives in the SCHEDULED tab and appears at the top when the time comes
- **pinning** - keeps important tasks at the top
- **tags** - assign tags, filter by 1 of 6, color-coded markers
- **search** - live filtering via the `/` key
- **progress bar** - shows how many tasks are done
- **bongocat** - changes mood depending on the number of active tasks
- **celebration** - all tasks done? the cat starts celebrating!
- **persistence** - data is saved to `~/.local/share/meowdo/meowdo.json`
- **vim-style keys** - `j`/`k`, `g`/`G`, `PgUp`/`PgDn`
- **mouse support** - meow supports mice in xterm-compatible terminals
- **8 color themes** - including monochrome and light variants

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

Once built, the binary will be at `target/release/meow`.

**Do not run as root!** — the program writes to `~/.local/share/meowdo/`.

## Usage

```bash
./target/release/meow
```

### Command-line flags

- `--theme <name>` — pick a color theme (overrides the saved one)
- `--data <path>` — alternate data directory

## Default hotkeys

| Key | Action |
| ----- | -------- |
| `Tab` | switch TASKS → SCHEDULED → NOTES (Shift-Tab — back) |
| `j` / `↓` | down |
| `k` / `↑` | up |
| `J` / `K` | move the selected task/note down / up |
| `g` / `G` | go to top / bottom |
| `PgUp` / `PgDn` | page up / down |
| `n` | new task / note / scheduled task |
| `e` | edit the selected task / note |
| `m` | edit a task's description; a note in the NOTES tab |
| `Enter` | open a note — edit if empty, otherwise view |
| `v` | view a description / note full-screen |
| `Space` | toggle "done" |
| `p` | toggle pinning |
| `t` | assign / remove a tag |
| `S` | schedule a task (hide until its time) |
| `u` | run a scheduled task now |
| `d` | delete the selected task / note |
| `D` | delete ALL tasks / notes / scheduled |
| `/` | search |
| `Esc` | reset search + tag filter |
| `1` … `6` | filter by tag (color-coded markers) |
| `0` | show all tasks |
| `T` | switch color theme |
| `q` | quit |

## Mouse support

meow supports mice in xterm-compatible terminals:

## Themes

meow ships eight color themes. Press `T` to switch on the fly, or pick one at launch:

```bash
./meow --theme gruvbox
MEOW_THEME=nord ./meow
```

| Theme | Look |
| ------- | ------ |
| `meow` | classic ANSI palette — follows your terminal's colors (default) |
| `midnight` | high-contrast bright colors, for dark backgrounds |
| `dracula` | purple/pink/cyan on `#282a36` |
| `gruvbox` | warm retro palette on `#282828` |
| `nord` | frosty cool blues on `#2e3440` |
| `solarized-light` | muted palette for light backgrounds |
| `white` | monochrome — black and white, white text/frames/bars everywhere |
| `green` | monochrome green — classic green-phosphor terminal look |

The selected theme is saved in `meowdo.json` and restored on the next launch.
Priority: `--theme` > `MEOW_THEME` > saved theme > `meow`.
Terminals without 256-color support automatically fall back to each theme's 8-color version.

## Scheduling tasks

Press `S` on a task (or `n` in the SCHEDULED tab) and enter a time. Accepted formats:

| Input | Meaning |
| ------- | --------- |
| `+30m`, `+2h`, `+3d`, `+1w` | relative to now (combinable: `+1d 2h`) |
| `18:30` | today at 18:30 or tomorrow |
| `today 18:30` / `tomorrow 09:00` | explicit day |
| `2026-11-25` / `2026-11-25 09:00` | explicit date |

Scheduled tasks are hidden from the TASKS list, search and tag filters; they live in the SCHEDULED
tab (soonest first) with a countdown. When the time comes, they appear at the top of the TASKS
list — the app checks the clock every 30 seconds while open, so no cron or external script is needed.
`u` runs a scheduled task immediately.

## Data storage

- **Directory:** `~/.local/share/meowdo/`
- **File:** `meowdo.json`

### Migrating from older versions

Older meowdo versions stored tasks as plain text in `todos.txt`. If `meowdo.json` is missing but `todos.txt`
is present, meow imports it automatically on first run and writes `meowdo.json`.
The old `todos.txt` stays untouched as a backup.

## Notes

- Tags are case-insensitive (stored in lowercase)
- Maximum 1024 tasks and 512 notes
- Task descriptions and notes support up to 8 lines of 64 characters each

## Troubleshooting

### 🐱 The cat isn't visible, only strange characters

If the cat looks like `\xe2\xa0\x80\xe2\xa0\x80...` or random characters, your terminal isn't in UTF-8.
The cat art uses the Unicode Braille font, which requires UTF-8 encoding.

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

meow picks its palette from what the terminal reports. If `tput colors` prints `8`,
only the 8-color version of each theme is used. Check:

```bash
tput colors
```

If your terminal actually supports more colors (most do) and you want more:

```bash
export TERM=xterm-256color
./meow
```

### ❌ "ncurses.h: No such file or directory"

You're missing the ncurses headers. See the [Dependencies](#dependencies) section above.

## Acknowledgments

- [Sycorlax](https://github.com/Sycorlax/Meowdo) — original design and implementation of meowdo
- [Bertieio](https://github.com/Bertieio/) — AUR packaging and maintenance (original)
- [Dusk](https://github.com/XDuskAshes/) — Nix flake and package support (original)

## License

[GPL-3.0](LICENSE) — see the LICENSE file for details.

---

Made with 💖 and 😺