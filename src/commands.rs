//! `split` and `cycle`, the two user-facing commands.

use crate::{fit, layout, options, session, tmux};

/// Direction to walk the presets and the horizontal width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
  Widen,
  Narrow,
}

impl Direction {
  pub fn step(self) -> i64 {
    match self {
      Self::Widen => 1,
      Self::Narrow => -1,
    }
  }
}

/// Open a new column right of the current one, like niri.
pub fn split() {
  let info = tmux::display(options::SPLIT_FORMAT, None);
  let Some(split) = Split::parse(&info) else {
    return;
  };
  let window = split.window.to_string();
  let default_width = layout::cells(split.percent, split.client_width);

  session::unzoom(&window);
  let Some(active) = session::active_column(&window, Some(default_width)) else {
    return;
  };

  let pane = tmux::read(tmux::cmd([
    "split-window",
    "-h",
    "-f",
    "-l",
    "1",
    "-c",
    split.path,
    "-P",
    "-F",
    "#{pane_id}",
  ]));
  let pane = pane.trim();
  if pane.is_empty() {
    return;
  }
  tmux::run(tmux::set_pane(pane, options::WIDTH, default_width));

  let mut order: Vec<usize> = (0..active.count).collect();
  order.insert(active.index + 1, active.count);
  fit::fit(&window, Some(&order), true);
}

struct Split<'a> {
  window: &'a str,
  client_width: i64,
  percent: f64,
  path: &'a str,
}

impl<'a> Split<'a> {
  fn parse(info: &'a str) -> Option<Self> {
    let mut fields = info.splitn(4, ' ');
    Some(Self {
      window: fields.next()?,
      client_width: fields.next()?.parse().ok()?,
      percent: fields
        .next()
        .and_then(|percent| percent.parse().ok())
        .unwrap_or(options::DEFAULT_WIDTH_PERCENT),
      path: fields.next()?,
    })
  }
}

/// Where `cycle` goes: the next preset in `direction`, or `None` at the ends.
pub fn cycle_target(widths: &[i64], current: i64, direction: Direction) -> Option<usize> {
  let count = widths.len() as i64;
  match widths.iter().position(|width| *width == current) {
    Some(index) => {
      let target = index as i64 + direction.step();
      (0..count).contains(&target).then_some(target as usize)
    }
    None if direction == Direction::Widen => widths.iter().position(|width| *width > current),
    None => widths.iter().rposition(|width| *width < current),
  }
}

/// Move the active column to the next preset width, stopping at the ends.
pub fn cycle(direction: Direction) {
  let info = tmux::display(options::CYCLE_FORMAT, None);
  let Some((window, client_width, percent)) = parse_cycle(&info) else {
    return;
  };
  let window = window.to_string();
  let default_width = layout::cells(percent, client_width);

  session::unzoom(&window);
  let Some(active) = session::active_column(&window, Some(default_width)) else {
    return;
  };

  let presets = tmux::read(tmux::cmd(["show", "-gqv", options::PRESETS]));
  let presets = match presets.trim() {
    "" => options::DEFAULT_PRESETS,
    presets => presets,
  };
  let widths: Vec<i64> = presets
    .split_whitespace()
    .filter_map(|preset| preset.parse::<f64>().ok())
    .map(|percent| layout::cells(percent, client_width))
    .collect();

  let Some(target) = cycle_target(&widths, active.width, direction) else {
    return;
  };

  tmux::chain(
    active
      .panes
      .iter()
      .map(|pane| tmux::set_pane(pane, options::WIDTH, widths[target])),
  );

  fit::fit(&window, None, true);
}

fn parse_cycle(info: &str) -> Option<(&str, i64, f64)> {
  let mut fields = info.split_whitespace();
  Some((
    fields.next()?,
    fields.next()?.parse().ok()?,
    fields
      .next()
      .and_then(|percent| percent.parse().ok())
      .unwrap_or(options::DEFAULT_WIDTH_PERCENT),
  ))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_cycle_info_with_and_without_a_width() {
    assert_eq!(parse_cycle("@0 100 33.33"), Some(("@0", 100, 33.33)));
    assert_eq!(parse_cycle("@0 100"), Some(("@0", 100, 50.0)));
    assert_eq!(parse_cycle("@0"), None);
    assert_eq!(parse_cycle(""), None);
  }

  #[test]
  fn cycles_up_and_stops_at_max() {
    let widths = [32, 49, 66, 99];
    assert_eq!(cycle_target(&widths, 49, Direction::Widen), Some(2));
    assert_eq!(cycle_target(&widths, 99, Direction::Widen), None);
  }

  #[test]
  fn cycles_down_and_stops_at_min() {
    let widths = [32, 49, 66, 99];
    assert_eq!(cycle_target(&widths, 49, Direction::Narrow), Some(0));
    assert_eq!(cycle_target(&widths, 32, Direction::Narrow), None);
  }

  #[test]
  fn off_preset_goes_to_nearest_step() {
    let widths = [32, 49, 66, 99];
    assert_eq!(cycle_target(&widths, 60, Direction::Widen), Some(2));
    assert_eq!(cycle_target(&widths, 60, Direction::Narrow), Some(1));
    assert_eq!(cycle_target(&widths, 20, Direction::Narrow), None);
    assert_eq!(cycle_target(&widths, 200, Direction::Widen), None);
  }

  #[test]
  fn single_preset_never_moves() {
    let widths = [99];
    assert_eq!(cycle_target(&widths, 99, Direction::Widen), None);
    assert_eq!(cycle_target(&widths, 99, Direction::Narrow), None);
  }
}
