//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/providers.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderMarksItem {
    pub id: String,
    pub name: String,
    pub model: String,
}

pub fn providerMarks() -> Vec<ProviderMarksItem> {
    vec![
        ProviderMarksItem { id: "anthropic", name: "Anthropic", model: "Claude" },
        ProviderMarksItem { id: "openai", name: "OpenAI", model: "GPT" },
        ProviderMarksItem { id: "google", name: "Google", model: "Gemini" },
        ProviderMarksItem { id: "xai", name: "xAI", model: "Grok" },
        ProviderMarksItem { id: "deepseek", name: "DeepSeek", model: "" },
        ProviderMarksItem { id: "moonshotai", name: "Moonshot AI", model: "Kimi" },
        ProviderMarksItem { id: "alibaba", name: "Alibaba", model: "Qwen" },
        ProviderMarksItem { id: "zai", name: "Z.ai", model: "GLM" },
        ProviderMarksItem { id: "mistral", name: "Mistral", model: "" },
        ProviderMarksItem { id: "github-copilot", name: "GitHub Copilot", model: "" },
        ProviderMarksItem { id: "groq", name: "Groq", model: "" },
        ProviderMarksItem { id: "openrouter", name: "OpenRouter", model: "" },
        ProviderMarksItem { id: "amazon-bedrock", name: "Amazon Bedrock", model: "" },
        ProviderMarksItem { id: "azure", name: "Azure", model: "" },
        ProviderMarksItem { id: "google-vertex", name: "Vertex AI", model: "" },
        ProviderMarksItem { id: "ollama", name: "Ollama", model: "" },
        ProviderMarksItem { id: "lmstudio", name: "LM Studio", model: "" },
        ProviderMarksItem { id: "minimax", name: "MiniMax", model: "" },
        ProviderMarksItem { id: "xiaomi", name: "Xiaomi", model: "" },
        ProviderMarksItem { id: "stepfun", name: "StepFun", model: "" },
        ProviderMarksItem { id: "meta", name: "Meta", model: "" },
        ProviderMarksItem { id: "nvidia", name: "NVIDIA", model: "" },
        ProviderMarksItem { id: "cerebras", name: "Cerebras", model: "" },
        ProviderMarksItem { id: "fireworks-ai", name: "Fireworks AI", model: "" },
        ProviderMarksItem { id: "togetherai", name: "Together AI", model: "" },
        ProviderMarksItem { id: "deepinfra", name: "Deep Infra", model: "" },
        ProviderMarksItem { id: "huggingface", name: "Hugging Face", model: "" },
        ProviderMarksItem { id: "perplexity", name: "Perplexity", model: "" },
        ProviderMarksItem { id: "cohere", name: "Cohere", model: "" },
        ProviderMarksItem { id: "vercel", name: "Vercel", model: "" },
        ProviderMarksItem { id: "cloudflare-workers-ai", name: "Cloudflare Workers AI", model: "" },
        ProviderMarksItem { id: "gitlab", name: "GitLab", model: "" },
        ProviderMarksItem { id: "baseten", name: "Baseten", model: "" },
        ProviderMarksItem { id: "nebius", name: "Nebius", model: "" },
        ProviderMarksItem { id: "scaleway", name: "Scaleway", model: "" },
        ProviderMarksItem { id: "venice", name: "Venice", model: "" },
        ProviderMarksItem { id: "inception", name: "Inception", model: "" },
        ProviderMarksItem { id: "morph", name: "Morph", model: "" },
    ]
}
pub type ProviderMark = String /* (typeof providerMarks)[number] */; // original: type ProviderMark = (typeof providerMarks)[number]
pub const providerLogo_SOURCE: &str = r#"(id: string) => `/providers/${id}.svg`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Model providers shown on the home page (What is Romacode? and the subscriptions section), in the
 * order they appear. Each ID is a provider in Romacode's bundled models.dev catalog
 * (packages/core/src/models-dev/snapshot.txt, 226 providers); Ollama and LM Studio also run locally.
 * The marks are in public/providers (see its README).
 */"#;
