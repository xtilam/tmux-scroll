//! Scroll clients to the active column and preserve each window's viewport x.

use crate::{options, session, status, tmux};
use std::ffi::OsString;
use std::time::{Duration, Instant};

const SMOOTH_FRAMES: i64 = 10;
const CANCEL_POLL_MS: u64 = 2;

/// Span of the active column from cache, falling back to the layout tree.
fn active_span(window: &str) -> Option<(i64, i64)> {
  let cached = tmux::read(tmux::cmd([
    "list-panes",
    "-t",
    window,
    "-F",
    options::CACHED_SPAN_FORMAT,
  ]));
  span_from_cache(&cached).or_else(|| session::active_span(window, session::default_width()))
}

#[derive(Clone, Copy)]
struct Pane {
  left: i64,
  width: i64,
  active: bool,
  column: Option<i64>,
}

fn span_from_cache(panes: &str) -> Option<(i64, i64)> {
  let panes: Vec<Pane> = panes
    .lines()
    .filter_map(|line| {
      let mut fields = line.split_whitespace();
      Some(Pane {
        left: fields.next()?.parse().ok()?,
        width: fields.next()?.parse().ok()?,
        active: fields.next()? == "1",
        column: fields.next().and_then(|column| column.parse().ok()),
      })
    })
    .collect();

  let column = panes.iter().find(|pane| pane.active)?.column?;
  let spans: Vec<&Pane> = panes
    .iter()
    .filter(|pane| pane.column == Some(column))
    .collect();
  let left = spans.iter().map(|pane| pane.left).min()?;
  let right = spans.iter().map(|pane| pane.left + pane.width).max()?;
  Some((left, right - left))
}

struct Client {
  name: String,
  width: i64,
  offset: Option<i64>,
}

fn clients_on(window: &str) -> Vec<Client> {
  tmux::read(tmux::cmd(["list-clients", "-F", options::CLIENTS_FORMAT]))
    .lines()
    .filter_map(|line| {
      let fields: Vec<&str> = line.split('|').collect();
      let [name, width, offset, window_id] = fields.as_slice() else {
        return None;
      };
      if *window_id != window {
        return None;
      }
      Some(Client {
        name: name.to_string(),
        width: width.parse().ok()?,
        offset: if offset.is_empty() {
          None
        } else {
          Some(offset.parse().ok()?)
        },
      })
    })
    .collect()
}

struct Scroll {
  name: String,
  start: i64,
  want: i64,
  current: i64,
}

fn push_offset(commands: &mut Vec<Vec<OsString>>, client: &str, offset: i64) {
  commands.push(tmux::cmd(["refresh-client", "-t", client, "-L", "100000"]));
  if offset > 0 {
    let offset = offset.to_string();
    commands.push(tmux::cmd(["refresh-client", "-t", client, "-R", &offset]));
  }
}

fn push_delta(commands: &mut Vec<Vec<OsString>>, client: &str, delta: i64) {
  if delta == 0 {
    return;
  }
  let (direction, amount) = if delta > 0 {
    ("-R", delta)
  } else {
    ("-L", -delta)
  };
  let amount = amount.to_string();
  commands.push(tmux::cmd([
    "refresh-client",
    "-t",
    client,
    direction,
    &amount,
  ]));
}

fn ease_out_cubic(progress: f64) -> f64 {
  1.0 - (1.0 - progress).powi(3)
}

fn animated_offset(start: i64, want: i64, frame: i64, frames: i64) -> i64 {
  if frame <= 0 {
    return start;
  }
  if frame >= frames {
    return want;
  }
  let progress = frame as f64 / frames as f64;
  let value = (start as f64 + (want - start) as f64 * ease_out_cubic(progress)).round() as i64;
  if want >= start {
    value.clamp(start, want)
  } else {
    value.clamp(want, start)
  }
}

/// Sleep up to `milliseconds` while polling the cancel flag.
fn sleep_cancellable(milliseconds: u64, lock: Option<&session::Lock>) -> bool {
  let deadline = Instant::now() + Duration::from_millis(milliseconds);
  loop {
    if lock.is_some_and(|lock| lock.cancelled()) {
      return false;
    }
    let now = Instant::now();
    if now >= deadline {
      return true;
    }
    let remaining = deadline.saturating_duration_since(now);
    std::thread::sleep(remaining.min(Duration::from_millis(CANCEL_POLL_MS)));
  }
}

fn write_viewport(window: &str, offset: Option<i64>) {
  let value = offset.map(|offset| offset.to_string()).unwrap_or_default();
  tmux::run(tmux::set_window(window, options::VIEWPORT_X, value));
}

fn store_viewport_with_fallback(window: &str, fallback: Option<i64>) {
  if let Some(client) = clients_on(window).into_iter().next() {
    write_viewport(window, client.offset);
  } else if let Some(offset) = fallback {
    write_viewport(window, Some(offset));
  }
}

/// Scroll every client showing this window, then refresh the status layout.
pub fn focus(window: &str, lock: Option<&session::Lock>) {
  status::update(window);
  let fallback = smooth_scroll(window, lock);
  store_viewport_with_fallback(window, fallback);
}

/// Scroll clients to the active column; see docs/architect-overview.md §4.3.
pub fn scroll(window: &str) {
  let Some((left, width)) = active_span(window) else {
    return;
  };

  let mut commands = Vec::new();
  for client in clients_on(window) {
    let Some(offset) = client.offset else {
      continue;
    };
    let want = desired_offset(left, width, offset, client.width);
    push_offset(&mut commands, &client.name, want);
  }
  tmux::chain(commands);
}

