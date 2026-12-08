# Khanlume

**Describe it. Khanlume builds it.**

Khanlume turns a plain-language request into a complete, working project: a custom chatbot, a RAG
or MCP chatbot, a desktop app, an AI agent or a website. It plans the project with you, drafts a
full overview before anything is written, offers four design directions, then builds, tests,
reviews the security and previews the result.

## What it does

- **Chatbots** - custom assistants with a chosen model, persona and guardrails.
- **RAG and MCP chatbots** - document ingestion, chunking, embeddings, a vector store, retrieval
  with citations and an evaluation set; or a working MCP server with tool schemas and a chat client
  that uses it.
- **Desktop apps** - a project that builds and runs, with a packaging script.
- **AI agents** - tools, memory, step limits and human-approval gates.
- **Websites** - pages, styling and content from your description.

Every generated project includes a README, `.env.example` with no real secrets, tests, a run
script, a Dockerfile where it makes sense and a security report.

## Multi-provider key pool

Save several API keys per provider and drag them into priority order. Keys live in the OS keychain.
If one key is rate-limited, out of quota, failing or times out, Khanlume cools it down and continues
the same request on the next key, then the next provider, without losing messages or repeating a
finished tool call. A small toast and a status panel show the switch, soon as the preferred key
recovers it is used again.

Providers: OpenCode, OmniRoute, FreeLLMAPI, OpenRouter, Groq, Together, DeepSeek, Mistral, Gemini,
local Ollama / LM Studio and any custom OpenAI-compatible URL.

## The old inspection flow

The evidence-backed "how does this software work?" tools and the optional clone/rebuild flow remain
under **Advanced**. They are no longer the home screen.

## Status

Work in progress. Khanlume is derived from Craft Anything, which is licensed MIT OR Apache-2.0;
the original notices are kept in `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` and `ATTRIBUTION.md`.
Third-party fonts and icons keep their own licences.

## Build

```sh
cargo build --release
cargo run -p khanlume        # desktop app
cargo run -p khanlume-cli -- --help
cargo test
```

## License

MIT OR Apache-2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE`.
