//! Rust counterpart of the TypeScript module `romacode/packages/util/src/observability/otlp.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Layer, Tracer } from "effect"
//   import { FetchHttpClient } from "effect/http"
//   import { OtlpExporter, OtlpLogger, OtlpSerialization, OtlpTracer } from "effect/observability"
//   import { runID } from "./shared.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub endpoint: Option<String>,
    pub headers: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct App {
    pub client: String,
    pub version: String,
    pub channel: String,
}
// Original TypeScript signature (returns ).
pub fn resource(_app: String /* App = { client: "romacode", version: "unknown", channel: "local" } */) {
    // serviceName: string
    //   serviceVersion: string
    //   attributes: Record<string, string>
}
pub fn loggers(_options: Options, _app: App) {
    // if (!options?.endpoint) return []
    //   return [
    //     OtlpLogger.make({
    //       url: `${options.endpoint}/v1/logs`,
    //       resource: resource(app),
    //       headers: parseHeaders(options.headers),
    //     }),
    //   ]
}
pub fn tracingLayer(_options: Options, _app: App) {
    // if (!options?.endpoint) return Layer.empty
    //   return Layer.effect(
    //     Tracer.Tracer,
    //     OtlpTracer.make({
    //       url: `${options.endpoint}/v1/traces`,
    //       resource: resource(app),
    //       headers: parseHeaders(options.headers),
    //     }),
    //   ).pipe(
    //     Layer.provide(OtlpSerialization.layerJson),
    //     Layer.provide(FetchHttpClient.layer),
    //     Layer.provide(OtlpExporter.layerFlusher),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function parseHeaders(value?: string) {
  return value
    ? value.split(",").reduce(
        (acc, entry) => {
          const [key, ...value] = entry.split("=")
          acc[key] = value.join("=")
          return acc
        },
        {} as Record<string, string>,
      )
    : undefined
}

function resourceAttributes() {
  const value = process.env.OTEL_RESOURCE_ATTRIBUTES
  if (!value) return {}
  try {
    return Object.fromEntries(
      value.split(",").map((entry) => {
        const index = entry.indexOf("=")
        if (index < 1) throw new Error("Invalid OTEL_RESOURCE_ATTRIBUTES entry")
        return [decodeURIComponent(entry.slice(0, index)), decodeURIComponent(entry.slice(index + 1))]
      }),
    )
  } catch {
    return {}
  }
}

 {
  return {
    serviceName: "romacode",
    serviceVersion: app.version,
    attributes: {
      ...resourceAttributes(),
      "deployment.environment.name": app.channel,
      "romacode.client": app.client,
      "romacode.run": runID(),
      "service.instance.id": runID(),
    },
  }
}"#;
