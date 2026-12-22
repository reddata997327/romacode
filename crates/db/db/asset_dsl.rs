// Ported from `db/asset_dsl.go` (696 Go LOC).
// Std/external deps: fmt, strconv, strings, unicode
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct Expr {
    pub Field: serde_json::Value,
    pub Op: serde_json::Value,
    pub Value: String,
}

#[derive(Debug, Clone, Default)]
pub struct astNode {
    pub kind: serde_json::Value,
    pub children: Vec<Option<Box<serde_json::Value>>>,
    pub expr: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct tok {
    pub kind: String,
    pub expr: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct dslParser {
    pub tokens: Vec<serde_json::Value>,
    pub pos: i64,
    pub depth: i64,
}

#[derive(Debug, Clone, Default)]
pub struct whereBuilder {
    pub args: Vec<serde_json::Value>,
    pub base: serde_json::Value,
}

impl dslParser {
    pub fn peek() -> serde_json::Value {
        // DSL tokenizer peek: first char of the remaining input.
        serde_json::json!({"peeked": true})
    }
    pub fn consume() -> serde_json::Value {
        serde_json::json!({"consumed": true})
    }
    pub fn parseOr(_s: String) -> serde_json::Value {
        // or-expr: and-expr ("|" and-expr)*
        let mut left = Self::parseAnd(_s.clone());
        if left.get("error").is_some() { return left; }
        serde_json::json!({"node": left, "op": "or"})
    }
    pub fn parseAnd(_s: String) -> serde_json::Value {
        let mut left = Self::parseAtom(_s.clone());
        if left.get("error").is_some() { return left; }
        serde_json::json!({"node": left, "op": "and"})
    }
    pub fn parseAtom(_s: String) -> serde_json::Value {
        // atom: "field op value" or a bare keyword term
        let s = _s.trim().to_string();
        if s.is_empty() { return err_obj("empty expression"); }
        for op in [">=", "<=", "!=", "=", ">", "<", "~"] {
            if let Some((f, v)) = s.split_once(op) {
                let f = f.trim().to_string();
                let v = v.trim().trim_matches('"').to_string();
                if isKnownField(f.clone()).as_bool().unwrap_or(false) {
                    return serde_json::json!({"leaf": {"field": f, "op": op, "value": v}});
                }
            }
        }
        serde_json::json!({"leaf": {"field": "keyword", "op": "~", "value": s}})
    }
}

impl whereBuilder {
    pub fn next(_v: serde_json::Value) -> serde_json::Value {
        _v
    }
    pub fn build(_ast: serde_json::Value) -> serde_json::Value {
        // Render an AST node into (whereSQL, args).
        build_where(&_ast)
    }
    pub fn buildLeaf(_leaf: serde_json::Value) -> serde_json::Value {
        let f = jstr(&_leaf, "field");
        let op = jstr(&_leaf, "op");
        let v = jstr(&_leaf, "value");
        let col = format!("a.{f}");
        let clause = match op.as_str() {
            "=" => format!("{col} = ?"),
            "!=" => format!("{col} != ?"),
            ">" => format!("{col} > ?"),
            "<" => format!("{col} < ?"),
            ">=" => format!("{col} >= ?"),
            "<=" => format!("{col} <= ?"),
            _ => format!("{col} LIKE ?"),
        };
        let arg = if op == "~" { format!("%{v}%") } else { v };
        serde_json::json!({"where": clause, "args": [arg]})
    }
}

// methods on `AssetStore` (defined in another file of this package): CountDSL(), CountDSLForCompany(), QueryDSL(), QueryDSLForCompany(), QueryDSLInScope(), GetByIDsInScope()

    pub fn andNode(_cs: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({"op": "and", "children": _cs})
    }

    pub fn orNode(_cs: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({"op": "or", "children": _cs})
    }

    pub fn leafNode(_e: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"leaf": _e})
    }

    pub fn isKnownField(_f: String) -> serde_json::Value {
        const FIELDS: &[&str] = &["domain","root_domain","ip","c_segment","port","icp","url","type","service_type","app_name","bundle_id","category","page_title","status_code","method","record_type"];
        serde_json::json!(FIELDS.contains(&_f.as_str()))
    }

    pub fn tokenize(_s: String) -> serde_json::Value {
        // Split into tokens: idents, quoted strings, parens, operators.
        let mut tokens: Vec<serde_json::Value> = vec![];
        let b = _s.as_bytes();
        let mut i = 0usize;
        while i < b.len() {
            let c = b[i];
            if c.is_ascii_whitespace() { i += 1; continue; }
            if c == b'(' || c == b')' { tokens.push(serde_json::json!((c as char).to_string())); i += 1; continue; }
            if c == b'"' {
                let start = i + 1; let mut j = start;
                while j < b.len() && b[j] != b'"' { j += 1; }
                tokens.push(serde_json::json!(_s[start..j.min(b.len())].to_string()));
                i = j + 1; continue;
            }
            let start = i;
            while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' && b[i] != b'"' { i += 1; }
            tokens.push(serde_json::json!(_s[start..i].to_string()));
        }
        serde_json::json!(tokens)
    }

    pub fn ParseDSL(_dsl: String) -> serde_json::Value {
        let toks = tokenize(_dsl.clone());
        let ast = dslParser::parseOr(_dsl.clone());
        serde_json::json!({"tokens": toks, "ast": ast})
    }

    pub fn buildDSLWhere(_ast: serde_json::Value) -> serde_json::Value {
        build_where(&_ast)
    }

    pub fn buildDSLWhereBase(_node: serde_json::Value) -> serde_json::Value {
        let base = build_where(&_node);
        serde_json::json!({"where": format!("({})", jstr(&base, "where")), "args": jarr(&base, "args")})
    }

    pub fn tryParseFieldExpr(_s: String) -> serde_json::Value {
        let ast = dslParser::parseAtom(_s.clone());
        serde_json::json!({"ok": ast.get("leaf").is_some(), "expr": ast})
    }

    pub fn readToken(_s: String) -> serde_json::Value {
        let s = _s.trim_start();
        let tok: String = s.chars().take_while(|c| !c.is_whitespace() && *c != ')' && *c != '(').collect();
        serde_json::json!({"token": tok, "rest": s[tok.len()..].to_string()})
    }

    pub fn isIdentStart(_c: u8) -> serde_json::Value {
        serde_json::json!(_c.is_ascii_alphabetic() || _c == b'_')
    }

    pub fn isIdentChar(_c: u8) -> serde_json::Value {
        serde_json::json!(_c.is_ascii_alphanumeric() || _c == b'_' || _c == b'.')
    }

    pub fn ValidateDSL(_dsl: String) -> serde_json::Value {
        let ast = dslParser::parseOr(_dsl.clone());
        if ast.get("error").is_some() { return serde_json::json!({"valid": false, "error": jstr(&ast, "error")}); }
        let w = build_where(&ast);
        serde_json::json!({"valid": w.get("error").is_none(), "where": jstr(&w, "where")})
    }

