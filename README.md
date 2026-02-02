# nanobot-rust

Lightweight autonomous AI agent in Rust. OpenAI-compatible provider abstraction works with OpenAI, ZAI, OpenRouter, and any OpenAI-compatible API.

## Features

- **Agent loop** with tool calling
- **Built-in tools**: read_file, write_file, edit_file, list_dir, exec, web_fetch, web_search
- **Workspace context**: Loads AGENTS.md and SOUL.md automatically
- **Configurable**: JSON config or environment variables

## Installation

```bash
cargo build --release
cp target/release/nanobot ~/.local/bin/
```

## Configuration

Copy `config.example.json` to `~/.nanobot/config.json` and add your API key:

```bash
mkdir -p ~/.nanobot
cp config.example.json ~/.nanobot/config.json
# Edit with your API key
```

Or use environment variables:
```bash
export NANOBOT_API_KEY="your-key"
export NANOBOT_API_BASE="https://api.openai.com/v1"
```

## Usage

```bash
# Single message
nanobot agent -m "What is 2+2?"

# Interactive REPL
nanobot repl

# Show config
nanobot config
```

## Project Structure

```
src/
├── config/      # Config schema + loader
├── providers/   # LLM provider abstraction (OpenAI-compatible)
├── tools/       # Tool registry + implementations
├── agent/       # Agent loop, context, memory
├── lib.rs       # Library exports
└── main.rs      # CLI entry point
```

## License

MIT
