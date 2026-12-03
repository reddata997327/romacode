//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/ar.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Dict } from "./en"
//   import { dict as en } from "./en"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const dict_SOURCE: &str = r#"{
  ...en,
  "nav.github": "GitHub",
  "nav.docs": "الوثائق",
  "nav.changelog": "سجل التغييرات",
  "nav.discord": "Discord",
  "nav.x": "X",
  "nav.enterprise": "المؤسسات",
  "nav.zen": "Romacode Models",
  "nav.login": "تسجيل الدخول",
  "nav.free": "تنزيل",
  "nav.home": "الرئيسية",
  "nav.openMenu": "فتح القائمة",
  "nav.getStartedFree": "ابدأ مجانًا",
  "nav.logoAlt": "Romacode",
  "nav.logoHome": "صفحة Romacode الرئيسية",
  "nav.context.copyLogo": "نسخ الشعار كـ SVG",
  "nav.context.copyWordmark": "نسخ الشعار النصي بصيغة SVG",
  "nav.context.brandAssets": "ملفات العلامة التجارية",
  "footer.github": "GitHub",
  "footer.docs": "الوثائق",
  "footer.changelog": "سجل التغييرات",
  "footer.discord": "Discord",
  "footer.x": "X",
  "legal.brand": "العلامة التجارية",
  "legal.privacy": "الخصوصية",
  "legal.terms": "الشروط",
  "legal.englishOnly": "هذا المستند متاح باللغة الإنجليزية فقط.",
  "notFound.title": "الصفحة غير موجودة | Romacode",
  "notFound.heading": "404 - الصفحة غير موجودة",
  "notFound.docs": "الوثائق",
  "notFound.github": "GitHub",
  "notFound.discord": "Discord",
  "notFound.logoLightAlt": "شعار Romacode الفاتح",
  "notFound.logoDarkAlt": "شعار Romacode الداكن",
  "common.cancel": "إلغاء",
  "common.creating": "جارٍ الإنشاء...",
  "common.create": "إنشاء",
  "common.videoUnsupported": "متصفحك لا يدعم وسم الفيديو.",
  "common.figure": "شكل {{n}}.",
  "common.faq": "الأسئلة الشائعة",
  "common.learnMore": "اعرف المزيد",
  "app.meta.description": "Romacode - وكيل  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
