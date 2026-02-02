# APEX: Nanobot Rust Port

## Task Decomposition

### Core Modules (Parallel Group 1)
1. **config** - Config loading, schema, validation
2. **providers** - LLM provider abstraction (OpenAI-compatible)
3. **tools** - Tool registry, web_search, web_fetch, file_ops, exec

### Agent Core (Parallel Group 2 - depends on Group 1)
4. **agent/context** - Message management, token counting
5. **agent/memory** - Session persistence, daily logs
6. **agent/loop** - Main agent loop, tool execution

### Integration (Sequential - depends on Group 2)
7. **skills** - SKILL.md loader, YAML frontmatter parser
8. **main** - CLI, entry point, wiring

## Worker Assignments

| Worker | Module | Files | Model |
|--------|--------|-------|-------|
| apex-1 | config | src/config/mod.rs, schema.rs, loader.rs | gpt-5.2-codex |
| apex-2 | providers | src/providers/mod.rs, openai.rs, types.rs | claude-sonnet-4-5 |
| apex-3 | tools | src/tools/mod.rs, registry.rs, web.rs, file.rs, exec.rs | gpt-5.2-codex |

## Architecture

```
nanobot/
├── Cargo.toml
├── src/
│   ├── main.rs              # CLI entry point
│   ├── lib.rs               # Library root
│   ├── config/
│   │   ├── mod.rs
│   │   ├── schema.rs        # Config structs
│   │   └── loader.rs        # Load from file/env
│   ├── providers/
│   │   ├── mod.rs
│   │   ├── types.rs         # LLMResponse, ToolCall, etc.
│   │   └── openai.rs        # OpenAI-compatible provider
│   ├── tools/
│   │   ├── mod.rs
│   │   ├── registry.rs      # Tool registration
│   │   ├── web.rs           # web_search, web_fetch
│   │   ├── file.rs          # read_file, write_file, edit_file
│   │   └── exec.rs          # Shell execution
│   ├── agent/
│   │   ├── mod.rs
│   │   ├── context.rs       # Context window management
│   │   ├── memory.rs        # Session memory
│   │   └── loop.rs          # Main agent loop
│   └── skills/
│       ├── mod.rs
│       └── loader.rs        # SKILL.md parser
└── workspace/               # Default workspace
    ├── AGENTS.md
    ├── SOUL.md
    └── memory/
```

## Key Design Decisions

1. **Async everywhere** - tokio for all I/O
2. **Streaming responses** - Don't buffer full pages
3. **Token budgeting** - Track tokens, enforce limits
4. **Tool trait** - Common interface for all tools
5. **Provider trait** - Swap LLM backends easily

## Status

- [ ] Worker 1: config module
- [ ] Worker 2: providers module  
- [ ] Worker 3: tools module
- [ ] Worker 4: agent/context
- [ ] Worker 5: agent/memory
- [ ] Worker 6: agent/loop
- [ ] Worker 7: skills loader
- [ ] Worker 8: main.rs integration