fn smooth_duration() -> u64 {
  let value = tmux::read(tmux::cmd(["show", "-gqv", options::SMOOTH]));
  let millis = value
    .trim()
    .parse::<i64>()
    .unwrap_or(options::DEFAULT_SMOOTH_MS);
  if millis <= 0 { 0 } else { millis as u64 }
}

fn smooth_scroll(window: &str, lock: Option<&session::Lock>) -> Option<i64> {
  let Some((left, width)) = active_span(window) else {
    return None;
  };
  let scrolls: Vec<Scroll> = clients_on(window)
    .into_iter()
    .filter_map(|client| {
      let offset = client.offset?;
      let want = desired_offset(left, width, offset, client.width);
      Some(Scroll {
        name: client.name,
        start: offset,
        want,
        current: offset,
      })
    })
    .collect();

  if scrolls.is_empty() {
    return None;
  }
  let duration = smooth_duration();
  if duration == 0 || scrolls.iter().all(|scroll| scroll.start == scroll.want) {
    let mut commands = Vec::new();
    for scroll in &scrolls {
      push_offset(&mut commands, &scroll.name, scroll.want);
    }
    tmux::chain(commands);
    return scrolls.first().map(|scroll| scroll.want);
  }

  let mut immediate = Vec::new();
  let mut moving = Vec::new();
  for scroll in scrolls {
    if scroll.start == scroll.want {
      push_offset(&mut immediate, &scroll.name, scroll.want);
    } else {
      moving.push(scroll);
    }
  }
  if !immediate.is_empty() {
    tmux::chain(immediate);
  }

  let frame_ms = (duration / SMOOTH_FRAMES as u64).max(1);
  for frame in 1..=SMOOTH_FRAMES {
    if lock.is_some_and(|lock| lock.cancelled()) {
      break;
    }
    let mut commands = Vec::new();
    for scroll in &mut moving {
      let next = animated_offset(scroll.start, scroll.want, frame, SMOOTH_FRAMES);
      let delta = next - scroll.current;
      if delta != 0 {
        push_delta(&mut commands, &scroll.name, delta);
        scroll.current = next;
      }
    }
    if !commands.is_empty() {
      tmux::chain(commands);
    }
    if moving.iter().all(|scroll| scroll.current == scroll.want) {
      break;
    }
    if frame < SMOOTH_FRAMES && !sleep_cancellable(frame_ms, lock) {
      break;
    }
  }

  moving.first().map(|scroll| scroll.current)
}

/// Store the actual viewport x of a window for restoring on window switches.
pub fn store_viewport(window: &str) {
  store_viewport_with_fallback(window, None);
}

/// Restore clients showing this window to the saved viewport x.
pub fn restore_viewport(window: &str) {
  if tmux::display("#{window_zoomed_flag}", Some(window)) == "1" {
    return;
  }
  let saved = tmux::display(&format!("#{{{}}}", options::VIEWPORT_X), Some(window));
  let Ok(offset) = saved.trim().parse::<i64>() else {
    return;
  };
  let mut commands = Vec::new();
  for client in clients_on(window) {
    push_offset(&mut commands, &client.name, offset);
  }
  tmux::chain(commands);
}

/// The smallest offset that shows the whole column, given the current one.
fn desired_offset(left: i64, width: i64, offset: i64, client_width: i64) -> i64 {
  let mut want = offset;
  if left + width > want + client_width {
    want = left + width - client_width;
  }
  if left < want {
    want = left;
  }
  want
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn moving_left_aligns_the_column_start() {
    assert_eq!(desired_offset(221, 73, 245, 147), 221);
  }

  #[test]
  fn moving_right_aligns_the_column_end() {
    assert_eq!(desired_offset(295, 97, 0, 147), 245);
  }

  #[test]
  fn leftmost_column_goes_to_zero() {
    assert_eq!(desired_offset(0, 48, 245, 147), 0);
  }

  #[test]
  fn already_visible_column_does_not_move() {
    assert_eq!(desired_offset(221, 73, 147, 147), 147);
    assert_eq!(desired_offset(295, 97, 245, 147), 245);
  }

  #[test]
  fn easing_moves_out_without_overshoot() {
    assert_eq!(ease_out_cubic(0.0), 0.0);
    assert_eq!(ease_out_cubic(1.0), 1.0);
    assert!(ease_out_cubic(0.5) > 0.5);
  }

  #[test]
  fn animation_hits_both_endpoints() {
    assert_eq!(animated_offset(0, 100, 0, 10), 0);
    assert_eq!(animated_offset(0, 100, 10, 10), 100);
    assert_eq!(animated_offset(100, 0, 0, 10), 100);
    assert_eq!(animated_offset(100, 0, 10, 10), 0);
  }

  #[test]
  fn animation_is_monotonic_in_both_directions() {
    for (start, want) in [(0, 100), (100, 0), (57, 58)] {
      let mut previous = start;
      for frame in 1..=10 {
        let offset = animated_offset(start, want, frame, 10);
        if want >= start {
          assert!(offset >= previous && offset <= want);
        } else {
          assert!(offset <= previous && offset >= want);
        }
        previous = offset;
      }
      assert_eq!(previous, want);
    }
  }
}
