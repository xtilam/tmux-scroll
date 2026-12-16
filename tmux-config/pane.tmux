bind-key -n M-w kill-pane
bind-key -n M-i resize-pane -Z
bind-key -n M-+ resize-pane -U 5
bind-key -n M-_ resize-pane -D 5
bind-key -T pane-mode M-+ resize-pane -U 5
bind-key -T pane-mode M-_ resize-pane -D 5
bind-key -n M-h if-shell -F '#{pane_at_left}' '' 'select-pane -L'
bind-key -n M-l if-shell -F '#{pane_at_right}' '' 'select-pane -R'
bind-key -n M-k if-shell -F '#{pane_at_top}' '' 'select-pane -U'
bind-key -n M-j if-shell -F '#{pane_at_bottom}' '' 'select-pane -D'

bind-key -n C-M-j select-pane -D \; resize-pane -Z
bind-key -n C-M-k select-pane -U \; resize-pane -Z
bind-key -n C-M-h select-pane -L \; resize-pane -Z
bind-key -n C-M-l select-pane -R \; resize-pane -Z

bind-key -T pane-mode M-w kill-pane
bind-key -T pane-mode M-h select-pane -L
bind-key -T pane-mode M-j select-pane -D
bind-key -T pane-mode M-k select-pane -U
bind-key -T pane-mode M-l select-pane -R
bind-key -T pane-mode M-i resize-pane -Z

bind-key -n M-1 select-window -t 0
bind-key -n M-2 select-window -t 1
bind-key -n M-3 select-window -t 2
bind-key -n M-4 select-window -t 3
bind-key -n M-5 select-window -t 4
bind-key -n M-6 select-window -t 5

bind-key -T pane-mode 1 select-window -t 0 \; switch-client -T pane-mode
bind-key -T pane-mode 2 select-window -t 1 \; switch-client -T pane-mode
bind-key -T pane-mode 3 select-window -t 2 \; switch-client -T pane-mode
bind-key -T pane-mode 4 select-window -t 3 \; switch-client -T pane-mode
bind-key -T pane-mode 5 select-window -t 4 \; switch-client -T pane-mode
bind-key -T pane-mode 6 select-window -t 5 \; switch-client -T pane-mode

bind-key -T pane-mode w kill-pane \; switch-client -T pane-mode
bind-key -T pane-mode o split-window -h -c "#{pane_current_path}" \; switch-client -T pane-mode
bind-key -T pane-mode x split-window -v -c "#{pane_current_path}" \; switch-client -T pane-mode
bind-key -T pane-mode n new-window -c "#{pane_current_path}" \; switch-client -T pane-mode
bind-key -T pane-mode f resize-pane -Z \; switch-client -T pane-mode
bind-key -T pane-mode h select-pane -L \; switch-client -T pane-mode
bind-key -T pane-mode j select-pane -D \; switch-client -T pane-mode
bind-key -T pane-mode k select-pane -U \; switch-client -T pane-mode
bind-key -T pane-mode l select-pane -R \; switch-client -T pane-mode

bind-key -T pane-mode u {
  source-file "$TMUX_CONFIG_DIR/tmux.conf"
  switch-client -T root
}

bind-key -T pane-mode H resize-pane -L 5 \; switch-client -T pane-mode
bind-key -T pane-mode J resize-pane -D 5 \; switch-client -T pane-mode
bind-key -T pane-mode K resize-pane -U 5 \; switch-client -T pane-mode
bind-key -T pane-mode L resize-pane -R 5 \; switch-client -T pane-mode

bind-key -T pane-mode M-H resize-pane -t '{left-of}' -L 5 \; switch-client -T pane-mode
bind-key -T pane-mode M-J resize-pane -t '{down-of}' -D 5 \; switch-client -T pane-mode
bind-key -T pane-mode M-K resize-pane -t '{up-of}' -U 5 \; switch-client -T pane-mode
bind-key -T pane-mode M-L resize-pane -t '{right-of}' -R 5 \; switch-client -T pane-mode

bind-key -T pane-mode C-h swap-pane -s '{left-of}' \; switch-client -T pane-mode
bind-key -T pane-mode C-j swap-pane -s '{down-of}' \; switch-client -T pane-mode
bind-key -T pane-mode C-k swap-pane -s '{up-of}' \; switch-client -T pane-mode
bind-key -T pane-mode C-l swap-pane -s '{right-of}' \; switch-client -T pane-mode
bind-key -T pane-mode r command-prompt -p "Pane name:" "set-option -p @role '%%'" \; switch-client -T pane-mode
bind-key -T pane-mode Escape switch-client -T root
bind-key -T pane-mode i switch-client -T root

bind-key -n M-Tab switch-client -T pane-mode
