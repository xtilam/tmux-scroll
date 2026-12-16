#!/usr/bin/env bash
# End-to-end tests on a throwaway tmux server attached to a real kitty window on niri.
set -uo pipefail
cd "$(dirname "$0")" || exit 1

S=${SCROLL_BIN:-$PWD/../dist/tmux-scroll}
if [[ -f $S ]] && [[ $(head -c 2 "$S") == "#!" ]]; then
  S=$(sed -n 's/^bin=//p' "$S" | head -n 1)
fi
SOCK=scroll-e2e
SESSION=test-scroll
TAG=scroll-e2e
TMP=${TMPDIR:-/tmp}/scroll-e2e.$$
RC=$TMP.rc
mkdir -p "$TMP"

t() { tmux -L "$SOCK" "$@"; }
fail() {
  echo "FAIL $*"
  exit 1
}
ok() { echo "ok   $*"; }
eq() { [[ $2 == "$3" ]] && ok "$1" || fail "$1: want [$3] got [$2]"; }

cleanup() {
  t kill-server 2>/dev/null
  [[ -n ${KITTY_PID:-} ]] && kill "$KITTY_PID" 2>/dev/null
  niri msg -j windows 2>/dev/null |
    jq -r --arg t "$TAG" '.[] | select(.app_id == $t or .title == $t) | .id' |
    while read -r id; do niri msg action close-window --id "$id" >/dev/null 2>&1; done
  rm -rf "$TMP" "$RC"
}
trap cleanup EXIT

[[ -x $S ]] || fail "no binary at $S (run: cargo build --release)"
command -v kitty >/dev/null || fail "kitty not found"
command -v jq >/dev/null || fail "jq not found"
niri msg version >/dev/null 2>&1 || fail "niri is not running"

t kill-server 2>/dev/null
niri msg -j windows 2>/dev/null |
  jq -r --arg t "$TAG" '.[] | select(.app_id == $t or .title == $t) | .id' |
  while read -r id; do niri msg action close-window --id "$id" >/dev/null 2>&1; done
sleep 0.2
kitty --class "$TAG" --title "$TAG" tmux -L "$SOCK" -f /dev/null new -As "$SESSION" >/dev/null 2>&1 &
KITTY_PID=$!
for _ in {1..100}; do
  WIN=$(niri msg -j windows | jq -r --arg t "$TAG" '.[] | select(.app_id == $t or .title == $t) | .id' | head -1)
  [[ -n $WIN ]] && break
  sleep 0.1
done
[[ -n ${WIN:-} ]] || fail "kitty window did not appear in niri"
for _ in {1..100}; do
  [[ -n $(t list-clients -F '#{client_width}' 2>/dev/null) ]] && break
  sleep 0.1
done
[[ -n $(t list-clients -F '#{client_width}' 2>/dev/null) ]] || fail "no tmux client attached"
CLIENTS=$(t list-clients -F '#{client_name}' | wc -l | tr -d ' ')
[[ $CLIENTS == 1 ]] || fail "expected exactly one client on $SOCK, got $CLIENTS"
ORIG_PX=$(niri msg -j windows | jq -r --argjson id "$WIN" '.[] | select(.id == $id) | .layout.window_size[0]' | head -1)
[[ -n ${ORIG_PX:-} ]] || ORIG_PX=942

