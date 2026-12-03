//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { AmazonBedrockPlugin } from "./provider/amazon-bedrock.js"
//   import {
//   import { AzurePlugin } from "./provider/azure.js"
//   import { ChatGPTPlugin } from "./provider/chatgpt.js"
//   import { ClaudeAgentPlugin } from "./provider/claude-agent/index.js"
//   import { CloudflareAIGatewayPlugin } from "./provider/cloudflare-ai-gateway.js"
//   import { CloudflareWorkersAIPlugin } from "./provider/cloudflare-workers-ai.js"
//   import { DatabricksPlugin } from "./provider/databricks.js"
//   import { DigitalOceanPlugin } from "./provider/digitalocean.js"
//   import { GithubCopilotPlugin } from "./provider/github-copilot.js"
//   import { GitLabPlugin } from "./provider/gitlab.js"
//   import { GoogleAIPlanPlugin } from "./provider/google-ai-plan.js"
//   import { GoogleVertexPlugin } from "./provider/google-vertex.js"
//   import { LMStudioPlugin } from "./provider/lmstudio.js"
//   import { ModalPlugin } from "./provider/modal.js"
//   import { NeonPlugin } from "./provider/neon.js"
//   import { OllamaPlugin } from "./provider/ollama.js"
//   import { OpenAIPlugin } from "./provider/openai.js"
//   import { OpenAIContextCapsPlugin } from "./provider/openai-context-caps.js"
//   import { OpenRouterPlugin } from "./provider/openrouter.js"
//   import { SnowflakeCortexPlugin } from "./provider/snowflake-cortex.js"
//   import { RomacodePlugin } from "./provider/romacode.js"
//   import { PoePlugin } from "./provider/poe.js"
//   import { PromptCacheKeyPlugin } from "./provider/prompt-cache-key.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ProviderPlugins_SOURCE: &str = r#"[
  AmazonBedrockPlugin,
  AzurePlugin,
  CerebrasPlugin,
  ChatGPTPlugin,
  CloudflareAIGatewayPlugin,
  CloudflareWorkersAIPlugin,
  DatabricksPlugin,
  DigitalOceanPlugin,
  GithubCopilotPlugin,
  GitLabPlugin,
  GoogleAIPlanPlugin,
  GoogleVertexPlugin,
  KiloPlugin,
  LLMGatewayPlugin,
  LMStudioPlugin,
  ModalPlugin,
  NeonPlugin,
  NvidiaPlugin,
  OllamaPlugin,
  RomacodePlugin,
  SnowflakeCortexPlugin,
  OpenAIPlugin,
  OpenAIContextCapsPlugin,
  OpenRouterPlugin,
  PoePlugin,
  PromptCacheKeyPlugin,
  SapAICorePlugin,
  VLLMPlugin,
  XAIPlugin,
  ZenmuxPlugin,
  ClaudeAgentPlugin,
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
