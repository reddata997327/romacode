//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/parsers-config.ts`.
//!
//! Tree-sitter syntax-highlighting parser config - a display setting: WASM
//! sources + highlight queries per language. Every URL is preserved verbatim.
//!
// Original imports: none (pure data module; `export default { parsers: [...] }`).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// One parser entry: `filetype`, optional `aliases`, the WASM source and the
/// `queries.highlights` / `queries.locals` URL lists.
pub struct ParserConfig {
    pub filetype: &'static str,
    pub aliases: &'static [&'static str],
    pub wasm: &'static str,
    pub highlights: &'static [&'static str],
    pub locals: &'static [&'static str],
}

/// The original TS comment table, kept for fidelity:
///
/// NOTE: FOR markdown, javascript and typescript, we use the opentui built-in parsers
/// Warn: when taking queries from the nvim-treesitter repo, make sure to include the query
///       dependencies as well marked with for example `; inherits: ecma` at the top of the
///       file. Just put the dependencies before the actual query.
///       ALSO: Some queries use breaking changes in the nvim-treesitter repo, that are not
///       compatible with the (web-)tree-sitter parser.
///
/// Entries whose source query is commented out in the TS (python/php/html nvim
/// highlights, swift nvim highlights, html injections) stay omitted here.
pub static PARSERS: &[ParserConfig] = &[
    ParserConfig {
        filetype: "python",
        aliases: &[],
        // NOTE: The nvim-treesitter python highlights query is currently broken,
        //       because the parser is not compatible with the query apparently.
        //       (commented out in the original, therefore not listed)
        wasm: "https://github.com/tree-sitter/tree-sitter-python/releases/download/v0.23.6/tree-sitter-python.wasm",
        highlights: &["https://github.com/tree-sitter/tree-sitter-python/raw/refs/heads/master/queries/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/python/locals.scm"],
    },
    ParserConfig {
        filetype: "rust",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-rust/releases/download/v0.24.0/tree-sitter-rust.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/rust/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/rust/locals.scm"],
    },
    ParserConfig {
        filetype: "go",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-go/releases/download/v0.25.0/tree-sitter-go.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/go/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/go/locals.scm"],
    },
    ParserConfig {
        filetype: "cpp",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-cpp/releases/download/v0.23.4/tree-sitter-cpp.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/cpp/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/cpp/locals.scm"],
    },
    ParserConfig {
        filetype: "csharp",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-c-sharp/releases/download/v0.23.1/tree-sitter-c_sharp.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/c_sharp/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/c_sharp/locals.scm"],
    },
    ParserConfig {
        filetype: "bash",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-bash/releases/download/v0.25.0/tree-sitter-bash.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/bash/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "c",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-c/releases/download/v0.24.1/tree-sitter-c.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/c/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/c/locals.scm"],
    },
    ParserConfig {
        filetype: "java",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-java/releases/download/v0.23.5/tree-sitter-java.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/java/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/java/locals.scm"],
    },
    ParserConfig {
        filetype: "kotlin",
        aliases: &[],
        wasm: "https://github.com/fwcd/tree-sitter-kotlin/releases/download/0.3.8/tree-sitter-kotlin.wasm",
        highlights: &["https://raw.githubusercontent.com/fwcd/tree-sitter-kotlin/0.3.8/queries/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/master/queries/kotlin/locals.scm"],
    },
    ParserConfig {
        filetype: "ruby",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-ruby/releases/download/v0.23.1/tree-sitter-ruby.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/ruby/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/ruby/locals.scm"],
    },
    ParserConfig {
        filetype: "php",
        aliases: &[],
        // NOTE: The nvim-treesitter php highlights query is currently broken (commented
        //       out in the original, therefore not listed).
        wasm: "https://github.com/tree-sitter/tree-sitter-php/releases/download/v0.24.2/tree-sitter-php_only.wasm",
        highlights: &["https://github.com/tree-sitter/tree-sitter-php/raw/refs/heads/master/queries/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "scala",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-scala/releases/download/v0.24.0/tree-sitter-scala.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/scala/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "html",
        aliases: &[],
        // NOTE: The nvim-treesitter html highlights query is currently broken (commented
        //       out in the original, therefore not listed). Injections were disabled
        //       upstream ("TODO: Injections not working for some reason").
        wasm: "https://github.com/tree-sitter/tree-sitter-html/releases/download/v0.23.2/tree-sitter-html.wasm",
        highlights: &["https://github.com/tree-sitter/tree-sitter-html/raw/refs/heads/master/queries/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "vue",
        aliases: &[],
        wasm: "https://github.com/reddata997327/tree-sitter-vue/releases/download/v0.1.2/tree-sitter-vue.wasm",
        highlights: &[
            "https://raw.githubusercontent.com/reddata997327/tree-sitter-vue/v0.1.2/queries/html_tags/highlights.scm",
            "https://raw.githubusercontent.com/reddata997327/tree-sitter-vue/v0.1.2/queries/vue/highlights.scm",
        ],
        locals: &[],
    },
    ParserConfig {
        filetype: "hcl",
        aliases: &[],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-hcl/releases/download/v1.2.0/tree-sitter-hcl.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/master/queries/hcl/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "json",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-json/releases/download/v0.24.8/tree-sitter-json.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/json/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "yaml",
        aliases: &[],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-yaml/releases/download/v0.7.2/tree-sitter-yaml.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/yaml/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "haskell",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-haskell/releases/download/v0.23.1/tree-sitter-haskell.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/haskell/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "css",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-css/releases/download/v0.25.0/tree-sitter-css.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/css/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "julia",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-julia/releases/download/v0.23.1/tree-sitter-julia.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/julia/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "lua",
        aliases: &[],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-lua/releases/download/v0.5.0/tree-sitter-lua.wasm",
        highlights: &["https://raw.githubusercontent.com/tree-sitter-grammars/tree-sitter-lua/v0.5.0/queries/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/tree-sitter-grammars/tree-sitter-lua/v0.5.0/queries/locals.scm"],
    },
    ParserConfig {
        filetype: "ocaml",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-ocaml/releases/download/v0.24.2/tree-sitter-ocaml.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/ocaml/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "clojure",
        aliases: &[],
        // temporarily using fork to fix issues
        wasm: "https://github.com/reddata997327/tree-sitter-clojure/releases/download/v0.0.1/tree-sitter-clojure.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/clojure/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "swift",
        aliases: &[],
        // NOTE: Using parser repo queries instead of nvim-treesitter due to
        //       incompatible #lua-match? predicates.
        wasm: "https://github.com/alex-pinkus/tree-sitter-swift/releases/download/0.7.1/tree-sitter-swift.wasm",
        highlights: &["https://raw.githubusercontent.com/alex-pinkus/tree-sitter-swift/main/queries/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/swift/locals.scm"],
    },
    ParserConfig {
        filetype: "toml",
        aliases: &[],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-toml/releases/download/v0.7.0/tree-sitter-toml.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/master/queries/toml/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "nix",
        aliases: &[],
        // TODO: Replace with official tree-sitter-nix WASM when published
        // See: https://github.com/nix-community/tree-sitter-nix/issues/66
        wasm: "https://github.com/ast-grep/ast-grep.github.io/raw/40b84530640aa83a0d34a20a2b0623d7b8e5ea97/website/public/parsers/tree-sitter-nix.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/nix/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/nix/locals.scm"],
    },
    ParserConfig {
        filetype: "diff",
        aliases: &["udiff", "patch"],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-diff/releases/download/v0.1.0/tree-sitter-diff.wasm",
        highlights: &["https://raw.githubusercontent.com/tree-sitter-grammars/tree-sitter-diff/2520c3f934b3179bb540d23e0ef45f75304b5fed/queries/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "elixir",
        aliases: &[],
        wasm: "https://github.com/elixir-lang/tree-sitter-elixir/releases/download/v0.3.5/tree-sitter-elixir.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/elixir/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/elixir/locals.scm"],
    },
    ParserConfig {
        filetype: "fsharp",
        aliases: &[],
        wasm: "https://github.com/ionide/tree-sitter-fsharp/releases/download/0.3.0/tree-sitter-fsharp.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/fsharp/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "r",
        aliases: &[],
        wasm: "https://github.com/r-lib/tree-sitter-r/releases/download/v1.2.0/tree-sitter-r.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/r/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/r/locals.scm"],
    },
    ParserConfig {
        filetype: "make",
        aliases: &["makefile"],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-make/releases/download/v1.1.1/tree-sitter-make.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/make/highlights.scm"],
        locals: &[],
    },
    ParserConfig {
        filetype: "vim",
        aliases: &[],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-vim/releases/download/v0.8.1/tree-sitter-vim.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/vim/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/vim/locals.scm"],
    },
    ParserConfig {
        filetype: "xml",
        aliases: &[],
        wasm: "https://github.com/tree-sitter-grammars/tree-sitter-xml/releases/download/v0.7.0/tree-sitter-xml.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/xml/highlights.scm"],
        locals: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/xml/locals.scm"],
    },
    ParserConfig {
        filetype: "agda",
        aliases: &[],
        wasm: "https://github.com/tree-sitter/tree-sitter-agda/releases/download/v1.3.3/tree-sitter-agda.wasm",
        highlights: &["https://raw.githubusercontent.com/nvim-treesitter/nvim-treesitter/refs/heads/master/queries/agda/highlights.scm"],
        locals: &[],
    },
];

pub fn parsers() -> &'static [ParserConfig] {
    PARSERS
}

/// Looks a parser up by filetype or alias.
pub fn lookup(filetype: &str) -> Option<&'static ParserConfig> {
    PARSERS
        .iter()
        .find(|parser| parser.filetype == filetype || parser.aliases.contains(&filetype))
}
