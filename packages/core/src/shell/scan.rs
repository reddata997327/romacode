//! Rust counterpart of the TypeScript module `romacode/packages/core/src/shell/scan.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type OpaqueReason = String /* | "command-substitution"
  | "compound-command"
  | "dynamic-command-name"
  | "dynamic-execution"
  | "heredoc"
  | "invalid-redirect"
  | "invalid-structure"
  | "unsupported-escape"
  | "unterminated-escape"
  | "unterminated-quote" */; // original: type OpaqueReason = | "command-substitution"
  | "compound-command"
  | "dynamic-command-name"
  | "dynamic-execution"
  | "heredoc"
  | "invalid-redirect"
  | "invalid-structure"
  | "unsupported-escape"
  | "unterminated-escape"
  | "unterminated-quote"
pub type Result = String /* { kind: "scanned" */; // original: type Result = { kind: "scanned"
#[derive(Debug, Clone, PartialEq)]
pub enum Dialect {
    Bash,
    Zsh,
    Posix,
}
impl Dialect {
    pub fn as_str(&self) -> &'static str {
        match self {
            Dialect::Bash => "bash",
            Dialect::Zsh => "zsh",
            Dialect::Posix => "posix",
        }
    }
}
// Original TypeScript signature (returns Result).
pub fn scan(_input: String, _dialect: String /* Dialect = "posix" */) {
    // if (input.length > MAX_INPUT_LENGTH) return { kind: "opaque", reason: "invalid-structure" }
    //   const context: BashContext = { remaining: MAX_INPUT_LENGTH * MAX_SUBSTITUTION_DEPTH, dialect }
    //   const result = scanBash(input, 0, 0, context)
    //   if (result.kind === "opaque") return result
    //   if (
    //     context.boundDollar &&
    //     context.boundOpen &&
    //     (context.evalSink || ((context.boundBracket || context.sinkBracket) && context.variableSink))
    //   )
    //     return { kind: "opaque", reason: "dynamic-execution" }
    //   return { kind: "scanned", commands: result.commands }
}
// Original TypeScript signature (returns Result).
pub fn scanPowerShell(_input: String) {
    // if (input.length > MAX_INPUT_LENGTH) return { kind: "opaque", reason: "invalid-structure" }
    //   // PowerShell's Unicode quotes, dashes, and whitespace differ from JavaScript's token rules.
    //   if (/[\0\u0085\u2013-\u2015\u2018-\u201e\ufeff]/.test(input)) return { kind: "opaque", reason: "invalid-structure" }
    //   const result = scanPowerShellList(input, 0, 0, { remaining: MAX_INPUT_LENGTH * MAX_SUBSTITUTION_DEPTH })
    //   if (result.kind === "opaque") return result
    //   return { kind: "scanned", commands: result.commands }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Command = {
  resource: string
  words: string[]
  rawWords: string[]
  // Exclusive raw-token ends relative to resource, for source-shaped permission prefixes.
  wordEnds?: number[]
  statementHead?: true
  declaration?: true
  // Words before the first redirect when redirects appear between arguments.
  redirectWordCount?: number
  // Exclusive prefix end relative to resource for commandless or group redirects.
  redirectPrefixEnd?: number
}

// Opaque describes a parsing limitation, not a permission decision.
 commands: Command[] } | { kind: "opaque"; reason: OpaqueReason }

