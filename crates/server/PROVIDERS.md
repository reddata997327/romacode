# Providers

`romacode-server` supports 97 built-in providers in **one source file**:
`crates/server/src/provider.rs`. The old `src/provider/*.rs` and per-provider
`*.md` files are intentionally removed. `src/models.rs` similarly holds the
context-window catalog in one file. Local Ollama, LM Studio, and vLLM targets and
persistent custom providers continue to work.

## Requested providers and aliases

All of these are built in with shipped model catalogs and live `/models` listing
where the provider exposes one:

- Anthropic (`anthropic`, `ANTHROPIC_API_KEY`)
- Kimi / Moonshot AI (`moonshot`, alias `kimi`, `MOONSHOT_API_KEY` or `KIMI_API_KEY`)
- OpenAI (`openai`, `OPENAI_API_KEY`)
- DeepSeek (`deepseek`, `DEEPSEEK_API_KEY`)
- Qwen / Alibaba DashScope (`alibaba`, alias `qwen`, `DASHSCOPE_API_KEY` or `QWEN_API_KEY`)
- Z.AI / GLM (`zai`, aliases `z.ai`, `z-ai`, `ZAI_API_KEY`, `ZHIPU_API_KEY`, or `Z_AI_API_KEY`)
- The other 91 hosted providers from the original catalog, plus OpenRouter, Groq, Mistral, xAI, Google, NVIDIA, etc.

Keys are stored in `<state dir>/auth.json` (mode 0600) or read from environment
variables. Base URLs can be overridden with `<ID>_BASE_URL`.

## Custom providers

*Connect a provider → Custom provider* uses the same setup flow for every custom
endpoint: name, base URL, API key, and optional protocol `kind` (`openai` by
default, or `anthropic` for `/messages`-compatible endpoints). Pasted
`/chat/completions`, `/messages`, `/completions`, or `/models` suffixes are cut
back to the base URL. The server fetches `/models` before saving, persists the
configuration in `custom-providers.json` (including `kind`), and stores secrets
only in `auth.json`. Custom entries use ids `custom-<slug>`.

## Task-based model choice

An explicit session model or configured default model always wins. If neither is
set, model selection ranks connected chat models for the current task: quick
summarization/extraction favors fast/flash models, coding favors code/tool models,
and security analysis favors reasoning, tools, and larger context windows.

## Transport notes

The server is std-only and delegates HTTPS to `curl` with credentials passed via
stdin config rather than command-line arguments. Live model lists are cached for
10 minutes. Shipped fallback catalogs can be updated by editing `SPECS` in
`src/provider.rs`; `scripts/extract_models.py` and `scripts/gen_models_rs.py`
operate on the consolidated files without recreating removed directories.
