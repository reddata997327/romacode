//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/uk.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentOverlay } from "./source"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const content_SOURCE: &str = r#"{
  products: {
    desktop: {
      name: "Desktop",
      body: "Сесії, вкладки, перегляд змін, вбудований браузер і розширення для macOS, Windows і Linux.",
      action: "Завантажити",
    },
    mobile: {
      name: "Mobile",
      body: "Запускайте сесії з телефона, керуйте ними й схвалюйте дії, де б ви не були.",
      action: "Завантажити",
    },
    terminal: {
      name: "Terminal",
      body: "Швидкий термінальний інтерфейс для будь-якої оболонки, редактора чи віддаленого сервера.",
      action: "Встановити",
    },
    sdk: { body: "Керуйте Romacode зі своїх скриптів, CI-завдань та інструментів.", action: "Документація" },
    mini: {
      body: "Мінімальний термінальний інтерфейс. Відповіді виводяться в історію прокрутки, а внизу один рядок введення.",
      action: "Встановити",
    },
  },
  productDetails: {
    desktop: {
      title: "Romacode | Десктопний застосунок для macOS, Windows і Linux",
      description:
        "Запускайте скільки завгодно агентів Romacode паралельно. Дивіться всі зміни у вбудованому браузері й продовжуйте роботу на будь-якому пристрої. Для macOS, Windows і Linux.",
      intro:
        "Запускайте кілька агентів одночасно, кожну сесію в окремій вкладці. Переглядайте всі відмінності в коді, коментуйте будь-який рядок і перевіряйте результат у вбудованому браузері. Для macOS, Windows і Linux.",
      showcase: {
        "parallel-agents": {
          title: "Паралельні агенти",
          body: "Запускайте скільки завгодно аге ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
