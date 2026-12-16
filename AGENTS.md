# AGENTS

- Build / install / test: [jjscript.sh](jjscript.sh), [tests/e2e.sh](tests/e2e.sh)

## Code conventions

Follow the `cli-tool` skill and its reference documents:
`~/.config/opencode/skills/cli-tool/references/{cli,clap,jjscript,comments}.md`.

- CLI uses clap derive in `src/cli.rs`; CLI output is in English.
- Helper scripts live in `jjscript.sh` and are run via `jj <command>`.
- POSIX only.
