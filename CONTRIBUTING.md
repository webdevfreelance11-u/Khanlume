# Contributing

Thanks for helping. The rules every change follows (people and AI agents alike) are in
[AGENTS.md](AGENTS.md).

- **One change per pull request**, on a branch named `feature/`, `bugfix/`, `docs/`, `test/`,
  `refactor/` or `chore/` plus a short slug (`feature/key-pool-priority`). Keep the title plain
  English: what changed for the person using it.
- **Where things go:** [docs/extending.md](docs/extending.md) (tools, target kinds, checks, coding
  agents, engines, plugins).
- **Never crash, safe Rust only, every external program through `khanlume_platform::process`,
  no secrets or personal data anywhere.** Everything is our own work: no code, names or wording
  copied from other projects.

Before you ask for review:

```sh
cargo xtask fmt
cargo test -p <crates you touched>
cargo clippy -p <crates> --all-targets -- -D warnings
cargo xtask layers
cargo xtask secrets
```

A change people already using the app will notice (a default, a limit) adds a short note in
[docs/changes/](docs/changes/README.md) saying what changed, why and how to change it back.

Enable the secret-scan hook once per clone: `git config core.hooksPath .githooks`.

Code is dual-licensed under MIT or Apache-2.0 ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)); by contributing you agree your work is licensed the same way.
Khanlume is derived from Craft Anything; keep its notices intact.
