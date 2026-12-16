#!/usr/bin/env bash

# utils
build_dist() {
  cargo build --release
  local target
  target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
  mkdir -p dist
  rsync -a "$target/release/tmux-scroll" dist/
}

clean_dist() {
  rm -rf dist
}

install_scroll() {
  local bin_dir="${1:?usage: install_scroll <bin_dir>}"
  install -Dm755 dist/tmux-scroll "$bin_dir/tmux-scroll"
}

# commands
jj-check build "Build release binary" && {
  build_dist
}

jj-check install "Build and install" && {
  if [[ "${USER:-}" != "z44" ]]; then
    echo "warning: no install path configured for user '${USER:-unknown}'; edit jjscript.sh and set your own install_scroll path" >&2
    exit 1
  fi
  build_dist
  install_scroll "${jj_args[1]:-$HOME/.local/bin}"
  clean_dist
}

jj-check test "Run unit tests" && {
  cargo test
}

jj-check tmux "Run tmux with the example config" && {
  export TMUX_CONFIG_DIR="$PWD/tmux-config"
  exec tmux -f "$TMUX_CONFIG_DIR/tmux.conf" "${jj_args[@]:1}"
}

jj-check e2e "Run end-to-end tests" && {
  build_dist
  SCROLL_BIN="$PWD/dist/tmux-scroll" bash ./tests/e2e.sh
  status=$?
  clean_dist
  exit "$status"
}

jj-help
