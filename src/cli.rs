use crate::commands::Direction;
use crate::pane::Move;
use clap::{Args, Parser, Subcommand};

/// Niri-style horizontal scrolling for tmux.
#[derive(Debug, Parser)]
#[command(
  name = "tmux-scroll",
  bin_name = "tmux-scroll",
  version,
  about = "Niri-style horizontal scrolling for tmux",
  disable_help_subcommand = true
)]
pub struct Cli {
  #[command(subcommand)]
  pub command: Command,
}

/// Commands accepted by tmux-scroll.
#[derive(Debug, Subcommand)]
pub enum Command {
  /// Open a new column to the right of the active one
  Split,
  /// Cycle the active column width through the presets
  Cycle {
    /// "+" widens and "-" narrows the active column
    #[arg(value_parser = parse_cycle_direction, allow_hyphen_values = true)]
    direction: Direction,
  },
  /// Move focus to the neighbouring pane without wrapping
  MoveFocus(MoveArgs),
  /// Swap the active pane with its neighbour without wrapping
  SwapPane(MoveArgs),
  /// Resize a window to match its columns
  Fit {
    /// Tmux window id
    window_id: String,
  },
  /// Scroll clients so the active column is visible
  Focus {
    /// Tmux window id
    window_id: String,
  },
  /// Update the status bar layout options
  Status {
    /// Tmux window id
    window_id: String,
  },
  /// Restore the saved viewport offset of a window
  Restore {
    /// Tmux window id
    window_id: String,
  },
  /// Install tmux hooks and the binary path
  Config,
}

/// One direction flag for move-focus and swap-pane.
#[derive(Debug, Args)]
#[group(required = true, multiple = false)]
pub struct MoveArgs {
  /// Move left
  #[arg(short = 'L')]
  left: bool,
  /// Move right
  #[arg(short = 'R')]
  right: bool,
  /// Move up
  #[arg(short = 'U')]
  up: bool,
  /// Move down
  #[arg(short = 'D')]
  down: bool,
}

impl MoveArgs {
  pub fn direction(&self) -> Move {
    if self.left {
      Move::Left
    } else if self.right {
      Move::Right
    } else if self.up {
      Move::Up
    } else {
      Move::Down
    }
  }
}

fn parse_cycle_direction(value: &str) -> Result<Direction, String> {
  match value {
    "+" => Ok(Direction::Widen),
    "-" => Ok(Direction::Narrow),
    _ => Err("expected '+' or '-'".to_string()),
  }
}

pub fn parse() -> Cli {
  Cli::parse()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_cycle_directions() {
    let cli = Cli::try_parse_from(["tmux-scroll", "cycle", "+"]).unwrap();
    assert!(matches!(
      cli.command,
      Command::Cycle {
        direction: Direction::Widen
      }
    ));
    let cli = Cli::try_parse_from(["tmux-scroll", "cycle", "-"]).unwrap();
    assert!(matches!(
      cli.command,
      Command::Cycle {
        direction: Direction::Narrow
      }
    ));
    assert!(Cli::try_parse_from(["tmux-scroll", "cycle", "x"]).is_err());
    assert!(Cli::try_parse_from(["tmux-scroll", "cycle"]).is_err());
  }

  #[test]
  fn parses_direction_flags() {
    for (flag, expected) in [
      ("-L", Move::Left),
      ("-R", Move::Right),
      ("-U", Move::Up),
      ("-D", Move::Down),
    ] {
      let cli = Cli::try_parse_from(["tmux-scroll", "move-focus", flag]).unwrap();
      let Command::MoveFocus(args) = cli.command else {
        panic!("expected move-focus");
      };
      assert_eq!(args.direction(), expected);
    }
    assert!(Cli::try_parse_from(["tmux-scroll", "swap-pane", "-X"]).is_err());
    assert!(Cli::try_parse_from(["tmux-scroll", "swap-pane"]).is_err());
    assert!(Cli::try_parse_from(["tmux-scroll", "move-focus", "-L", "-R"]).is_err());
  }

  #[test]
  fn parses_window_commands() {
    let cli = Cli::try_parse_from(["tmux-scroll", "fit", "@1"]).unwrap();
    assert!(matches!(cli.command, Command::Fit { window_id } if window_id == "@1"));
    let cli = Cli::try_parse_from(["tmux-scroll", "restore", "@2"]).unwrap();
    assert!(matches!(cli.command, Command::Restore { window_id } if window_id == "@2"));
    assert!(Cli::try_parse_from(["tmux-scroll", "fit"]).is_err());
    assert!(Cli::try_parse_from(["tmux-scroll", "nonsense"]).is_err());
    assert!(Cli::try_parse_from(["tmux-scroll", "config", "extra"]).is_err());
  }
}
