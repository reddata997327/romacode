//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/legal/refund-policy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LegalDocumentContent } from "~/lib/legal"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const refundPolicy_SOURCE: &str = r#"{
  path: "/legal/refund-policy",
  title: "Refund Policy",
  metaTitle: "Romacode | Refund Policy for Go and Romacode Models",
  effective: "Effective date: Nov 25, 2026",
  description:
    "When you can get a refund for Romacode Go subscriptions and Romacode Models credits, how to ask for one, how to cancel and how refunds are paid.",
  body: [
    [
      "p",
      {},
      "This policy covers payments to Anomaly Innovations, Inc. for Romacode Go subscriptions and Romacode Models credits.",
    ],
    ["h2", { id: "requesting-a-refund" }, "Requesting a refund"],
    [
      "p",
      {},
      "Email ",
      ["a", { href: "mailto:help@anoma.ly" }, "help@anoma.ly"],
      " from the email address on the Romacode account that made the payment. For a workspace, write from the workspace owner's email address. Include the invoice or receipt number, or the date of the charge, if you have it.",
    ],
    ["h2", { id: "romacode-go-and-go-plus" }, "Romacode Go and Go Plus"],
    [
      "p",
      {},
      "You can get a refund of your most recent Go or Go Plus payment if you ask within 14 days of the charge and have used almost none of that billing period's allowance.",
    ],
    [
      "p",
      {},
      "We refund the full charge, including tax. Your subscription ends when the refund is issued and won't renew.",
    ],
    [
      "p",
      {},
      "Go Teams charges and upgrades: the same rule applies to each Go charge, including a Go Teams member charge or an upgr ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