cw() { t list-clients -F '#{client_width}' | head -1 | tr -d ' '; }
off() { t list-clients -F '#{window_offset_x}' | head -1 | tr -d ' '; }
winw() { t display -p -t "$SESSION" '#{window_width}' | tr -d ' '; }
zoomf() { t display -p -t "$SESSION" '#{window_zoomed_flag}' | tr -d ' '; }
count() { t list-panes -t "$SESSION" -F '#{pane_left}' | wc -l | tr -d ' '; }
lefts() { t list-panes -t "$SESSION" -F '#{pane_left}' | sort -n | tr '\n' ' '; }
run() {
  t run-shell "$S $*" >/dev/null
  sleep 0.4
}
col_width() {
  t list-panes -t "$SESSION" -F '#{@scrollable_col} #{@scrollable_w}' |
    awk -v c="$1" '$1 == c { print $2; exit }'
}
col_left() {
  t list-panes -t "$SESSION" -F '#{@scrollable_col} #{pane_left}' |
    awk -v c="$1" '$1 == c { print $2; exit }'
}
col_ids() { t list-panes -t "$SESSION" -F '#{@scrollable_col} #{pane_id}' | awk -v c="$1" '$1 == c { print $2 }'; }
visible() {
  local o
  o=$(off)
  o=${o:-0}
  awk -v o="$o" -v l="$(col_left "$1")" -v w="$(col_width "$1")" -v c="$2" '
    BEGIN { print (l >= o && l + w <= o + c ? "yes" : "no") }'
}
select_col() { t select-pane -t "$(col_ids "$1" | head -1)"; sleep 0.35; }
active() { t display -p '#{pane_id}'; }
col_top() {
  t list-panes -t "$SESSION" -F '#{@scrollable_col} #{pane_top} #{pane_id}' |
    awk -v c="$1" '$1 == c { print $2, $3 }' | sort -n | head -1 | cut -d' ' -f2
}
col_bottom() {
  t list-panes -t "$SESSION" -F '#{@scrollable_col} #{pane_top} #{pane_id}' |
    awk -v c="$1" '$1 == c { print $2, $3 }' | sort -n | tail -1 | cut -d' ' -f2
}
cells() { awk -v p="$1" -v cw="$2" 'BEGIN { w = int((cw + 1) * p / 100) - 1; print (w < 1 ? 1 : w) }'; }
scroll_bar() { t show -wv -t "$SESSION" @scroll_layout_bar 2>/dev/null; }
scroll_per1() { t show -wv -t "$SESSION" @scroll_layout_per1 2>/dev/null; }
scroll_per2() { t show -wv -t "$SESSION" @scroll_layout_per2 2>/dev/null; }
scroll_pcts() { printf '%s %s' "$(scroll_per1)" "$(scroll_per2)"; }
bar_width() { printf '%s' "$(scroll_bar | sed 's/#\[[^]]*\]//g')" | LC_ALL=C.UTF-8 wc -m | tr -d ' '; }
expected_scroll_pcts() {
  local total left width start end
  total=$(winw)
  left=$(t display -p -t "$SESSION" '#{pane_left}')
  width=$(t display -p -t "$SESSION" '#{pane_width}')
  start=$(( (left * 100 + total / 2) / total ))
  end=$(( ((left + width) * 100 + total / 2) / total ))
  printf '%s %s' "$start" "$end"
}

t set-hook -g 'session-window-changed[tmux-scrollable]' 'run-shell true' >/dev/null
t run-shell "$S config" >/dev/null
sleep 0.4
eq "config points @scroll_bin at the binary" "$(t show -gv @scroll_bin)" "$(readlink -f "$S")"
eq "config installs the window-switch restore hook" \
  "$(t show-hooks -g | grep -c 'session-window-changed\[tmux-scrollable\].*restore #{window_id}')" "1"
eq "config installs one pane-focus hook" \
  "$(t show-hooks -gw | grep -c 'window-pane-changed\[tmux-scrollable\]')" "1"
eq "config installs the pane-exited hook" \
  "$(t show-hooks -gw | grep -c 'pane-exited\[tmux-scrollable\]')" "1"
eq "config installs the layout hook" \
  "$(t show-hooks -gw | grep -c 'window-layout-changed\[tmux-scrollable\]')" "1"
t set -g @scrollable-width 50 >/dev/null
t set -g @scrollable-presets '33.33 50 66.66 100' >/dev/null
CW=$(cw)
[[ -n $CW && $CW -gt 10 ]] || fail "bad client width [$CW]"
W33=$(cells 33.33 "$CW")
W50=$(cells 50 "$CW")
W66=$(cells 66.66 "$CW")
W100=$(cells 100 "$CW")
echo "client ${CW}x$(t display -p -t "$SESSION" '#{client_height}'), presets: $W33 $W50 $W66 $W100"

