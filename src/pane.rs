//! Move focus or swap panes without wrapping at the edges of the strip.

use crate::{fit, session, tmux};

/// A direction accepted by `move-focus` and `swap-pane`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
  Left,
  Right,
  Up,
  Down,
}

impl Move {
  /// Pane flag that is 1 when the pane already touches this edge of the window.
  fn edge(self) -> &'static str {
    match self {
      Self::Left => "pane_at_left",
      Self::Right => "pane_at_right",
      Self::Up => "pane_at_top",
      Self::Down => "pane_at_bottom",
    }
  }

  fn select(self) -> &'static str {
    match self {
      Self::Left => "-L",
      Self::Right => "-R",
      Self::Up => "-U",
      Self::Down => "-D",
    }
  }

  /// tmux pane reference for the neighbour; callers check `edge()` first.
  fn neighbour(self) -> &'static str {
    match self {
      Self::Left => "{left-of}",
      Self::Right => "{right-of}",
      Self::Up => "{up-of}",
      Self::Down => "{down-of}",
    }
  }
}

/// Move focus one pane without wrapping; the pane-changed hook scrolls.
pub fn move_focus(direction: Move) {
  let edge = tmux::display(&format!("#{{{}}}", direction.edge()), None);
  if edge == "1" {
    return;
  }
  tmux::run(tmux::cmd(["select-pane", direction.select()]));
}

/// Swap the active pane with its neighbour, keeping each pane's width.
pub fn swap_pane(direction: Move) {
  let window = tmux::display("#{window_id}", None);
  if window.is_empty() {
    return;
  }
  let window = window.as_str();

  session::unzoom(window);

  let info = tmux::display(&format!("#{{pane_id}} #{{{}}}", direction.edge()), None);
  let Some((active, edge)) = parse_active(&info) else {
    return;
  };
  if edge == "1" {
    return;
  }

  let target = tmux::display(
    "#{pane_id}",
    Some(&format!("{window}.{}", direction.neighbour())),
  );
  if target.is_empty() {
    return;
  }

  tmux::run(tmux::cmd([
    "swap-pane",
    "-s",
    target.as_str(),
    "-t",
    active,
  ]));
  fit::fit(window, None, true);
}

fn parse_active(info: &str) -> Option<(&str, &str)> {
  let mut fields = info.split_whitespace();
  Some((fields.next()?, fields.next()?))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn directions_map_to_tmux_tokens() {
    for (direction, edge, select, neighbour) in [
      (Move::Left, "pane_at_left", "-L", "{left-of}"),
      (Move::Right, "pane_at_right", "-R", "{right-of}"),
      (Move::Up, "pane_at_top", "-U", "{up-of}"),
      (Move::Down, "pane_at_bottom", "-D", "{down-of}"),
    ] {
      assert_eq!(direction.edge(), edge);
      assert_eq!(direction.select(), select);
      assert_eq!(direction.neighbour(), neighbour);
    }
  }

  #[test]
  fn parses_active_pane_and_edge() {
    assert_eq!(parse_active("%3 0"), Some(("%3", "0")));
    assert_eq!(parse_active("%3 1"), Some(("%3", "1")));
    assert_eq!(parse_active("%3"), None);
    assert_eq!(parse_active(""), None);
  }
}
