//! Resize the window to its columns' total width and apply the layout.

use crate::{focus, layout, options, session, status, tmux};
use serde_json::Value;

fn same_layout(left: &str, right: &str) -> bool {
  match (
    serde_json::from_str::<Value>(left),
    serde_json::from_str::<Value>(right),
  ) {
    (Ok(left), Ok(right)) => left == right,
    _ => left == right,
  }
}

/// `(left, width)` of the column holding `active` in the applied columns.
fn active_span(applied: &layout::Applied, active: &str) -> Option<(i64, i64)> {
  let mut left = 0;
  for column in &applied.columns {
    if column.panes.iter().any(|pane| pane == active) {
      return Some((left, column.width));
    }
    left += column.width + 1;
  }
  None
}

pub struct Geometry {
  pub client_width: i64,
  pub height: i64,
  pub current: String,
  pub zoomed: bool,
  pub default_width: i64,
  pub active: String,
}

impl Geometry {
  pub fn read(window: &str) -> Option<Self> {
    let info = tmux::display(options::GEOMETRY_FORMAT, Some(window));
    let fields: Vec<&str> = info.split('|').collect();
    let [
      client_width,
      client_height,
      status,
      current,
      zoomed,
      percent,
      active,
    ] = fields.as_slice()
    else {
      return None;
    };
    let rows = match *status {
      "on" => 1,
      "off" => 0,
      rows => rows.parse().unwrap_or(0),
    };
    let client_width: i64 = client_width.parse().ok()?;
    let percent = percent
      .parse::<f64>()
      .unwrap_or(options::DEFAULT_WIDTH_PERCENT);
    Some(Self {
      client_width,
      height: client_height.parse::<i64>().ok()? - rows,
      current: current.to_string(),
      zoomed: *zoomed == "1",
      default_width: layout::cells(percent, client_width),
      active: active.to_string(),
    })
  }
}

/// Lay out a window; `force` manages unmanaged windows and `order` reorders columns.
pub fn fit(window: &str, order: Option<&[usize]>, force: bool) {
  if !force && !session::managed(window) {
    return;
  }
  let Some(geometry) = Geometry::read(window) else {
    return;
  };

  if geometry.zoomed {
    if geometry.current != format!("{}x{}", geometry.client_width, geometry.height) {
      tmux::run(tmux::resize_window(
        window,
        geometry.client_width,
        geometry.height,
      ));
    }
    focus::store_viewport(window);
    return;
  }

  let stored = session::widths(window);
  let Some(applied) = layout::apply(
    &session::window_layout(window),
    geometry.height,
    order,
    &stored,
    Some(geometry.default_width),
    Some(&geometry.active),
  ) else {
    return;
  };

  session::record_widths(&applied.columns);

  let rendered = active_span(&applied, &geometry.active)
    .map(|(left, width)| status::render(left, width, applied.total))
    .unwrap_or_default();
  status::write(window, &rendered);

  if applied.columns.len() <= 1 {
    tmux::run(tmux::set_window(window, "window-size", "latest"));
  } else {
    if geometry.current != format!("{}x{}", applied.total, geometry.height) {
      tmux::chain([
        tmux::set_window(window, "window-size", "manual"),
        tmux::set_window(window, "fill-character", " "),
        tmux::resize_window(window, applied.total, geometry.height),
      ]);
    }

    if !same_layout(&applied.layout, &session::window_layout(window)) {
      tmux::run(tmux::cmd(["select-layout", "-t", window, &applied.layout]));
    }

    focus::scroll(window);
  }
  focus::store_viewport(window);
}