eq "fresh window has no width cache" "$(t display -p '#{@scrollable_w}')" ""
eq "fresh window has no column cache" "$(t display -p '#{@scrollable_col}')" ""
t run-shell "$S focus #{window_id}" >/dev/null
sleep 0.4
eq "focus seeds the preset default width" "$(t display -p '#{@scrollable_w}')" "$W50"
eq "focus seeds the column index" "$(t display -p '#{@scrollable_col}')" "0"
eq "focus sets the status bar" "$([[ -n $(scroll_bar) ]] && echo yes)" "yes"
eq "focus sets the percentages" "$(scroll_pcts)" "0 100"
eq "status bar has 10 cells" "$(bar_width)" "10"
eq "status bar uses reverse without colours" \
  "$([[ $(scroll_bar) == *"#[reverse]"* && $(scroll_bar) != *"bg="* && $(scroll_bar) != *"fg="* ]] && echo yes)" "yes"

run split
eq "first split uses the preset width for the first column" "$(winw)" "$((2 * W50 + 1))"
eq "first split lefts" "$(lefts)" "0 $((W50 + 1)) "
eq "first split widths" "$(col_width 0) $(col_width 1)" "$W50 $W50"

run split
eq "second split appends a column" "$(winw)" "$((3 * W50 + 2))"
eq "second split lefts" "$(lefts)" "0 $((W50 + 1)) $((2 * W50 + 2)) "
eq "each column carries its width" "$(col_width 0) $(col_width 1) $(col_width 2)" "$W50 $W50 $W50"
eq "fit sets the status bar" "$([[ -n $(scroll_bar) ]] && echo yes)" "yes"
eq "status bar has 10 cells after split" "$(bar_width)" "10"
eq "status percentages follow the focused column" "$(scroll_pcts)" "$(expected_scroll_pcts)"

select_col 0
eq "focus updates the status percentages for the new column" "$(scroll_pcts)" "$(expected_scroll_pcts)"
eq "focus first column is visible" "$(visible 0 "$CW")" "yes"
for i in 1 2; do
  select_col "$i"
  eq "focus column $i is fully visible" "$(visible "$i" "$CW")" "yes"
done
select_col 0
eq "focus back to first column" "$(visible 0 "$CW")" "yes"

run cycle +
eq "cycle + 50% -> 66%" "$(col_width 0)" "$W66"
eq "cycle + resizes the window" "$(winw)" "$((W66 + 2 * W50 + 2))"
run cycle +
eq "cycle + 66% -> 100%" "$(col_width 0)" "$W100"
run cycle +
eq "cycle + at 100% is a no-op" "$(col_width 0)" "$W100"
eq "cycle + at 100% keeps the window" "$(winw)" "$((W100 + 2 * W50 + 2))"

run cycle -
eq "cycle - 100% -> 66%" "$(col_width 0)" "$W66"
run cycle -
eq "cycle - 66% -> 50%" "$(col_width 0)" "$W50"
run cycle -
eq "cycle - 50% -> 33%" "$(col_width 0)" "$W33"
eq "33% column is narrower than the terminal" "$(winw)" "$((W33 + 2 * W50 + 2))"
run cycle -
eq "cycle - at 33% is a no-op" "$(col_width 0)" "$W33"

run cycle +
eq "cycle + 33% -> 50%" "$(col_width 0)" "$W50"
run cycle +
eq "cycle + 50% -> 66%" "$(col_width 0)" "$W66"
run cycle +
eq "cycle + 66% -> 100%" "$(col_width 0)" "$W100"
eq "cycle + resizes back" "$(winw)" "$((W100 + 2 * W50 + 2))"
run cycle +
eq "cycle + at 100% still a no-op" "$(col_width 0)" "$W100"

ODD=$(((W66 + W100) / 2))
t set -p -t "$(col_ids 0 | head -1)" @scrollable_w "$ODD"
t run-shell "$S fit #{window_id}" >/dev/null
sleep 0.4
eq "fit applies an off-preset width" "$(col_width 0)" "$ODD"
run cycle +
eq "cycle + from off-preset goes up" "$(col_width 0)" "$W100"
run cycle +
eq "cycle + from off-preset again is max" "$(col_width 0)" "$W100"
run cycle -
eq "cycle - from off-preset goes down" "$(col_width 0)" "$W66"

