bind-key -n M-` detach
set-option -g prefix M-BTab
set-option -g renumber-windows on

source-file "$TMUX_CONFIG_DIR/vi.tmux"
source-file "$TMUX_CONFIG_DIR/pane.tmux"
source-file "$TMUX_CONFIG_DIR/scroll.tmux"
