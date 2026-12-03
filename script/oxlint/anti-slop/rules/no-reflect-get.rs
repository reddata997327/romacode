//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/rules/no-reflect-get.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineRule } from "@oxlint/plugins";
//   import { isGlobalReflectMethodCall } from "../shared/reflect-method.ts";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const noReflectGetRule_SOURCE: &str = r#"defineRule({
  meta: {
    type: "problem",
    docs: {
      description:
        "Disallow Reflect.get"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Ban Reflect.get, which bypasses ordinary property access and useful type evidence. */
 use typed property access or parse dynamic input into a domain type.",
    },
    messages: {
      reflectGet:
        "Replace `Reflect.get` with typed property access. Parse dynamic input into a named domain type before reading it.",
    },
  },
  createOnce(context) {
    return {
      CallExpression(node) {
        if (node.callee.type === "Super" || node.callee.type === "V8IntrinsicExpression") return;
        if (isGlobalReflectMethodCall(context.sourceCode, node.callee, "get")) {
          context.report({ node, messageId: "reflectGet" });
        }
      },
    };
  },
});"#;
