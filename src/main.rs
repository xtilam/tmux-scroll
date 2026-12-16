//! tmux-scrollable: niri-style scrollable horizontal tiling for tmux.

use scroll::{cli, commands, config, fit, focus, pane, session, status};
use std::process::ExitCode;

fn main() -> ExitCode {
  let cli = cli::parse();
  let controllable = !matches!(
    &cli.command,
    cli::Command::Status { .. } | cli::Command::Config
  );
  let lock = if controllable {
    session::lock_controllable()
  } else {
    session::lock()
  };

  match cli.command {
    cli::Command::Split => commands::split(),
    cli::Command::Cycle { direction } => commands::cycle(direction),
    cli::Command::MoveFocus(args) => pane::move_focus(args.direction()),
    cli::Command::SwapPane(args) => pane::swap_pane(args.direction()),
    cli::Command::Fit { window_id } => fit::fit(&window_id, None, false),
    cli::Command::Focus { window_id } => focus::focus(&window_id, lock.as_ref()),
    cli::Command::Status { window_id } => status::update(&window_id),
    cli::Command::Restore { window_id } => focus::restore_viewport(&window_id),
    cli::Command::Config => config::config(),
  }

  ExitCode::SUCCESS
}
