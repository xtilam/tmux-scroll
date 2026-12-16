//! Helpers around the tmux binary built on duct.

use duct::cmd as duct;
use std::ffi::OsString;

/// Build a tmux argv from any OsString-convertible items.
pub fn cmd<I, S>(args: I) -> Vec<OsString>
where
  I: IntoIterator<Item = S>,
  S: Into<OsString>,
{
  args.into_iter().map(Into::into).collect()
}

/// Run one tmux command and capture stdout, ignoring failures.
pub fn read<C>(command: C) -> String
where
  C: IntoIterator,
  C::Item: Into<OsString>,
{
  match duct("tmux", command)
    .stdout_capture()
    .stderr_capture()
    .unchecked()
    .run()
  {
    Ok(output) => String::from_utf8_lossy(&output.stdout).into_owned(),
    Err(_) => String::new(),
  }
}

/// Run one tmux command, ignoring output and failures.
pub fn run<C>(command: C)
where
  C: IntoIterator,
  C::Item: Into<OsString>,
{
  let _ = duct("tmux", command).stderr_capture().unchecked().run();
}

/// Run several tmux commands in one invocation (`tmux a \; b \; c`).
pub fn chain<C, A>(commands: C)
where
  C: IntoIterator<Item = A>,
  A: IntoIterator,
  A::Item: Into<OsString>,
{
  let mut argv = Vec::new();
  for (index, command) in commands.into_iter().enumerate() {
    if index > 0 {
      argv.push(";".into());
    }
    argv.extend(command.into_iter().map(Into::into));
  }
  if !argv.is_empty() {
    run(argv);
  }
}

/// `tmux display -p [-t target] FORMAT`, with trailing newlines stripped.
pub fn display(format: &str, target: Option<&str>) -> String {
  let output = match target {
    Some(target) => read(["display", "-p", "-t", target, format]),
    None => read(["display", "-p", format]),
  };
  output.trim_end_matches(['\n', '\r']).to_string()
}

pub fn set_pane(pane: &str, option: &str, value: impl ToString) -> Vec<OsString> {
  let mut command = cmd(["set", "-p", "-t", pane, option]);
  command.push(value.to_string().into());
  command
}

pub fn set_window(window: &str, option: &str, value: impl ToString) -> Vec<OsString> {
  let mut command = cmd(["set", "-w", "-t", window, option]);
  command.push(value.to_string().into());
  command
}

pub fn resize_window(window: &str, width: i64, height: i64) -> Vec<OsString> {
  let (width, height) = (width.to_string(), height.to_string());
  cmd(["resize-window", "-t", window, "-x", &width, "-y", &height])
}

pub fn resize_pane_zoom(window: &str) -> Vec<OsString> {
  cmd(["resize-pane", "-Z", "-t", window])
}
