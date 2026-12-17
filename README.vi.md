# tmux-scroll

[English](README.md) | Tiếng Việt

Bản port Rust của [tmux-scrollable](https://github.com/yanglited/tmux-scrollable), có sẵn
smooth scroll khi focus. Build binary rồi gọi `tmux-scroll config` để cấu hình tmux.

## Demo

https://github.com/user-attachments/assets/34ef66eb-732e-4e2b-bc64-2756541bccbd

## Yêu cầu

- tmux >= 3.8
- Rust (edition 2024)
- POSIX

## Build tmux 3.8 + patch cursor

Dùng Nix:

```sh
nix build github:xtilam/tmux-scroll/patch-tmux
install -Dm755 result/bin/tmux ~/.local/bin/tmux
tmux kill-server
```

Build thủ công:

```sh
git clone --depth 1 --branch 3.8 https://github.com/tmux/tmux.git
cd tmux
patch -p0 < /path/to/tmux-scroll/patch-tmux/cursor-offset.patch
sh autogen.sh && ./configure --disable-debug && make -j"$(nproc)"
install -Dm755 tmux ~/.local/bin/tmux
tmux kill-server
```

## Build

Sửa block `jj-check install` trong `jjscript.sh` trước nếu muốn đổi bin path.

```sh
./jj build
./jj install
```

## Chạy config example

```sh
./jj tmux
```

Export `TMUX_CONFIG_DIR="$PWD/tmux-config"`, chạy
`tmux -f "$TMUX_CONFIG_DIR/tmux.conf"`, pass hết tham số (`./jj tmux new -As dev`, ...).
Không cần plugin tmux.

Phím trong `tmux-config/`:

- `Alt+=` / `Alt+-` — tăng/giảm width cột
- `Alt+hjkl` — đổi focus
- `Alt+Shift+hjkl` — swap pane
- `Alt+Backtick` — detach

## Cách dùng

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

Hook (`tmux-scroll config`): `window-pane-changed` → `focus`,
`session-window-changed` → `restore`, `client-resized` / `after-kill-pane` /
`window-zoomed` / `window-unzoomed` → `fit`, `window-layout-changed` → `status`,
`pane-exited` → `sleep 0.02; fit`.

## CLI

- `split` — mở cột mới
- `cycle +|-` — đổi width cột theo preset
- `move-focus -L|-R|-U|-D` — đổi focus, không wrap
- `swap-pane -L|-R|-U|-D` — đổi chỗ pane, không wrap
- `fit <window-id>` — fit window theo các cột
- `focus <window-id>` — cuộn cột active vào view
- `status <window-id>` — cập nhật option status bar
- `restore <window-id>` — restore viewport x đã lưu
- `config` — cài hook, set `@scroll_bin`

## Option

- `@scrollable-width` — width % cột mới, mặc định `50`
- `@scrollable-presets` — mặc định `33.33 50 66.66 100`
- `@scrollable-smooth` — ms animation focus, mặc định `140`, `0` = tắt
- `@scroll_layout_bar`, `@scroll_layout_per1`, `@scroll_layout_per2` — status bar
- `@scroll_bin` — đường dẫn binary, do `config` set

```tmux
set -g status-left "#{@scroll_layout_per1}% [ #{@scroll_layout_bar} ] #{@scroll_layout_per2}% "
```

## Credit

Cảm ơn Yang Li đã làm ra
[tmux-scrollable](https://github.com/yanglited/tmux-scrollable).

## License

MIT. Xem [LICENSE](LICENSE).
