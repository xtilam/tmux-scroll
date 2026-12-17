# tmux-scroll

English | [Tiếng Việt](README.vi.md)

Rust port of [tmux-scrollable](https://github.com/yanglited/tmux-scrollable), with smooth
focus scrolling included. Build the binary and run `tmux-scroll config` to set up tmux.

## Demo

https://github.com/user-attachments/assets/34ef66eb-732e-4e2b-bc64-2756541bccbd

## Requirements

- tmux >= 3.8
- Rust (edition 2024)
- POSIX

## Build tmux 3.8 + cursor patch

With Nix:

```sh
nix build github:xtilam/tmux-scroll/patch-tmux
install -Dm755 result/bin/tmux ~/.local/bin/tmux
tmux kill-server
```

Manually:

```sh
git clone --depth 1 --branch 3.8 https://github.com/tmux/tmux.git
cd tmux
patch -p0 < /path/to/tmux-scroll/patch-tmux/cursor-offset.patch
sh autogen.sh && ./configure --disable-debug && make -j"$(nproc)"
install -Dm755 tmux ~/.local/bin/tmux
tmux kill-server
```

## Build

Edit the `jj-check install` block in `jjscript.sh` first if you want a different binary
path.

```sh
./jj build
./jj install
```

## Try the example config

```sh
./jj tmux
```

Exports `TMUX_CONFIG_DIR="$PWD/tmux-config"`, runs `tmux -f "$TMUX_CONFIG_DIR/tmux.conf"`,
forwards args (`./jj tmux new -As dev`, ...). No tmux plugins needed.

Keys in `tmux-config/`:

- `Alt+=` / `Alt+-` — cycle column width
- `Alt+hjkl` — move focus
- `Alt+Shift+hjkl` — swap pane
- `Alt+Backtick` — detach

## Usage

```tmux
run-shell "tmux-scroll config"

set -g @scrollable-width "33.33"
set -g @scrollable-presets '33.33 50 66.66 100'
set -g @scrollable-smooth 140

bind-key -n M-h run-shell -b "#{@scroll_bin} move-focus -L"
bind-key -n M-l run-shell -b "#{@scroll_bin} move-focus -R"
bind-key -n M-k run-shell -b "#{@scroll_bin} move-focus -U"
bind-key -n M-j run-shell -b "#{@scroll_bin} move-focus -D"
bind-key -n M-= run-shell -b "#{@scroll_bin} cycle +"
bind-key -n M-- run-shell -b "#{@scroll_bin} cycle -"
bind-key -T pane-mode o run-shell -b "#{@scroll_bin} split"
bind-key -n M-H run-shell -b "#{@scroll_bin} swap-pane -L"
bind-key -n M-L run-shell -b "#{@scroll_bin} swap-pane -R"
```

Hooks (`tmux-scroll config`): `window-pane-changed` → `focus`,
`session-window-changed` → `restore`, `client-resized` / `after-kill-pane` /
`window-zoomed` / `window-unzoomed` → `fit`, `window-layout-changed` → `status`,
`pane-exited` → `sleep 0.02; fit`.

## CLI

- `split` — new column
- `cycle +|-` — cycle column width
- `move-focus -L|-R|-U|-D` — move focus, no wrap
- `swap-pane -L|-R|-U|-D` — swap pane, no wrap
- `fit <window-id>` — fit window to columns
- `focus <window-id>` — scroll active column into view
- `status <window-id>` — update status bar options
- `restore <window-id>` — restore saved viewport x
- `config` — install hooks, set `@scroll_bin`

## Options

- `@scrollable-width` — new column width %, default `50`
- `@scrollable-presets` — default `33.33 50 66.66 100`
- `@scrollable-smooth` — focus animation ms, default `140`, `0` = off
- `@scroll_layout_bar`, `@scroll_layout_per1`, `@scroll_layout_per2` — status bar output
- `@scroll_bin` — binary path, set by `config`

```tmux
set -g status-left "#{@scroll_layout_per1}% [ #{@scroll_layout_bar} ] #{@scroll_layout_per2}% "
```

## Credit

Thanks to Yang Li, who made
[tmux-scrollable](https://github.com/yanglited/tmux-scrollable).

## License

MIT. See [LICENSE](LICENSE).
