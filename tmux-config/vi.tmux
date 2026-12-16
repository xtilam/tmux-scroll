set -g popup-style "bg=colour0"
bind-key -n M-e {
  display-popup -E -w 90% -h 90% \
    "tmux capture-pane -p -S - | nvim -R -"
}

bind-key -T copy-mode-vi U send-keys -X start-of-line
bind-key -T copy-mode-vi I send-keys -X end-of-line
bind-key -T copy-mode-vi v send-keys -X begin-selection
bind-key -T copy-mode-vi V send-keys -X select-line
bind-key -T copy-mode-vi y send-keys -X copy-pipe-and-cancel "wl-copy"
bind-key -T copy-mode-vi u send-keys -X halfpage-up
bind-key -T copy-mode-vi d send-keys -X halfpage-down
bind-key -T copy-mode-vi q send-keys -X cancel
