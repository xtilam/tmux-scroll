//! Render the active pane's horizontal span as a 10-cell status bar.

use crate::{options, tmux};

const CELLS: i64 = 10;
const STEPS: i64 = CELLS * 8;
const GLYPHS: [&str; 8] = ["▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rendered {
  pub bar: String,
  pub start: i64,
  pub end: i64,
}

fn step(value: i64, total: i64) -> i64 {
  (value as f64 * STEPS as f64 / total as f64).round() as i64
}

fn percent(value: i64, total: i64) -> i64 {
  (value as f64 * 100.0 / total as f64).round() as i64
}

/// Render the bar from the active pane's horizontal span and the window width.
pub fn render(left: i64, width: i64, total: i64) -> Rendered {
  if total <= 0 {
    return Rendered::default();
  }
  let start = step(left, total).clamp(0, STEPS - 1);
  let mut end = step(left + width, total).clamp(0, STEPS);
  if end <= start {
    end = start + 1;
  }

  let mut bar = String::new();
  let mut reversed = false;
  let mut cell = 0;
  while cell < CELLS {
    let a = cell * 8;
    let b = a + 8;
    if start >= b || end <= a {
      if reversed {
        bar.push_str("#[noreverse]");
        reversed = false;
      }
      let mut count = 0;
      while cell < CELLS {
        let a = cell * 8;
        let b = a + 8;
        if start >= b || end <= a {
          count += 1;
          cell += 1;
        } else {
          break;
        }
      }
      bar.push_str(&" ".repeat(count));
    } else if start <= a && end >= b {
      if !reversed {
        bar.push_str("#[reverse]");
        reversed = true;
      }
      let mut count = 0;
      while cell < CELLS {
        let a = cell * 8;
        let b = a + 8;
        if start <= a && end >= b {
          count += 1;
          cell += 1;
        } else {
          break;
        }
      }
      bar.push_str(&" ".repeat(count));
    } else if start > a && end < b {
      if !reversed {
        bar.push_str("#[reverse]");
        reversed = true;
      }
      bar.push(' ');
      cell += 1;
    } else if start > a {
      if !reversed {
        bar.push_str("#[reverse]");
        reversed = true;
      }
      bar.push_str(GLYPHS[(start - a) as usize - 1]);
      cell += 1;
    } else {
      if reversed {
        bar.push_str("#[noreverse]");
        reversed = false;
      }
      bar.push_str(GLYPHS[(end - a) as usize - 1]);
      cell += 1;
    }
  }
  if reversed {
    bar.push_str("#[noreverse]");
  }

  Rendered {
    bar,
    start: percent(left, total),
    end: percent(left + width, total),
  }
}

/// Write the three window options `status-left` reads.
pub fn write(window: &str, rendered: &Rendered) {
  tmux::chain([
    tmux::set_window(window, options::LAYOUT_BAR, &rendered.bar),
    tmux::set_window(window, options::LAYOUT_PER1, rendered.start),
    tmux::set_window(window, options::LAYOUT_PER2, rendered.end),
  ]);
}

/// Update the status options from the current window layout, without resizing or focusing.
pub fn update(window: &str) {
  if tmux::display("#{window_zoomed_flag}", Some(window)) == "1" {
    return;
  }
  let panes = tmux::read(tmux::cmd([
    "list-panes",
    "-t",
    window,
    "-F",
    options::STATUS_PANES_FORMAT,
  ]));
  let mut rendered = Rendered::default();
  for line in panes.lines() {
    let fields: Vec<&str> = line.split('|').collect();
    let [left, width, active, total] = fields.as_slice() else {
      continue;
    };
    if *active != "1" {
      continue;
    }
    let (Ok(left), Ok(width), Ok(total)) = (
      left.parse::<i64>(),
      width.parse::<i64>(),
      total.parse::<i64>(),
    ) else {
      continue;
    };
    rendered = render(left, width, total);
    break;
  }
  write(window, &rendered);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn full_span_is_all_reverse() {
    assert_eq!(
      render(0, 100, 100),
      Rendered {
        bar: "#[reverse]          #[noreverse]".to_string(),
        start: 0,
        end: 100,
      }
    );
  }

  #[test]
  fn half_span_splits_five_cells() {
    assert_eq!(
      render(0, 50, 100),
      Rendered {
        bar: "#[reverse]     #[noreverse]     ".to_string(),
        start: 0,
        end: 50,
      }
    );
  }

  #[test]
  fn draws_sub_cell_boundaries() {
    assert_eq!(
      render(45, 20, 100),
      Rendered {
        bar: "    #[reverse]▌ #[noreverse]▌   ".to_string(),
        start: 45,
        end: 65,
      }
    );
  }

  #[test]
  fn span_inside_one_cell_is_full_active() {
    assert_eq!(
      render(44, 1, 100),
      Rendered {
        bar: "    #[reverse] #[noreverse]     ".to_string(),
        start: 44,
        end: 45,
      }
    );
  }

  #[test]
  fn tiny_span_keeps_one_eighth() {
    assert_eq!(
      render(0, 1, 1000),
      Rendered {
        bar: "▏         ".to_string(),
        start: 0,
        end: 0,
      }
    );
  }

  #[test]
  fn empty_total_renders_nothing() {
    assert_eq!(render(0, 10, 0), Rendered::default());
  }
}
