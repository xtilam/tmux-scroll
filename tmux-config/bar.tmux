set -g status-style "bg=colour236,fg=colour250"
set -g status-right ""
set-option -g status-justify right
set -g automatic-rename off

set-window-option -g window-status-current-format "\
#{?#{==:#{client_key_table},pane-mode},#[bg=colour1 fg=colour15 bold],}\
 #[bold] #{e|+|:#{window_index},1} #{e|+|:#{pane_index},1}/#{window_panes} "

set-window-option -g window-status-format " #{e|+|:#{window_index},1}-#{e|+|:#{pane_index},1} "

set -g window-status-style "bg=colour15,fg=colour16,bold"
set -g window-status-current-style "fg=colour16,bg=colour39,bold"

set -g status-left "\
#{?#{==:#{client_key_table},pane-mode},\
#[bg=colour1 fg=colour15 bold] pane ,\
#{?#{==:#{client_key_table},prefix},\
#[bg=colour3 fg=colour16 bold] pref ,\
#{?#{==:#{client_key_table},root},\
#[bg=colour15 fg=colour16 bold] root ,\
#[bg=colour15 fg=colour16 bold] #{client_key_table}}}}\
#[bg=colour236 fg=colour250 bold] 󰆍 #S #[reverse] 󱫔 %H:%M #[noreverse nobold]\
#[align=absolute-centre]\
#[bg=default fg=colour153 bold] 󰁍 #{p-2:#{@scroll_layout_per1}}%% \
#[bg=colour233 fg=colour45 bold]#{@scroll_layout_bar}\
#[bg=default fg=colour153 bold] #{p-2:#{@scroll_layout_per2}}%% 󰁔 "

set -g pane-border-format "#{?window_zoomed_flag,#[fg=colour1 bold] [ZOOMED],} #[reverse] #{pane_index}:(#{e|/:#{e|*:#{pane_width},100},#{window_width}}%%) #[noreverse] #{pane_current_command} #{?@role,[#{@role}] ,}"
set -g pane-active-border-style "#{?window_zoomed_flag,bg=default fg=colour1 bold,bg=default fg=colour39 bold}"
set -g status-left-length 4000
set -g status-interval 5
set-option -g status-position top
