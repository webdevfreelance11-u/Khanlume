# Agent notes

All project rules are in [AGENTS.md](AGENTS.md). Read that file first.

Key points for coding agents:

- Work in phases and keep `cargo check` / `cargo test` green.
- Never log or commit secrets; keys stay in the OS keychain.
- Ask before running commands that change the computer or a project.
- Clean room only: no copied code, assets or wording.
- Do not add `allow` attributes; fix the lint.
- Report partial or placeholder behaviour honestly.