const BASH_REDIRECTS = ["&>>", "&>", "<<<", "<<-", "<<", "<>", "<&", ">&", ">|", ">>", ">", "<"]
const BASH_LIST_OPERATORS = ["&&", "||", "|&"]
const ZSH_LIST_OPERATORS = ["&&", "||", "|&", "&!", "&|"]
const BASH_CASE_OPERATORS = [";;&", ";;", ";&", ";|", ...BASH_LIST_OPERATORS]
const ZSH_CASE_OPERATORS = [";;&", ";;", ";&", ";|", ...ZSH_LIST_OPERATORS]
// Builtins that bind their operands to variables or evaluate them as variable names.
const BASH_BINDING_BUILTINS = new Set([
  "declare",
  "typeset",
  "local",
  "export",
  "readonly",
  "private",
  "unset",
  "read",
  "getln",
  "vared",
  "getopts",
  "mapfile",
  "readarray",
  "compgen",
  "zparseopts",
  "zregexparse",
  "zformat",
  "zstyle",
  "zstat",
  "stat",
])
const BASH_ARITHMETIC_COMPARISONS = new Set(["-eq", "-ne", "-lt", "-le", "-gt", "-ge"])
const BASH_EXPANSION_RE = /\$(?:\\.|\\\n)*[({]|`/
const BASH_ESCAPE_RE = /\\(?:x[\da-fA-F]{1,2}|[0-7]{1,3}|u[\da-fA-F]{1,4}|U[\da-fA-F]{1,8})/
const BASH_ASSIGNMENT_DECLARATIONS = new Set(["declare", "typeset", "export", "readonly", "local"])
const BASH_DECLARATIONS = new Set([...BASH_ASSIGNMENT_DECLARATIONS, "unset", "unsetenv"])
const BASH_PRECOMMANDS = new Set(["builtin", "command", "time", "coproc", "!"])
const ZSH_PRECOMMANDS = new Set(["noglob", "nocorrect", "exec", "-"])
const ZSH_ARITHMETIC_BUILTINS = new Set([
  "integer",
  "float",
  "exit",
  "return",
  "shift",
  "break",
  "continue",
  "bye",
  "logout",
])
const BASH_NON_FUNCTION_KEYWORDS = new Set([
  "if",
  "for",
  "select",
  "case",
  "then",
  "elif",
  "else",
  "fi",
  "do",
  "done",
  "in",
  "esac",
])
// Characters that can begin a quoting or expansion unit.
const BASH_UNIT_STARTS = "\\$'\"`<>"
const MAX_INPUT_LENGTH = 64 * 1024
const MAX_SUBSTITUTION_DEPTH = 32
const TOKEN_RE = /[A-Za-z_][A-Za-z0-9_]*(?=(?:\\\n)*(?:[ \t\n;|&()<>]|$))/y
const BRACE_CLOSE_AHEAD_RE = /(?:\\\n)*(?:[ \t\n;&|()<>]|$)/y
const SPACE_CONTINUATION_AHEAD_RE = /(?:\\\n)*[ \t\n]/y
const NEGATION_AHEAD_RE = /(?:\\\n)*[ \t\n(]/y
// Ahead of a coproc or time prefix: optional negations, then a compound command.
const COMPOUND_AHEAD = String.raw`(?=(?:!(?:[ \t]|\\\n)*)*(?:[{(]|\[\[(?:\\\n)*[ \t\n]|(?:if|while|until|for|select|case|repeat)\b))`
const COPROC_AHEAD_RE = new RegExp(
  String.raw`coproc(?:[ \t]|\\\n)+(?:--(?:[ \t]|\\\n)+)?(?:[A-Za-z_][A-Za-z0-9_]*(?:[ \t]|\\\n)+)?` + COMPOUND_AHEAD,
  "y",
)
const TIME_AHEAD_RE = new RegExp(
  String.raw`time(?:[ \t]|\\\n)+(?:-p(?:[ \t]|\\\n)+)?(?:--(?:[ \t]|\\\n)+)?` + COMPOUND_AHEAD,
  "y",
)
// [function] name [()] then blanks, continuations, and comments before the body.
const FUNCTION_HEAD_RE =
  /(function[ \t](?:[ \t]|\\\n)*)?([A-Za-z_][\w.:+@%-]*)?(?:[ \t]|\\\n)*(\([ \t]*\))?((?:[ \t\n]|\\\n|#[^\n]*\n)*)/y
const FUNCTION_BODY_RE =
  /[{(]|\[\[(?=(?:\\\n)*[ \t\n])|(?:if|while|until|for|select|case|repeat)(?=(?:\\\n)*(?:[ \t\n(]|$))/y
const DO_AHEAD_RE = /(?:[ \t\n;]|\\\n|#[^\n]*(?:\n|$))*(?:do(?=(?:\\\n)*(?:[ \t\n;{(]|$))|\{(?=(?:\\\n)*[ \t\n]))/y
const NOFORK_OPEN_RE = /\$\{(?:\\\n)*(?:[ \t\n]|\|)/y
// Zsh flags that neither evaluate nor glob a value; s and j take an argument between repeated delimiters.
const ZSH_SAFE_FLAGS_RE = /\$\{\((?:[@AaBbCcDEfFikLMmNnOopPqStUuVvWwXZz0-]|q[+]|[js]([^({[<\\])(?:(?!\1)[^)])*\1)*\)/y
const ZSH_QUOTED_FLAG_ARG_RE = /[js]([^({[<\\])(?:(?!\1)[^)])*\1/g
const ZSH_GLOB_MODIFIER_RE = /(?:[\^=~#+]|\\\n)*~/y
// Trailing Zsh glob qualifiers without code execution (e, +cmd), delimiters (f, u, g, P), modifiers (:), or math expressions.
const ZSH_GLOB_QUALIFIER_RE =
  /\((?:[/F.@=*rwxAIERWsStUG^MTNDn-]|[oO][nLlamcdN]|[amc][Mwhmsd]?[-+]?\d+|L[kKmMpPgGtT]?[-+]?\d+|[lY][-+]?\d+|\[[-+]?\d+(?:,[-+]?\d+)?\]|,)+\)(?=(?:\\\n)*(?:[ \t\n;&|<>)]|$))/y
const ZSH_SUBSCRIPT_RE = /\$(?:[\^=+~#]|\\\n)*(?:[A-Za-z_](?:[A-Za-z0-9_]|\\\n)*|[@*#?$!0-9-])(?:\\\n)*\[/y
const LINE_CONTINUATION_RE = /(?:\\\n)*/y
const PARAMETER_PREFIX_RE = /(?:\\\n)*(?:\([^)]*\))?(?:[!#^=+~]|\\\n)*/y
const PARAMETER_NAME_RE = /(?:[A-Za-z_](?:[A-Za-z0-9_]|\\\n)*|\d(?:\d|\\\n)*|[@*#?$!-])(?:\\\n)*/y
const PARAMETER_PROMPT_RE = /@(?:\\\n)*[EP](?:\\\n)*\}/y
const BASH_ANSI_ESCAPES: Record<string, string> = {
  a: "\x07",
  b: "\b",
  e: "\x1b",
  E: "\x1b",
  f: "\f",
  n: "\n",
  r: "\r",
  t: "\t",
  v: "\v",
  "\\": "\\",
  "'": "'",
  '"': '"',
  "?": "?",
}

type Opaque = { kind: "opaque"; reason: OpaqueReason }

type BashResult = { kind: "scanned"; commands: Command[]; end: number } | Opaque

// Shared across one scan: the work budget, the shell dialect, and whether a bound expansion reaches a variable sink.
type BashContext = {
  remaining: number
  dialect: Dialect
  boundDollar?: boolean
  boundOpen?: boolean
  boundBracket?: boolean
  sinkBracket?: boolean
  variableSink?: boolean
  evalSink?: boolean
}

type BashHeredoc = {
  delimiter: string
  dashDelimiter?: string
  quoted: boolean
  tabs: boolean
  binding?: boolean
  owned?: true
  command?: Command
  start?: number
}

type BashState = {
  input: string
  context: BashContext
  commands: Command[]
  nestedCommands: Command[]
  words: string[]
  rawWords: string[]
  // Pending heredocs, shared with nested groups: a body starts after the next newline token at any nesting.
  heredocs: BashHeredoc[]
  structures: Array<{
    kind: "if" | "while" | "until" | "for" | "case" | "repeat"
    phase: "header" | "condition" | "pattern" | "body" | "do"
    count: num"#;