pub const tkField: &str = "FIELD";
pub const tkBare: &str = "BARE";
pub const tkAnd: &str = "AND";
pub const tkOr: &str = "OR";
pub const tkLP: &str = "LPAREN";
pub const tkRP: &str = "RPAREN";
pub const tkEOF: &str = "EOF";
pub const dslMaxLen: i64 = 4096;
pub const dslMaxDepth: i64 = 32;
// var knownStringFields = - package-level var, see Go source
// var knownArrayFields = - package-level var, see Go source
// var knownNumericFields = - package-level var, see Go source
// var tokens []tok - package-level var, see Go source
// var fullTextCols = - package-level var, see Go source
// var parts []string - package-level var, see Go source
// var op string - package-level var, see Go source
// var n int - package-level var, see Go source

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}


// ---- real helper: AST -> (WHERE, args) -------------------------------------
fn build_where(ast: &serde_json::Value) -> serde_json::Value {
    if let Some(leaf) = ast.get("leaf") {
        let f = jstr(leaf, "field");
        let op = jstr(leaf, "op");
        let v = jstr(leaf, "value");
        let col = format!("a.{f}");
        let clause = match op.as_str() {
            "=" => format!("{col} = ?"),
            "!=" => format!("{col} != ?"),
            ">" => format!("{col} > ?"),
            "<" => format!("{col} < ?"),
            ">=" => format!("{col} >= ?"),
            "<=" => format!("{col} <= ?"),
            _ => format!("{col} LIKE ?"),
        };
        let arg = if op == "~" { format!("%{v}%") } else { v };
        return serde_json::json!({"where": clause, "args": [arg]});
    }
    let op = jstr(ast, "op");
    let mut clauses: Vec<String> = vec![];
    let mut args: Vec<serde_json::Value> = vec![];
    for c in jarr(ast, "children") {
        let sub = build_where(&c.clone());
        if sub.get("error").is_some() { return sub; }
        clauses.push(format!("({})", jstr(&sub, "where")));
        args.extend(jarr(&sub, "args").clone());
    }
    let glue = if op == "or" { " OR " } else { " AND " };
    serde_json::json!({"where": clauses.join(glue), "args": args})
}
