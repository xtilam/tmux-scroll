//! Install tmux hooks and record the binary path for key bindings.

use crate::tmux;
use std::ffi::OsString;

/// tmux below 3.8 can spin the server at 100% CPU for a window wider than the terminal.
const REQUIRED: (u32, u32) = (3, 8);

pub fn config() {
  let version = tmux::read(["-V"]);
  let Some((major, minor)) = parse_version(&version) else {
    tmux::run(tmux::cmd([
      "display-message",
      "scroll: cannot determine the tmux version; hooks not set",
    ]));
    return;
  };
  if (major, minor) < REQUIRED {
    let message = format!("scroll: tmux >= 3.8 required (found {major}.{minor}); hooks not set");
    tmux::run(tmux::cmd(["display-message", message.as_str()]));
    return;
  }

  let Ok(executable) = std::env::current_exe() else {
    return;
  };
  let executable = executable.display().to_string();

  tmux::chain(hooks(&executable));
}

/// Parse major/minor from `tmux -V`, cutting at the first non-version token.
fn parse_version(input: &str) -> Option<(u32, u32)> {
  let start = input.find(|character: char| character.is_ascii_digit())?;
  let version: String = input[start..]
    .chars()
    .take_while(|character| character.is_ascii_digit() || *character == '.')
    .collect();
  let mut fields = version.split('.');
  let major = fields.next()?.parse().ok()?;
  let minor = fields.next().unwrap_or("0").parse().ok()?;
  Some((major, minor))
}

fn hooks(executable: &str) -> Vec<Vec<OsString>> {
  let focus = format!("run-shell '{executable} focus #{{window_id}}'");
  let restore = format!("run-shell '{executable} restore #{{window_id}}'");
  let fit = format!("run-shell '{executable} fit #{{window_id}}'");
  let status = format!("run-shell '{executable} status #{{window_id}}'");
  let exited = format!("run-shell 'sleep 0.02; {executable} fit #{{window_id}}'");

  let mut commands = vec![tmux::cmd(["set-option", "-g", "@scroll_bin", executable])];
  commands.push(set_hook("-g", "window-pane-changed", &focus));
  commands.push(set_hook("-g", "session-window-changed", &restore));
  for name in [
    "client-resized",
    "after-kill-pane",
    "window-zoomed",
    "window-unzoomed",
  ] {
    commands.push(set_hook("-g", name, &fit));
  }
  commands.push(set_hook("-g", "window-layout-changed", &status));
  commands.push(set_hook("-gw", "pane-exited", &exited));
  commands
}

/// Use the `[tmux-scrollable]` hook key so re-running config replaces hooks.
fn set_hook(scope: &str, name: &str, command: &str) -> Vec<OsString> {
  let key = format!("{name}[tmux-scrollable]");
  tmux::cmd(["set-hook", scope, &key, command])
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_tmux_versions() {
    assert_eq!(parse_version("tmux 3.8"), Some((3, 8)));
    assert_eq!(parse_version("tmux next-3.9"), Some((3, 9)));
    assert_eq!(parse_version("tmux 3.7c"), Some((3, 7)));
    assert_eq!(parse_version("tmux 3.8-rc3"), Some((3, 8)));
    assert_eq!(parse_version("tmux 4.0"), Some((4, 0)));
    assert_eq!(parse_version("tmux 3"), Some((3, 0)));
    assert_eq!(parse_version("tmux master"), None);
    assert_eq!(parse_version(""), None);
  }

  #[test]
  fn hooks_target_the_binary_and_are_keyed() {
    let commands = hooks("/opt/scroll");
    let text: Vec<String> = commands
      .iter()
      .map(|command| {
        command
          .iter()
          .map(|argument| argument.to_string_lossy())
          .collect::<Vec<_>>()
          .join(" ")
      })
      .collect();

    assert_eq!(text.len(), 9);
    assert!(
      text
        .iter()
        .any(|line| line.contains("@scroll_bin /opt/scroll"))
    );
    assert!(text.iter().any(|line| {
      line.contains("window-pane-changed[tmux-scrollable]")
        && line.contains("run-shell '/opt/scroll focus #{window_id}'")
    }));
    assert!(text.iter().any(|line| {
      line.contains("session-window-changed[tmux-scrollable]")
        && line.contains("run-shell '/opt/scroll restore #{window_id}'")
    }));
    assert!(text.iter().any(|line| {
      line.contains("window-layout-changed[tmux-scrollable]")
        && line.contains("run-shell '/opt/scroll status #{window_id}'")
    }));
    assert!(text.iter().any(|line| {
      line.contains("pane-exited[tmux-scrollable]")
        && line.contains("run-shell 'sleep 0.02; /opt/scroll fit #{window_id}'")
    }));
  }
}
