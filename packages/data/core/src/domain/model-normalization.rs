//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/model-normalization.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MODEL_AUTHOR_RULESItem {
    pub match: String,
}

pub fn MODEL_AUTHOR_RULES() -> Vec<MODEL_AUTHOR_RULESItem> {
    vec![
        MODEL_AUTHOR_RULESItem { match: "beam" },
        MODEL_AUTHOR_RULESItem { match: "claude" },
        MODEL_AUTHOR_RULESItem { match: "gemini" },
        MODEL_AUTHOR_RULESItem { match: "deepseek" },
        MODEL_AUTHOR_RULESItem { match: "flint" },
        MODEL_AUTHOR_RULESItem { match: "glm" },
        MODEL_AUTHOR_RULESItem { match: "gpt" },
        MODEL_AUTHOR_RULESItem { match: "grok" },
        MODEL_AUTHOR_RULESItem { match: "hy3" },
        MODEL_AUTHOR_RULESItem { match: "hy4" },
        MODEL_AUTHOR_RULESItem { match: "inkling" },
        MODEL_AUTHOR_RULESItem { match: "kimi" },
        MODEL_AUTHOR_RULESItem { match: "longcat" },
        MODEL_AUTHOR_RULESItem { match: "mimo" },
        MODEL_AUTHOR_RULESItem { match: "minimax" },
        MODEL_AUTHOR_RULESItem { match: "muse" },
        MODEL_AUTHOR_RULESItem { match: "nemotron" },
        MODEL_AUTHOR_RULESItem { match: "qwen" },
        MODEL_AUTHOR_RULESItem { match: "step-5" },
    ]
}
pub const EXCLUDED_MODELS_SOURCE: &str = r#"new Set(["alpha-gpt-next"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const STEALTH_MODELS_SOURCE: &str = r#"new Set([
  "exo",
  "frantic-ferret",
  "iceman",
  "iceman-contributor",
  "omen-alpha",
  "pulse-alpha",
  "seaglass-alpha",
  "tidepool-alpha",
  "union-alpha",
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const FREE_MODELS_SOURCE: &str = r#"new Set(["gpt-5-nano", "grok-code", "big-pickle"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MODEL_NAME_MAX_LENGTH: i64 = 256;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MODEL_NAME_ALIASESItem {
    pub beam: String,
    pub beam_contributor: String,
    pub cat_jam: String,
    pub crouton_alpha: String,
    pub deepseek_flash: String,
    pub deepseek_v4_1_flash_romacode_bo44an: String,
    pub deepseek_v4_flash_0731: String,
    pub deepseek_v4_flash_dsv4_flash_final_rnaovd: String,
    pub ll_alpha: String,
    pub hungerg: String,
    pub romacode_go_hungerg: String,
    pub romacode_hungerg: String,
    pub romacode_go_hy4_flash: String,
    pub romacode_hy4_flash: String,
    pub romacode_go_union_alpha: String,
    pub romacode_union_alpha: String,
    pub ox_alpha: String,
    pub x_preview_f: String,
    pub space_bunny: String,
    pub xiaomi_mimo_v2_5: String,
}

pub fn MODEL_NAME_ALIASES() -> Vec<MODEL_NAME_ALIASESItem> {
    vec![
        MODEL_NAME_ALIASESItem { beam: "beam-1.0-501b-a23b", beam_contributor: "beam-1.0-501b-a23b", cat_jam: "beam-1.0-501b-a23b", crouton_alpha: "muse-ember-1.0", deepseek_flash: "deepseek-v4.1-flash", deepseek_v4_1_flash_romacode_bo44an: "deepseek-v4.1-flash", deepseek_v4_flash_0731: "deepseek-v4-flash", deepseek_v4_flash_dsv4_flash_final_rnaovd: "deepseek-v4-flash", ll_alpha: "flint-40b", hungerg: "step-5", romacode_go_hungerg: "step-5", romacode_hungerg: "step-5", romacode_go_hy4_flash: "hy4-flash", romacode_hy4_flash: "hy4-flash", romacode_go_union_alpha: "union-alpha", romacode_union_alpha: "union-alpha", ox_alpha: "glm-5.3-flash", x_preview_f: "glm-5.3-flash", space_bunny: "minimax-m3.1-flash", xiaomi_mimo_v2_5: "mimo-v2.5" },
    ]
}
pub const RETIRED_STAT_MODELS_SOURCE: &str = r#"["big-pickle", ...Object.keys(MODEL_NAME_ALIASES)]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RETIRED_STAT_PROVIDERS: Vec<&str> = vec!["romacode"];
pub fn normalizeInferenceModel(_value: String) {
    // return (value || "unknown").toLowerCase().replace(/(-free|:free|:global)+$/, "") || "unknown"
}
pub fn modelAuthor(_value: String) {
    // const model = normalizeInferenceModel(value).toLowerCase()
    //   if (EXCLUDED_MODELS.has(model)) return undefined
    //
    //   return MODEL_AUTHOR_RULES.find((item) => model.includes(item.match))?.author ?? "unknown"
}
pub fn statModel(_model: String, _providerModel: String) {
    // const normalized = normalizeInferenceModel(model)
    //   const resolved = normalized === "big-pickle" ? normalizeInferenceModel(providerModel?.split("/").at(-1)) : normalized
    //   const key = resolved.toLowerCase()
    //   const value = Object.hasOwn(MODEL_NAME_ALIASES, key) ? MODEL_NAME_ALIASES[key] : resolved
    //   return value.length > MODEL_NAME_MAX_LENGTH ? "unknown" : value
}
pub fn statProvider(_model: String, _providerModel: String, _provider: String) {
    // const normalized = statModel(model, providerModel)
    //   if (STEALTH_MODELS.has(normalized)) return "unknown"
    //
    //   const modelAuthorValue = modelAuthor(normalized)
    //   if (!modelAuthorValue) return undefined
    //
    //   const providerModelAuthor = modelAuthor(providerModel)
    //   if (providerModelAuthor && providerModelAuthor !== "unknown") return providerModelAuthor
    //   if (modelAuthorValue !== "unknown") return modelAuthorValue
    //   if (provider && !RETIRED_STAT_PROVIDERS.includes(provider.toLowerCase())) return provider
    //   return modelAuthorValue
}