"$S" cycle >"$RC" 2>&1
eq "cycle without direction exits 2" "$?" "2"
"$S" cycle x >"$RC" 2>&1
eq "cycle with a bad direction exits 2" "$?" "2"
"$S" fit >"$RC" 2>&1
eq "fit without a window exits 2" "$?" "2"
"$S" nonsense >"$RC" 2>&1
eq "unknown command exits 2" "$?" "2"

select_col 1
t resize-pane -Z -t "$(col_ids 1 | head -1)" >/dev/null
sleep 0.45
eq "zoom fills the terminal" "$(winw)" "$CW"
eq "zoomed window has no horizontal offset" "$(off)" ""
timeout 5 tmux -L "$SOCK" run-shell "$S cycle +" >/dev/null || fail "cycle while zoomed deadlocks"
sleep 0.5
eq "cycle while zoomed unzooms" "$(zoomf)" "0"
select_col 0
sleep 0.4

CW_BEFORE=$(cw)
WW_BEFORE=$(winw)
WIDTHS_BEFORE="$(col_width 0) $(col_width 1) $(col_width 2)"
niri msg action set-window-width --id "$WIN" 1400 >/dev/null
for _ in {1..40}; do
  [[ $(cw) != "$CW_BEFORE" ]] && break
  sleep 0.1
done
sleep 0.4
[[ $(cw) != "$CW_BEFORE" ]] || fail "niri resize did not reach tmux"
eq "terminal resize keeps the window width" "$(winw)" "$WW_BEFORE"
eq "terminal resize keeps the columns fixed" "$(col_width 0) $(col_width 1) $(col_width 2)" "$WIDTHS_BEFORE"
select_col 0
eq "after resize, column 0 is visible" "$(visible 0 "$(cw)")" "yes"
for i in 1 2; do
  select_col "$i"
  eq "after resize, column $i is fully visible" "$(visible "$i" "$(cw)")" "yes"
done
niri msg action set-window-width --id "$WIN" "$ORIG_PX" >/dev/null
for _ in {1..40}; do
  [[ $(cw) == "$CW_BEFORE" ]] && break
  sleep 0.1
done
sleep 0.4

select_col 1
for _ in 1 2 3; do t run-shell -b "$S fit #{window_id}" >/dev/null; done
sleep 1.0
LAYOUT=$(t display -p -t "$SESSION" '#{window_layout}')
echo "$LAYOUT" | jq -e . >/dev/null || fail "concurrent fit corrupted the layout: $LAYOUT"
eq "concurrent fit keeps the total width" "$(winw)" \
  "$(t list-panes -t "$SESSION" -F '#{@scrollable_col} #{@scrollable_w}' | awk '{ s[$1] = $2 } END { t = 0; for (c in s) t += s[c]; print t + length(s) - 1 }')"

t run-shell "$S config" >/dev/null
sleep 0.3
eq "re-running config keeps one pane-focus hook" \
  "$(t show-hooks -gw | grep -c 'window-pane-changed\[tmux-scrollable\]')" "1"
select_col 0
eq "re-sourced hooks still scroll on focus" "$(visible 0 "$(cw)")" "yes"

LAST=$(count)
t kill-pane -t "$(col_ids 2 | head -1)" >/dev/null
sleep 0.5
eq "killing a column shrinks the window" "$(count)" "$((LAST - 1))"
eq "layout stays consistent after a kill" "$(winw)" \
  "$(t list-panes -t "$SESSION" -F '#{@scrollable_col} #{@scrollable_w}' | awk '{ s[$1] = $2 } END { t = 0; for (c in s) t += s[c]; print t + length(s) - 1 }')"

