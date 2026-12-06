# meow – a cat todo list for your terminal

A cute, keyboard-driven todo list with a bongo cat sidekick.  
Runs in your terminal, supports tags, search, pinning, scheduling, and saves everything in `~/.local/share/meowdo/meowdo.json`.

This is a Rust rewrite of the original [meowdo](https://github.com/Sycorlax/Meowdo) by Sycorlax.

## Features

- **tasks** – add, edit, delete, mark done
- **descriptions** – every task can have a multiline description (`m` to edit, `v` to view)
- **notes** – a separate NOTES tab for free-form multiline notes (`Tab` to switch)
- **scheduled** – hide tasks until their due time (press `S`); they live in a SCHEDULED tab and appear at the top of the list when due
- **pinning** – keep important tasks on top
- **tags** – assign tags, filter by 1–6, color-coded
- **search** – live filtering with `/`
- **progress bar** – shows how many tasks are done
- **freaky cat** – changes mood depending on pending tasks
- **celebration** – all tasks done? kitty party!
- **persistent** – data saved to `~/.local/share/meowdo/meowdo.json`
- **vim-like keys** – `j`/`k`, `g`/`G`, `PgUp`/`PgDn`
- **mouse support** – click to select, scroll to navigate
- **8 color themes** – including monochrome and light options

## Dependencies

- Rust 1.100.1+ (edition 2024)
- ncurses development libraries

### Install ncurses (examples)

| OS | Command |
|----|---------|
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

This will compile the program using Cargo. The binary will be in `target/release/meow`.

**Do not run as root** – the program writes to `~/.local/share/meowdo/`.

## Usage

```bash
./target/release/meow
```

### Command-line options

- `--theme <name>` – set color theme (overrides saved preference)
- `--data <path>` – alternate data directory

## Default Key Bindings

| Key | Action |
|-----|--------|
| `Tab` | cycle TASKS → SCHEDULED → NOTES (Shift-Tab back) |
| `j` / `↓` | move down |
| `k` / `↑` | move up |
| `J` / `K` | move selected task/note down / up |
| `g` / `G` | jump to top / bottom |
| `PgUp` / `PgDn` | page up / down |
| `n` | new task / new note / new scheduled task |
| `e` | edit selected task / note |
| `m` | edit task description; edit note in NOTES tab |
| `Enter` | open memo — edit if empty, view otherwise |
| `v` | view description / note full-screen |
| `Space` | toggle done |
| `p` | toggle pin |
| `t` | set / clear tag |
| `S` | schedule task (hidden until then) |
| `u` | release scheduled task now |
| `d` | delete selected task / note |
| `D` | delete ALL tasks / notes / scheduled |
| `/` | search |
| `Esc` | clear search + tag filter |
| `1` … `6` | filter by tag (color-coded) |
| `0` | show all tasks |
| `T` | cycle color theme |
| `q` | quit |

## Mouse Support

meow supports mouse input in xterm-compatible terminals (and inside tmux with `set -g mouse on`):

| Action | Result |
|--------|--------|
| click a task / note row | select it |
| double-click a task / note | open its memo (edit if empty, view otherwise) |
| scroll wheel | move the selection up / down |
| click a tab label in the top bar | switch tab |

## Themes

meow ships eight color themes. Press `T` to cycle through them live, or pick one at startup:

```bash
./meow --theme gruvbox
MEOW_THEME=nord ./meow
```

| Theme | Look |
|-------|------|
| `meow` | classic ANSI palette — follows your terminal's own colors (default) |
| `midnight` | high-contrast brights, for dark backgrounds |
| `dracula` | purple/pink/cyan on `#282a36` |
| `gruvbox` | warm retro palette on `#282828` |
| `nord` | cool frost blues on `#2e3440` |
| `solarized-light` | muted palette tuned for light backgrounds |
| `white` | monochrome — black & white, white text/borders/bars everywhere |
| `green` | monochrome green — classic green phosphor terminal look |

The chosen theme is saved to `meowdo.json` and restored on the next launch.  
Precedence: `--theme` > `MEOW_THEME` > saved theme > `meow`.  
Terminals without 256-color support automatically fall back to an 8-color version of each theme.

## Scheduling Tasks

Press `S` on a task (or `n` in the SCHEDULED tab) and enter a time. Accepted formats:

| Input | Meaning |
|-------|---------|
| `+30m`, `+2h`, `+3d`, `+1w` | relative from now (combinable: `+1d 2h`) |
| `18:30` | today at 18:30 (tomorrow if already past) |
| `today 18:30` / `tomorrow 09:00` | explicit day |
| `2026-11-25` / `2026-11-25 09:00` | explicit date |

Scheduled tasks are hidden from the TASKS list, search and tag filters; they live in the SCHEDULED tab (soonest first) with a countdown. When the time arrives they appear at the top of the TASKS list — the app checks the clock every 30 seconds while open, so no cron job or external script is needed. `u` releases a scheduled task immediately.

## Data Storage

- **Directory:** `~/.local/share/meowdo/`
- **File:** `meowdo.json`

### Format:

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

`sched_at` is a unix timestamp — while it is in the future the task is hidden in the SCHEDULED tab and only becomes visible in the TASKS list once the time has passed.

### Migrating from older versions

Older meowdo versions stored tasks in a plain-text `todos.txt` (`<P|->|<x| >|<tag>|<text>|<created_ts>|<done_ts>` per line). If `meowdo.json` is missing but `todos.txt` is present, meow imports it automatically on first launch and writes `meowdo.json`. The legacy `todos.txt` is left untouched as a backup.

## Notes

- Tags are case-insensitive (stored lowercased)
- Maximum 1024 todos and 512 notes
- Task descriptions and notes support up to 8 lines of 64 characters each

## Troubleshooting

### 🐱 I don't see the cat, just weird characters!

If your cat looks like `\xe2\xa0\x80\xe2\xa0\x80...` or random symbols, your terminal isn't set to UTF-8 mode. The cat art uses Unicode braille characters that require UTF-8 encoding.

**Quick fix:**

```bash
export LANG=en_US.UTF-8
export LC_ALL=en_US.UTF-8
./meow
```

**Permanent fix** (add to your `~/.bashrc` or `~/.zshrc`):

```bash
echo 'export LANG=en_US.UTF-8' >> ~/.bashrc
echo 'export LC_ALL=en_US.UTF-8' >> ~/.bashrc
source ~/.bashrc
```

### 🎨 Themes look the same / colors seem limited?

meow picks its palette from what your terminal reports. If `tput colors` prints `8`, only the 8-color fallback of each theme is used. Check with:

```bash
tput colors
```

If your terminal actually supports more colors (most do), set a richer TERM for the session:

```bash
export TERM=xterm-256color
./meow
```

### ❌ "ncurses.h: No such file or directory"

You're missing the ncurses development libraries. See the [Dependencies](#dependencies) section above for installation commands.

## Contributing

Pull requests are welcome! Please ensure:
- Code compiles without warnings
- `cargo clippy` passes
- The GitHub Actions build passes

## Acknowledgements

- [Sycorlax](https://github.com/Sycorlax/Meowdo) – original meowdo design and implementation
- [Bertieio](https://github.com/Bertieio/) – AUR packaging and maintenance (original)
- [Dusk](https://github.com/XDuskAshes/) – Nix flake & package support (original)

## License

[GPL-3.0](LICENSE) – see LICENSE file for details.

---

Made with 💖 and 😺