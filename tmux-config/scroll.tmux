run-shell "tmux-scroll config"
if-shell -b '[[ -n "#{@scroll_bin}" ]] && [[ -f "#{@scroll_bin}" ]]' {
  set -g @scrollable-width "55"
  set -g @scrollable-smooth 70
  set -g @scrollable-presets '30 50 75 100'

  bind-key -T pane-mode o run-shell -b "#{@scroll_bin} split"
  bind-key -n M-= run-shell -b "#{@scroll_bin} cycle +"
  bind-key -n M-- run-shell -b "#{@scroll_bin} cycle -"
  bind-key -n M-h run-shell -b "#{@scroll_bin} move-focus -L"
  bind-key -n M-l run-shell -b "#{@scroll_bin} move-focus -R"
  bind-key -n M-k run-shell -b "#{@scroll_bin} move-focus -U"
  bind-key -n M-j run-shell -b "#{@scroll_bin} move-focus -D"
  bind-key -n M-H run-shell -b "#{@scroll_bin} swap-pane -L"
  bind-key -n M-J run-shell -b "#{@scroll_bin} swap-pane -D"
  bind-key -n M-K run-shell -b "#{@scroll_bin} swap-pane -U"
  bind-key -n M-L run-shell -b "#{@scroll_bin} swap-pane -R"
}
