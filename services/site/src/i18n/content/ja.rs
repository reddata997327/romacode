//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/ja.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentOverlay } from "./source"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const content_SOURCE: &str = r#"{
  products: {
    desktop: {
      name: "Desktop",
      body: "セッション、タブ、差分、内蔵ブラウザ、拡張機能。macOS、Windows、Linux に対応。",
      action: "ダウンロード",
    },
    mobile: {
      name: "Mobile",
      body: "外出先でも、スマートフォンからセッションを始め、指示を出し、変更を承認できます。",
      action: "ダウンロード",
    },
    terminal: {
      name: "Terminal",
      body: "どのシェル、エディター、リモートサーバーでも動く高速なターミナル UI。",
      action: "インストール",
    },
    sdk: {
      name: "SDK",
      body: "スクリプト、CI ジョブ、独自のツールから Romacode を操作できます。",
      action: "ドキュメントを読む",
    },
    mini: {
      name: "Mini",
      body: "必要最小限のターミナル UI。返答はスクロールバックに流れ、画面下部には入力欄が 1 つだけ。",
      action: "インストール",
    },
  },
  productDetails: {
    desktop: {
      title: "Romacode | macOS、Windows、Linux 向けデスクトップアプリ",
      description:
        "Romacode のエージェントを好きなだけ並行実行。すべての変更を隣のブラウザで確認でき、どのデバイスでも続きから再開できます。macOS、Windows、Linux に対応。",
      intro:
        "セッションごとにタブを開き、複数のエージェントを同時に実行できます。すべての変更を差分で確認し、どの行にもコメントでき、結果は内蔵ブラウザで確認できます。macOS、Windows、Linux に対応。",
      showcase: {
        "parallel-agents": {
          title: "エージェントを並行実行",
          body: "エージェントを好きなだけ起動して、同時に作業を進められます。終わったものから切り替えて確認できます。",
        },
        "see-it-in-the-browser": {
          title: "ブラウザで確認",
          body: "エージェントの隣で開発中のアプリをブラウザ表示。反映された変更を、エージェントと一緒にその場で確認できます。",
        },
        "on-every-device": {
          title: "どのデバイスからでも",
          body: "どのデバイスからでもエージェントを起動。デスクトップアプリ、ターミナル、スマートフォンで作業を再開できます。",
        },
        "extend-it": {
          title: "自分仕様に拡張",
          b ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
