//! Pane/window options and tmux formats shared with the layout cache.

pub const WIDTH: &str = "@scrollable_w";
pub const COLUMN: &str = "@scrollable_col";
pub const PRESETS: &str = "@scrollable-presets";
pub const VIEWPORT_X: &str = "@scrollable_x";
pub const SMOOTH: &str = "@scrollable-smooth";
pub const DEFAULT_PRESETS: &str = "33.33 50 66.66 100";
/// Smooth focus animation duration in milliseconds; 0 disables animation.
pub const DEFAULT_SMOOTH_MS: i64 = 140;
/// Width given to a new column and to a column the plugin has never sized.
pub const DEFAULT_WIDTH_PERCENT: f64 = 50.0;
pub const WIDTHS_FORMAT: &str = "#{pane_id} #{@scrollable_w}";
pub const LAYOUT_FORMAT: &str = "#{window_layout}";
pub const SPAN_FORMAT: &str = "#{pane_id} #{pane_left} #{pane_width}";
pub const CACHED_SPAN_FORMAT: &str = "#{pane_left} #{pane_width} #{pane_active} #{@scrollable_col}";
pub const CLIENTS_FORMAT: &str = "#{client_name}|#{client_width}|#{window_offset_x}|#{window_id}";
/// `client_width` and the configured preset width for seeding a pane cache.
pub const DEFAULT_WIDTH_FORMAT: &str =
  "#{client_width} #{?#{@scrollable-width},#{@scrollable-width},50}";
/// Window options read by `status-left`: the bar and the active span percentages.
pub const LAYOUT_BAR: &str = "@scroll_layout_bar";
pub const LAYOUT_PER1: &str = "@scroll_layout_per1";
pub const LAYOUT_PER2: &str = "@scroll_layout_per2";
pub const GEOMETRY_FORMAT: &str = "#{client_width}|#{client_height}|#{status}|#{window_width}x#{window_height}|#{window_zoomed_flag}|#{?#{@scrollable-width},#{@scrollable-width},50}|#{pane_id}";
pub const STATUS_PANES_FORMAT: &str = "#{pane_left}|#{pane_width}|#{pane_active}|#{window_width}";
pub const SPLIT_FORMAT: &str = "#{window_id} #{client_width} #{?#{@scrollable-width},#{@scrollable-width},50} #{pane_current_path}";
pub const CYCLE_FORMAT: &str =
  "#{window_id} #{client_width} #{?#{@scrollable-width},#{@scrollable-width},50}";
