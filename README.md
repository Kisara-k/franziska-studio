# franziska-studio

Windows-first, local-first desktop character: a context-aware agent with personality, presence and voice, extended by productivity, time, wellbeing and desktop utilities.

## Quick start

Prerequisites: Windows 10 or 11 with the WebView2 runtime, Rust (stable, MSVC toolchain) with the
Visual Studio C++ build tools, Node.js and pnpm.

```powershell
pnpm install
```

```powershell
pnpm app:dev
```

`pnpm app:dev` runs the application in the **dev** data profile, which is separate from your
personal data. `pnpm app:build` produces the packaged application (personal profile) under
`src-tauri/target/release/`.

No model is built in. In Franziska Studio, open **Models** and choose a provider and a model for
the presets her tasks run on: Claude (through the Claude Code program installed and signed in on
this computer), OpenRouter or Ollama. Voice and a 3D character are optional downloads, in **Voice**
and **Character Setup**. Your other applications that she may use are listed under
**Applications**.

## Documentation

Start at [docs/README.md](docs/README.md): specification, architecture, plan and current status,
development history. Development commands (lint, tests, verify) are in [AGENTS.md](AGENTS.md).
