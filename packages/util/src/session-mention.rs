//! Rust counterpart of the TypeScript module `romacode/packages/util/src/session-mention.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionMention {
    pub id: String /* `ses_${string}` */,
}
pub fn sessionMentions(_text: String) {
    // return Array.from(text.matchAll(pattern), (match) => ({
    //     // SAFETY: the capture above requires the session prefix and a complete generated suffix.
    //     id: match[1] as SessionMention["id"],
    //     text: match[0],
    //     start: match.index,
    //     end: match.index + match[0].length,
    //   }))
}
// Original TypeScript signature (returns SessionMention | undefined).
pub fn parseSessionMention(_text: String) {
    // const match = sessionMentions(text)[0]
    //
    //   return match?.text === text ? { id: match.id } : undefined
}
// Original TypeScript signature (returns string | undefined).
pub fn parseSessionID(_text: String) {
    // const trimmed = text.trim()
    //   if (!trimmed) return undefined
    //   const mention = parseSessionMention(trimmed)
    //   if (mention) return mention.id
    //   if (trimmed.length > 20 && trimmed.startsWith("ses_") && !/\s/.test(trimmed)) return trimmed
    //   return undefined
}
pub fn serializeSessionMention(_mention: SessionMention) {
    // return `@session:${mention.id}`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Match complete generated IDs only, including while an assistant is streaming one.
const pattern = /(?<![\w/:@-])(?:@session:)?(ses_[A-Za-z0-9]{26})(?![\w/-])/g





/** Parses a direct session ID query (raw `ses_...` or `@session:ses_...`) for lookup inputs. */"#;
