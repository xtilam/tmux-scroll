//! Serialisation and the window's column cache (`@scrollable_w` / `@scrollable_col`).

use crate::{
  layout::{self, Column},
  options, tmux,
};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

/// Global exclusive lock serialising tmux mutations from concurrent hooks.
pub struct Lock {
  _file: File,
  sequence: Option<u64>,
  sequence_path: PathBuf,
}

impl Lock {
  /// True when a newer controllable request has superseded this one.
  pub fn cancelled(&self) -> bool {
    let Some(sequence) = self.sequence else {
      return false;
    };
    read_sequence(&self.sequence_path) != Some(sequence)
  }
}

fn lock_dir() -> PathBuf {
  std::env::var("TMUX_TMPDIR")
    .ok()
    .filter(|dir| !dir.is_empty())
    .map(PathBuf::from)
    .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn read_sequence(path: &Path) -> Option<u64> {
  std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn next_sequence(dir: &Path) -> Option<u64> {
  let guard = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .truncate(false)
    .open(dir.join("tmux-scrollable.seq.lock"))
    .ok()?;
  guard.lock().ok()?;
  let path = dir.join("tmux-scrollable.seq");
  let next = read_sequence(&path).unwrap_or(0).wrapping_add(1);
  std::fs::write(&path, next.to_string()).ok()?;
  Some(next)
}

fn acquire(controllable: bool) -> Option<Lock> {
  let dir = lock_dir();
  let file = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .truncate(false)
    .open(dir.join("tmux-scrollable.lock"))
    .ok()?;
  let sequence = if controllable {
    next_sequence(&dir)
  } else {
    None
  };
  file.lock().ok()?;
  Some(Lock {
    _file: file,
    sequence,
    sequence_path: dir.join("tmux-scrollable.seq"),
  })
}

pub fn lock() -> Option<Lock> {
  acquire(false)
}

pub fn lock_controllable() -> Option<Lock> {
  acquire(true)
}

/// Pane id -> `@scrollable_w` (empty string when unset).
pub fn widths(window: &str) -> HashMap<String, String> {
  tmux::read(tmux::cmd([
    "list-panes",
    "-t",
    window,
    "-F",
    options::WIDTHS_FORMAT,
  ]))
  .lines()
  .filter_map(|line| {
    let mut fields = line.split_whitespace();
    let id = fields.next()?.to_string();
    Some((id, fields.next().unwrap_or("").to_string()))
  })
  .collect()
}

/// A window the plugin has touched has `@scrollable_w` on at least one pane.
pub fn managed(window: &str) -> bool {
  widths(window).values().any(|width| !width.is_empty())
}

pub fn window_layout(window: &str) -> String {
  tmux::display(options::LAYOUT_FORMAT, Some(window))
}

pub fn columns(
  window: &str,
  default_width: Option<i64>,
  active: Option<&str>,
) -> Option<Vec<Column>> {
  layout::columns(
    &window_layout(window),
    &widths(window),
    default_width,
    active,
  )
}

/// Preset width of an unmanaged column, or None when no client is attached.
pub fn default_width() -> Option<i64> {
  let info = tmux::display(options::DEFAULT_WIDTH_FORMAT, None);
  let mut fields = info.split_whitespace();
  let client_width = fields.next()?.parse::<i64>().ok()?;
  let percent = fields
    .next()
    .and_then(|percent| percent.parse::<f64>().ok())
    .unwrap_or(options::DEFAULT_WIDTH_PERCENT);
  Some(layout::cells(percent, client_width))
}

/// A zoomed pane fills the terminal; the strip is restored by `fit` on `window-unzoomed`.
pub fn unzoom(window: &str) {
  if tmux::display("#{window_zoomed_flag}", Some(window)) == "1" {
    tmux::run(tmux::resize_pane_zoom(window));
  }
}

pub struct ActiveColumn {
  pub index: usize,
  pub width: i64,
  pub panes: Vec<String>,
  pub count: usize,
}

/// Column holding the active pane; records widths first on an unmanaged window.
pub fn active_column(window: &str, default_width: Option<i64>) -> Option<ActiveColumn> {
  let active = tmux::display("#{pane_id}", Some(window));
  let unmanaged = !managed(window);
  let columns = columns(window, default_width, Some(&active))?;

  if unmanaged {
    record_widths(&columns);
  }

  let index = columns
    .iter()
    .position(|column| column.panes.contains(&active))?;
  let column = &columns[index];
  Some(ActiveColumn {
    index,
    width: column.width,
    panes: column.panes.clone(),
    count: columns.len(),
  })
}

/// Write `@scrollable_w` and `@scrollable_col` for every pane in one tmux call.
pub fn record_widths(columns: &[Column]) {
  tmux::chain(columns.iter().enumerate().flat_map(|(index, column)| {
    column.panes.iter().flat_map(move |pane| {
      [
        tmux::set_pane(pane, options::WIDTH, column.width),
        tmux::set_pane(pane, options::COLUMN, index),
      ]
    })
  }));
}

/// Span of the active column from the layout tree, for windows with no cache.
pub fn active_span(window: &str, default_width: Option<i64>) -> Option<(i64, i64)> {
  let active = active_column(window, default_width)?;
  let spans: Vec<(i64, i64)> = tmux::read(tmux::cmd([
    "list-panes",
    "-t",
    window,
    "-F",
    options::SPAN_FORMAT,
  ]))
  .lines()
  .filter_map(|line| {
    let mut fields = line.split_whitespace();
    let id = fields.next()?;
    if !active.panes.iter().any(|pane| pane == id) {
      return None;
    }
    let left = fields.next()?.parse().ok()?;
    let width = fields.next()?.parse().ok()?;
    Some((left, width))
  })
  .collect();

  let left = spans.iter().map(|(left, _)| *left).min()?;
  let right = spans.iter().map(|(left, width)| left + width).max()?;
  Some((left, right - left))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sequence_tokens_detect_cancellation() {
    let dir = std::env::temp_dir().join(format!("tmux-scroll-seq-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let first = next_sequence(&dir).unwrap();
    let file = OpenOptions::new()
      .read(true)
      .write(true)
      .create(true)
      .truncate(false)
      .open(dir.join("lock"))
      .unwrap();
    let lock = Lock {
      _file: file,
      sequence: Some(first),
      sequence_path: dir.join("tmux-scrollable.seq"),
    };
    assert!(!lock.cancelled());
    let second = next_sequence(&dir).unwrap();
    assert_eq!(second, first + 1);
    assert!(lock.cancelled());
    let _ = std::fs::remove_dir_all(&dir);
  }
}
