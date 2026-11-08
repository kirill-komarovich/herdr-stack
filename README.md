# herdr-stack

A [Herdr](https://herdr.dev) plugin that runs a project's dev stack in the background: its docker
compose services and the dev servers you would otherwise keep open in terminal tabs. One daemon owns
them all. You drive it from a popup TUI, and agents drive it from a JSON CLI.

It works with herdr 0.9 (Herdr TUI) and with Herdr 2's core, `hc`. One daemon serves both, so a stack
started under one shows under the other.

## Install

```sh
herdr plugin install kirill-komarovich/herdr-stack --ref v0.0.1
```

The install downloads the release binary for your platform (macOS or Linux, arm64 or x86_64). If there
is no release for the checked-out version, it builds from source with `cargo` instead.

Requires Herdr 0.8.0 or later. Docker units need `docker compose`, and `lsof` reports listening
ports.

A local unit runs in your own shell, the one Herdr's `default_shell` names (else `$SHELL`), started
in the unit's directory as a login shell on a fresh `PATH`, the way a new terminal starts. The shell
loads your config and runs its prompt hooks once, then becomes the unit. So whatever mise, direnv or
any other prompt hook exports in that directory reaches the unit, and a restart picks up what they
export now. Hooks are found in fish, zsh and bash; any other shell runs the unit without them. A
login bash reads `.bash_profile`, so hooks set up in `.bashrc` need it to source that. direnv still
wants `direnv allow` after an `.envrc` changes.

The popup and agents call `herdr-stack` by name, so put the installed binary on your `PATH`. It is
`target/release/herdr-stack` inside the plugin checkout. Then bind the popup in Herdr's `config.toml`:

```toml
[[keys.command]]
key = "prefix+d"
type = "popup"
command = "herdr-stack"
width = "90%"
height = "80%"
```

### Herdr 2 (hc)

hc has no plugin manager. Put the release binary for your platform on your `PATH`:

```sh
version=0.0.6 target=aarch64-apple-darwin   # or x86_64-apple-darwin, {x86_64,aarch64}-unknown-linux-musl
curl -fsSL "https://github.com/kirill-komarovich/herdr-stack/releases/download/v$version/herdr-stack-$target.tar.gz" \
  | tar -xz -C ~/.local/bin herdr-stack
```

To update, fetch the newer version the same way. A daemon already running keeps its build until it
has run no unit for a minute.

Run `herdr-stack` in a terminal of the space you are working in. It finds the project from its own
directory, else from the directories of the other terminals in its space (their `herdr.space`
label). `O` opens a unit's log, or the terminal of a running `tty` unit, as a new hc terminal labelled
into that space, so the window shows it as a new tab. `g` starts the agent in a shell in the TUI's
own tab. When the TUI's terminal is in no space, `O` says the terminal's address instead, for
`hc attach`.

A unit runs in herdr's `default_shell` when herdr has one, else the first word of hc's `shell`
(`~/.config/herdr-core/config.toml`), else `$SHELL`.

The TUI tells the two apart by its environment: an hc terminal carries `HC_TERMINAL_ID` and
`HC_TERMINAL_SOCKET`, and a herdr popup `HERDR_ACTIVE_PANE_CWD`. When something left both set, name
one with `HERDR_STACK_HOST=herdr` or `HERDR_STACK_HOST=hc`.

## Configure a project

Put a `.herdr-stack.toml` at the project root:

```toml
[local.rails]
cmd = ["bundle", "exec", "rails", "s"]
tty = true

[local.vite]
cmd = ["bin/vite", "dev"]

[docker]
names = ["db", "redis"]
one_shot = ["migrate"]
hidden = ["web"]

[includes.api]
path = "~/projects/api"
```

- `[local.<name>]` is a process herdr-stack spawns itself. `cmd` is an argv array; `cwd`, `env` and
  `tty` are optional. Set `tty = true` to type into the unit from its attach pane.
- `[docker]` lists compose service names: `names` can be started, `one_shot` run and exit, and
  `hidden` are never shown.
- `[docker.notes]` adds free text to a service's row.
- `[includes.<name>]` pulls in another repo's manifest, one level deep.
- `[env]` is merged under every unit's own `env`.

Ports never go in the manifest. herdr-stack reports the ports a unit is actually listening on.

## CLI

```sh
herdr-stack                                  # the popup TUI
herdr-stack status [--project <dir>]
herdr-stack start|stop|restart [--project <dir>] <unit>...
```

`status` and the verbs print JSON on stdout. Without `--project`, they use the nearest
`.herdr-stack.toml` at or above the working directory.

## Agent skills

The binary carries two skills for coding agents. `herdr-stack` teaches an agent the CLI above.
`herdr-stack-manifest` writes a project's `.herdr-stack.toml`, and the popup's empty state runs it as
`/herdr-stack-manifest`, so install it for that to work. Write them wherever your agent reads skills,
and again after updating:

```sh
dir=~/.claude/skills
mkdir -p "$dir/herdr-stack" "$dir/herdr-stack-manifest"
herdr-stack --skill >"$dir/herdr-stack/SKILL.md"
herdr-stack --skill manifest >"$dir/herdr-stack-manifest/SKILL.md"
```

## Development

```sh
cargo build --release
herdr plugin link .
```

A linked plugin runs your working tree's `target/release/herdr-stack`, so rebuilding is enough.

`cargo test` runs everything except the tests that need a container: herdr servers of their own,
and fish, zsh and bash running real mise and direnv hooks. Those sit behind the `container-tests`
feature and run only inside Docker. CI requires them against the oldest supported Herdr and the
latest:

```sh
tests/container/run.sh 0.8.0 0.9.3
```

The hc tests start a core of their own under `/tmp` (their own `HC_SESSION`, state, config and
`HOME`), with the installed `~/.local/bin/hc` or `HC_BIN`:

```sh
cargo test --features hc-tests --test hc
```

To release, set the same version in `Cargo.toml` and `herdr-plugin.toml`, then push a matching `v*` tag.
CI builds the binaries and publishes them to a GitHub release.

## License

[MIT](LICENSE)