t send-keys -t "$(col_ids 1 | head -1)" 'exit' Enter
sleep 0.8
eq "shell exit removes its column" "$(count)" "1"
eq "a single column fills the terminal again" "$(winw)" "$(cw)"
eq "a single column resets window-size" "$(t show -wv -t "$SESSION" window-size)" "latest"
eq "single column status bar is full active" "$(scroll_pcts)" "0 100"
eq "single column status bar has 10 cells" "$(bar_width)" "10"

SINGLE=$(col_width 0)
W50=$(cells 50 "$(cw)")
run split
sleep 0.2
t split-window -v -t "$(col_ids 1 | head -1)" >/dev/null
sleep 0.5
t run-shell "$S fit #{window_id}" >/dev/null
sleep 0.4
eq "vertical split stacks inside the column" "$(count)" "3"
eq "stacked panes keep the column width" "$(col_width 1)" "$W50"
eq "nested split keeps two columns" "$(winw)" "$((SINGLE + W50 + 1))"

select_col 0
run move-focus -R
eq "move-focus updates the status percentages" "$(scroll_pcts)" "$(expected_scroll_pcts)"
eq "move-focus -R enters the next column" "$(t display -p '#{@scrollable_col}')" "1"
eq "move-focus -R scrolls the column into view" "$(visible 1 "$(cw)")" "yes"
EDGE=$(active)
run move-focus -R
eq "move-focus -R at the right edge does not wrap" "$(active)" "$EDGE"
run move-focus -L
eq "move-focus -L returns to the first column" "$(t display -p '#{@scrollable_col}')" "0"
eq "move-focus -L scrolls back" "$(visible 0 "$(cw)")" "yes"
EDGE=$(active)
run move-focus -L
eq "move-focus -L at the left edge does not wrap" "$(active)" "$EDGE"

t select-pane -t "$(col_top 1)" >/dev/null
sleep 0.35
EDGE=$(active)
run move-focus -U
eq "move-focus -U at the top does not wrap" "$(active)" "$EDGE"
run move-focus -D
eq "move-focus -D focuses the pane below" "$(active)" "$(col_bottom 1)"
EDGE=$(active)
run move-focus -D
eq "move-focus -D at the bottom does not wrap" "$(active)" "$EDGE"
run move-focus -U
eq "move-focus -U focuses the pane above" "$(active)" "$(col_top 1)"

select_col 0
A=$(active)
B=$(col_top 1)
W0=$(col_width 0)
W1=$(col_width 1)
WINW=$(winw)
run swap-pane -R
eq "swap-pane -R keeps the active pane" "$(active)" "$A"
eq "swap-pane -R moves the active pane into the next column" \
  "$(t display -p -t "$A" '#{@scrollable_col}')" "1"
eq "swap-pane -R moves the target into the first column" \
  "$(t display -p -t "$B" '#{@scrollable_col}')" "0"
eq "swap-pane -R keeps each pane's width" \
  "$(t display -p -t "$A" '#{@scrollable_w}') $(t display -p -t "$B" '#{@scrollable_w}')" \
  "$W0 $W1"
eq "swap-pane -R swaps the column widths" "$(col_width 0) $(col_width 1)" "$W1 $W0"
eq "swap-pane -R does not resize the window" "$(winw)" "$WINW"
eq "swap-pane -R scrolls the moved pane into view" "$(visible 1 "$(cw)")" "yes"

run swap-pane -L
eq "swap-pane -L moves the active pane back" \
  "$(t display -p -t "$A" '#{@scrollable_col}')" "0"
eq "swap-pane -L moves the target back" \
  "$(t display -p -t "$B" '#{@scrollable_col}')" "1"
eq "swap-pane -L restores the column widths" "$(col_width 0) $(col_width 1)" "$W0 $W1"

TOP=$(col_top 1)
BOTTOM=$(col_bottom 1)
t select-pane -t "$TOP" >/dev/null
sleep 0.35
WINW=$(winw)
run swap-pane -D
eq "swap-pane -D keeps the active pane" "$(active)" "$TOP"
eq "swap-pane -D swaps the stacked panes" "$(col_top 1)" "$BOTTOM"
eq "swap-pane -D keeps the window width" "$(winw)" "$WINW"
eq "swap-pane -D keeps the column width" "$(col_width 1)" "$W1"
run swap-pane -D
eq "swap-pane -D at the bottom does not wrap" "$(col_top 1)" "$BOTTOM"

select_col 0
LEFT_WIDTH=$(col_width 0)
LEFT_EDGE=$(col_left 0)
WINW=$(winw)
EDGE=$(active)
run swap-pane -L
eq "swap-pane -L at the left edge keeps the layout" \
  "$(col_width 0) $(col_left 0) $(winw)" "$LEFT_WIDTH $LEFT_EDGE $WINW"
eq "swap-pane -L at the left edge keeps the active pane" "$(active)" "$EDGE"

select_col 1
RIGHT_WIDTH=$(col_width 1)
RIGHT_EDGE=$(col_left 1)
EDGE=$(active)
run swap-pane -R
eq "swap-pane -R at the right edge keeps the layout" \
  "$(col_width 1) $(col_left 1) $(winw)" "$RIGHT_WIDTH $RIGHT_EDGE $WINW"
eq "swap-pane -R at the right edge keeps the active pane" "$(active)" "$EDGE"

select_col 0
t run-shell "$S fit #{window_id}" >/dev/null
sleep 0.4
A=$(active)
B=$(col_top 1)
t swap-pane -s "$B" -t "$A" >/dev/null
sleep 0.5
eq "native swap-pane updates the status percentages" "$(scroll_pcts)" "$(expected_scroll_pcts)"
t swap-pane -s "$B" -t "$A" >/dev/null
sleep 0.5

select_col 1
run cycle +
run cycle +
sleep 0.2
SAVED_X=$(t show -wv -t "$SESSION" @scrollable_x)
eq "fit stores the actual viewport x" "$SAVED_X" "$(off)"
[[ -n $SAVED_X && $SAVED_X != 0 ]] || fail "saved viewport x is empty or zero: [$SAVED_X]"
FIRST_WIN=$(t display -p -t "$SESSION" '#{window_id}')
t new-window -d -t "$SESSION:" >/dev/null
OTHER_INDEX=$(t list-windows -t "$SESSION" -F '#{window_id} #{window_index}' |
  awk -v w="$FIRST_WIN" '$1 != w { print $2; exit }')
t select-window -t "$SESSION:$OTHER_INDEX" >/dev/null
sleep 0.5
t select-window -t "$FIRST_WIN" >/dev/null
sleep 0.5
eq "switching windows restores the saved viewport x" "$(off)" "$SAVED_X"

select_col 0
t run-shell -b "$S move-focus -R" >/dev/null
sleep 0.03
t run-shell -b "$S move-focus -L" >/dev/null
sleep 0.6
eq "rapid reverse move-focus ends on the first column" \
  "$(t display -p '#{@scrollable_col}')" "0"
eq "rapid reverse move-focus keeps the column visible" "$(visible 0 "$(cw)")" "yes"

t run-shell -b "$S move-focus -R" >/dev/null
sleep 0.06
t select-window -t "$SESSION:$OTHER_INDEX" >/dev/null
sleep 0.3
MID_X=$(t show -wv -t "$FIRST_WIN" @scrollable_x)
[[ -n $MID_X ]] || fail "cancelled animation did not store viewport x"
t select-window -t "$FIRST_WIN" >/dev/null
sleep 0.4
eq "cancelled animation still restores its saved viewport x" "$(off)" "$MID_X"

"$S" move-focus >"$RC" 2>&1
eq "move-focus without a direction exits 2" "$?" "2"
"$S" move-focus -X >"$RC" 2>&1
eq "move-focus with a bad direction exits 2" "$?" "2"
"$S" swap-pane >"$RC" 2>&1
eq "swap-pane without a direction exits 2" "$?" "2"
"$S" swap-pane x >"$RC" 2>&1
eq "swap-pane with a bad direction exits 2" "$?" "2"
"$S" config extra >"$RC" 2>&1
eq "config with an argument exits 2" "$?" "2"

echo all ok
