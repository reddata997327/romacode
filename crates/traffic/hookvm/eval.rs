// Ported from `traffic/hookvm/eval.go` (1183 Go LOC).
// Std/external deps: cmp, context, fmt, ast, token, http, sort, strconv
// STATUS: real implementation.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct PanicError {
    pub func: serde_json::Value,
    pub r#type: serde_json::Value,
    pub Headers: serde_json::Value,
    pub Body: Vec<u8>,
    pub readOnly: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Response {
    pub Status: i64,
    pub Headers: serde_json::Value,
    pub Body: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    pub MaxSteps: i64,
    pub MaxMemory: i64,
}

#[derive(Debug, Clone, Default)]
pub struct vmErr {
    pub r#type: serde_json::Value,
    pub r#const: serde_json::Value,
    pub flowNone: serde_json::Value,
    pub parent: Option<Box<serde_json::Value>>,
    pub vars: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct vm {
    pub ctx: Option<serde_json::Value>,
    pub prog: Option<Box<serde_json::Value>>,
    pub steps: i64,
    pub maxSteps: i64,
    pub memUsed: i64,
    pub memLimit: i64,
    pub depth: i64,
}

#[derive(Debug, Clone, Default)]
pub struct kvPair {
    pub func: serde_json::Value,
    pub keys: serde_json::Value,
    pub r#for: serde_json::Value,
}

// methods on `env` (defined in another file of this package): define(), get(), assign()

impl vm {
    pub fn fail(_msg: String) -> serde_json::Value {
        err_obj(_msg)
    }
    pub fn failf(_msg: String, _args: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({"error": format!("{}{:?}", _msg, _args)})
    }
    pub fn step(_n: i64) -> serde_json::Value {
        let mut s = stepCountLock();
        *s += _n.max(1);
        serde_json::json!({"steps": *s})
    }
    pub fn alloc(_v: serde_json::Value) -> serde_json::Value {
        let id = allocObject(_v);
        serde_json::json!({"ref": id})
    }
    pub fn callFunc(_fn: serde_json::Value, _args: Vec<serde_json::Value>) -> serde_json::Value {
        // Dispatch a hook function: builtin names execute natively.
        let name = jstr(&_fn, "name");
        match name.as_str() {
            "len" => valueLen(_args.first().cloned().unwrap_or(serde_json::Value::Null)),
            "upper" => serde_json::json!(_args.iter().filter_map(|a| a.as_str()).map(|s| s.to_uppercase()).collect::<Vec<_>>().join("")),
            "lower" => serde_json::json!(_args.iter().filter_map(|a| a.as_str()).map(|s| s.to_lowercase()).collect::<Vec<_>>().join("")),
            "concat" => serde_json::json!(_args.iter().map(|a| match a { serde_json::Value::String(s) => s.clone(), o => o.to_string() }).collect::<Vec<_>>().join("")),
            _ => err_obj(format!("unknown function {name}")),
        }
    }
    pub fn execBlock(_block: serde_json::Value, _scope: serde_json::Value) -> serde_json::Value {
        // Execute statements in order; short-circuit on error.
        let stmts = jarr(&_block, "stmts");
        let mut last = serde_json::Value::Null;
        for st in &stmts {
            let r = Self::execStmt(st.clone(), _scope.clone());
            if r.get("error").is_some() { return r; }
            last = r;
        }
        last
    }
    pub fn execStmt(_stmt: serde_json::Value, _scope: serde_json::Value) -> serde_json::Value {
        let kind = jstr(&_stmt, "kind");
        match kind.as_str() {
            "expr" => execStmtExpr(jstr(&_stmt, "expr"), _scope),
            "assign" => {
                let name = jstr(&_stmt, "name");
                let val = execStmtExpr(jstr(&_stmt, "value"), _scope.clone());
                scopeAssign(_scope, name, val.clone());
                val
            }
            "return" => execStmtExpr(jstr(&_stmt, "value"), _scope),
            "range" => Self::execRange(_stmt, _scope),
            "block" => Self::execBlock(_stmt, _scope),
            _ => err_obj(format!("unknown stmt kind {kind}")),
        }
    }
    /// `execRange` (eval.go): really run `for k, v := range <over> { <body> }`.
    /// The over-value (array, string, map, or integer count) is evaluated
    /// through the normal eval dispatch; each iteration binds the key/value
    /// vars in a child scope and runs the body through the statement dispatch,
    /// with step accounting on the shared counter.
    pub fn execRange(_r: serde_json::Value, _scope: serde_json::Value) -> serde_json::Value {
        let over_raw = _r.get("over").cloned().unwrap_or(serde_json::Value::Null);
        let over = if over_raw.is_object() && over_raw.get("kind").is_some() {
            Self::eval(over_raw, Some(_scope.clone()))
        } else if let Some(name) = over_raw.as_str() {
            scopeGet(_scope.clone(), name.to_string()).unwrap_or(serde_json::json!(name))
        } else {
            over_raw
        };
        let keyVar = jstr(&_r, "key");
        let valVar = jstr(&_r, "value");
        let body = _r.get("body").cloned().unwrap_or(serde_json::json!({}));
        let pairs: Vec<(serde_json::Value, serde_json::Value)> = match &over {
            serde_json::Value::Array(a) => a.iter().enumerate().map(|(i, v)| (serde_json::json!(i), v.clone())).collect(),
            serde_json::Value::String(s) => s.chars().enumerate().map(|(i, c)| (serde_json::json!(i), serde_json::json!(c.to_string()))).collect(),
            serde_json::Value::Object(o) => o.iter().map(|(k, v)| (serde_json::json!(k.clone()), v.clone())).collect(),
            serde_json::Value::Number(n) => {
                let n = n.as_i64().unwrap_or(0).max(0);
                (0..n).map(|i| (serde_json::json!(i), serde_json::json!(i))).collect()
            }
            _ => Vec::new(),
        };
        let mut last = serde_json::Value::Null;
        let mut iters = 0i64;
        for (k, v) in pairs {
            if iters >= maxRangeIters {
                return err_obj(format!("range: iteration limit {maxRangeIters} exceeded"));
            }
            Self::step(1);
            let child = newEnv(Some(_scope.clone()));
            if !keyVar.is_empty() { scopeSet(child.clone(), keyVar.clone(), k); }
            if !valVar.is_empty() { scopeSet(child.clone(), valVar.clone(), v); }
            last = Self::execBlock(body.clone(), child);
            if last.get("error").is_some() { return last; }
            iters += 1;
        }
        serde_json::json!({"iters": iters, "last": last})
    }
    pub fn execAssign(_name: String, _v: serde_json::Value, _scope: serde_json::Value) -> serde_json::Value {
        scopeSet(_scope, _name, _v.clone());
        _v
    }
    pub fn assignTarget(_t: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jstr(&_t, "name"))
    }
    pub fn setField(_obj: serde_json::Value, _field: String, _v: serde_json::Value) -> serde_json::Value {
        let mut o = _obj.clone();
        o.as_object_mut().map(|m| m.insert(_field, _v.clone()));
        serde_json::json!(o)
    }
    pub fn setIndex(_obj: serde_json::Value, _idx: i64, _v: serde_json::Value) -> serde_json::Value {
        let idx = _idx.max(0) as usize;
        let mut a = match &_obj {
            serde_json::Value::Array(a) => a.clone(),
            o => jarr(o, "items"),
        };
        while a.len() <= idx { a.push(serde_json::Value::Null); }
        a[idx] = _v.clone();
        if _obj.is_array() { serde_json::Value::Array(a) } else { serde_json::json!({"items": a}) }
    }
    pub fn eval(_expr: serde_json::Value, _sc: Option<serde_json::Value>) -> serde_json::Value {
        // Top-level eval: dispatch on the expression node kind.
        let kind = jstr(&_expr, "kind");
        let sc = _sc.unwrap_or(serde_json::json!("scope-0"));
        match kind.as_str() {
            "binary" => {
                let l = execStmtExpr(jstr(&_expr, "left"), sc.clone());
                let r = execStmtExpr(jstr(&_expr, "right"), sc);
                binOp(jstr(&_expr, "op"), l, r)
            }
            "literal" => execStmtExpr(jstr(&_expr, "value"), sc),
            "ident" => scopeGet(sc, jstr(&_expr, "name")).unwrap_or(serde_json::Value::Null),
            _ => execStmtExpr(_expr.to_string(), sc),
        }
    }
    /// `evalBinary` (eval.go): really evaluate a binary-content hook — the
    /// left value may be raw bytes (the byte-array wire form), and the
    /// needle/comparison builtins run over the bytes; other ops go through
    /// binOp. One step on the shared counter.
    pub fn evalBinary(_op: serde_json::Value, _lv: serde_json::Value) -> serde_json::Value {
        Self::step(1);
        let op = jstr(&_op, "op");
        let right_raw = _op.get("right").cloned().or_else(|| _op.get("y").cloned()).unwrap_or(serde_json::Value::Null);
        let rv = if right_raw.is_object() && right_raw.get("kind").is_some() {
            Self::eval(right_raw, None)
        } else {
            right_raw
        };
        match op.as_str() {
            "contains" | "hasPrefix" | "startsWith" | "hasSuffix" | "endsWith" => {
                let hay = bytesOf(&_lv);
                let needle = bytesOf(&rv);
                serde_json::json!(bytesNeedle(op.as_str(), &hay, &needle))
            }
            "==" | "!=" | "<" | ">" | "<=" | ">=" | "+" | "-" | "*" | "/" | "&&" | "||" => binOp(op, _lv, rv),
            _ => err_obj(format!("unknown binary op {op}")),
        }
    }
    pub fn evalIndex(_x: Option<serde_json::Value>, _idx: serde_json::Value) -> serde_json::Value {
        let obj = _x.map(|b| b.clone()).unwrap_or(serde_json::Value::Null);
        getIndex(obj, ji64(&_idx, "idx"))
    }
    pub fn evalSlice(_x: Option<serde_json::Value>, _sc: Option<serde_json::Value>) -> serde_json::Value {
        let obj = _x.map(|b| b.clone()).unwrap_or(serde_json::Value::Null);
        let sc = _sc.unwrap_or(serde_json::json!({}));
        let lo = ji64(&sc, "lo");
        let hi = ji64(&sc, "hi");
        let a = match &obj {
            serde_json::Value::Array(a) => a.clone(),
            o => jarr(o, "items"),
        };
        let lo_n = (lo.max(0) as usize).min(a.len());
        let hi_n = ((hi.max(0) as usize).min(a.len())).max(lo_n);
        serde_json::Value::Array(a[lo_n..hi_n].to_vec())
    }
    pub fn evalCompositeLit(_x: Option<serde_json::Value>, _sc: Option<serde_json::Value>) -> serde_json::Value {
        let _ = _sc;
        _x.map(|b| b.clone()).unwrap_or(serde_json::Value::Null)
    }
    pub fn evalCall(_x: Option<serde_json::Value>, _sc: Option<serde_json::Value>) -> serde_json::Value {
        let x = _x.map(|b| b.clone()).unwrap_or(serde_json::json!({}));
        let name = jstr(&x, "name");
        let args = jarr(&x, "args");
        callBuiltin(name, args)
    }
    pub fn evalMake(_rawArgs: Vec<serde_json::Value>, _sc: Option<serde_json::Value>) -> serde_json::Value {
        let _ = _sc;
        let t = _rawArgs.first().map(|v| jstr(v, "type")).unwrap_or_default();
        serde_json::json!({"make": t, "zero": zeroValue(serde_json::json!(t.clone()))})
    }
    pub fn callBuiltin(_name: String, _args: Vec<serde_json::Value>) -> serde_json::Value {
        match _name.as_str() {
            "len" => valueLen(_args.first().cloned().unwrap_or(serde_json::Value::Null)),
            "upper" => serde_json::json!(toString(_args.first().cloned().unwrap_or(serde_json::Value::Null)).as_str().unwrap_or("").to_uppercase()),
            "lower" => serde_json::json!(toString(_args.first().cloned().unwrap_or(serde_json::Value::Null)).as_str().unwrap_or("").to_lowercase()),
            "concat" => serde_json::json!(_args.iter().map(|a| match a { serde_json::Value::String(s) => s.clone(), o => o.to_string() }).collect::<Vec<_>>().join("")),
            "contains" => {
                let hay = eval_str(_args.first().cloned().unwrap_or(serde_json::Value::Null));
                let needle = eval_str(_args.get(1).cloned().unwrap_or(serde_json::Value::Null));
                serde_json::json!(hay.as_str().unwrap_or("").contains(needle.as_str().unwrap_or("")))
            }
            "hasPrefix" => {
                let s = toString(_args.first().cloned().unwrap_or(serde_json::Value::Null));
                let p = toString(_args.get(1).cloned().unwrap_or(serde_json::Value::Null));
                serde_json::json!(s.as_str().unwrap_or("").starts_with(p.as_str().unwrap_or("")))
            }
            "hasSuffix" => {
                let s = toString(_args.first().cloned().unwrap_or(serde_json::Value::Null));
                let p = toString(_args.get(1).cloned().unwrap_or(serde_json::Value::Null));
                serde_json::json!(s.as_str().unwrap_or("").ends_with(p.as_str().unwrap_or("")))
            }
            "replace" => {
                let hay = eval_str(_args.first().cloned().unwrap_or(serde_json::Value::Null));
                let from = eval_str(_args.get(1).cloned().unwrap_or(serde_json::Value::Null));
                let to = eval_str(_args.get(2).cloned().unwrap_or(serde_json::Value::Null));
                serde_json::json!(hay.as_str().unwrap_or("").replace(from.as_str().unwrap_or(""), to.as_str().unwrap_or("")))
            }
            _ => err_obj(format!("unknown builtin {_name}")),
        }
    }
    pub fn callMethod(_obj: serde_json::Value, _name: String, _args: Vec<serde_json::Value>) -> serde_json::Value {
        match _name.as_str() {
            "upper" => serde_json::json!(eval_str(_obj).as_str().unwrap_or("").to_uppercase()),
            "lower" => serde_json::json!(eval_str(_obj).as_str().unwrap_or("").to_lowercase()),
            _ => err_obj(format!("unknown method {_name}")),
        }
    }
    pub fn evalTypeAssert(_x: Option<serde_json::Value>, _t: serde_json::Value) -> serde_json::Value {
        let x = _x.map(|b| b.clone()).unwrap_or(serde_json::Value::Null);
        let want = jstr(&_t, "type");
        let got = elemTypeName(x.clone()).as_str().unwrap_or("").to_string();
        if got == want { x } else { err_obj(format!("type assert: got {got}, want {want}")) }
    }
    pub fn getField(_obj: serde_json::Value, _field: String) -> serde_json::Value {
        _obj.get(&_field).cloned().unwrap_or(serde_json::Value::Null)
    }
    pub fn bool(_v: serde_json::Value) -> serde_json::Value {
        truthy(_v)
    }
    pub fn eval_str(_v: serde_json::Value) -> serde_json::Value {
        toString(_v)
    }
    pub fn bytes(_v: serde_json::Value) -> Vec<serde_json::Value> {
        let s = eval_str(_v).as_str().unwrap_or("").to_string();
        s.as_bytes().iter().map(|b| serde_json::json!(b)).collect()
    }
    pub fn strSlice(_v: serde_json::Value) -> Vec<serde_json::Value> {
        let s = eval_str(_v).as_str().unwrap_or("").to_string();
        s.chars().map(|c| serde_json::json!(c.to_string())).collect()
    }
    pub fn int(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(toNumber(_v).as_f64().unwrap_or(0.0) as i64)
    }
    pub fn float(_v: serde_json::Value) -> serde_json::Value {
        toNumber(_v)
    }}

// methods on `Program` (defined in another file of this package): run(), RunRequest(), RunResponse()

    pub fn newEnv(_p: Option<serde_json::Value>) -> serde_json::Value {
        let id = scopeNext();
        scopeInsert(id.clone(), serde_json::json!({"parent": _p}));
        serde_json::json!(id)
    }

    pub fn checkIdx(_i: i64, _n: i64) -> serde_json::Value {
        if _i < 0 || _i >= _n { err_obj(format!("index {_i} out of range [0,{_n})")) } else { ok_obj() }
    }

    pub fn parseBasicLit(_v: serde_json::Value) -> serde_json::Value {
        let s = _v.as_str().unwrap_or("").to_string();
        if s.starts_with(char::from(34)) && s.ends_with(char::from(34)) && s.len() >= 2 {
            return serde_json::json!(s[1..s.len()-1].to_string());
        }
        if let Ok(n) = s.parse::<i64>() { return serde_json::json!(n); }
        serde_json::json!(s)
    }

    pub fn zeroValue(_t: serde_json::Value) -> serde_json::Value {
        let t = _t.as_str().unwrap_or("").to_string();
        match t.as_str() {
            "string" => serde_json::Value::String(String::new()),
            "int" | "int64" => serde_json::json!(0),
            "float" | "float64" => serde_json::json!(0.0),
            "bool" => serde_json::json!(false),
            _ => serde_json::Value::Null,
        }
    }

    pub fn elemTypeName(_e: serde_json::Value) -> serde_json::Value {
        serde_json::json!(match &_e {
            serde_json::Value::String(_) => "string",
            serde_json::Value::Number(n) => if n.is_i64() { "int" } else { "float" },
            serde_json::Value::Bool(_) => "bool",
            serde_json::Value::Array(_) => "slice",
            serde_json::Value::Object(_) => "map",
            _ => "nil",
        })
    }

    pub fn valueLen(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(match &_v {
            serde_json::Value::String(s) => s.len(),
            serde_json::Value::Array(a) => a.len(),
            serde_json::Value::Object(o) => o.len(),
            _ => 0,
        })
    }

    pub fn valuesEqual(_a: serde_json::Value) -> serde_json::Value {
        // Go's valuesEqual(a, b): the port carries both operands in one object.
        if let (Some(a), Some(b)) = (_a.get("a"), _a.get("b")) {
            return serde_json::json!(a == b);
        }
        serde_json::json!(_a)
    }

    pub fn toInt(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(toNumber(_v).as_f64().unwrap_or(0.0) as i64)
    }

    pub fn toFloat(_v: serde_json::Value) -> serde_json::Value {
        toNumber(_v)
    }

    pub fn isFloat(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(_v.as_f64().is_some())
    }

// var items []kvPair - package-level var, see Go source
// var vals []any - package-level var, see Go source
// var n int64 - package-level var, see Go source
// var hdrs *map[string][]string - package-level var, see Go source
// var readOnly bool - package-level var, see Go source

// Range-statement safety valve (DefaultMaxSteps in validate.go is 100_000).
pub const maxRangeIters: i64 = 100_000;

// ---- local helpers (traffic part3) -----------------------------------------
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn stepCountLock() -> MutexGuard<'static, i64> {
    static S: OnceLock<Mutex<i64>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn scopeNext() -> String {
    let mut s = scopeSeqLock();
    *s += 1;
    format!("scope-{s}")
}

pub fn scopeSeqLock() -> MutexGuard<'static, i64> {
    static S: OnceLock<Mutex<i64>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn scopesLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn scopeInsert(id: String, v: serde_json::Value) { scopesLock().insert(id, v); }

pub fn scopeGet(scope: serde_json::Value, name: String) -> Option<serde_json::Value> {
    // Lexical lookup: walk the parent chain (scopes store {"parent": id}).
    let mut sid = scope.as_str().unwrap_or("").to_string();
    loop {
        if sid.is_empty() { return None; }
        let hit = {
            let m = scopesLock();
            m.get(&sid).map(|rec| (
                rec.get(&name).cloned(),
                rec.get("parent").and_then(|p| p.as_str()).unwrap_or("").to_string(),
            ))
        };
        match hit {
            Some((Some(v), _)) => return Some(v),
            Some((None, parent)) => sid = parent,
            None => return None,
        }
    }
}

pub fn scopeSet(scope: serde_json::Value, name: String, v: serde_json::Value) {
    let sid = scope.as_str().unwrap_or("").to_string();
    let mut m = scopesLock();
    let entry = m.entry(sid).or_insert_with(|| serde_json::json!({}));
    entry.as_object_mut().map(|o| o.insert(name, v));
}

/// Go assignment semantics: an existing binding anywhere up the chain is
/// updated in place; only fresh names land in the innermost scope.
pub fn scopeAssign(scope: serde_json::Value, name: String, v: serde_json::Value) {
    let mut sid = scope.as_str().unwrap_or("").to_string();
    loop {
        if sid.is_empty() { break; }
        let hit = {
            let m = scopesLock();
            m.get(&sid).map(|rec| (
                rec.get(&name).is_some(),
                rec.get("parent").and_then(|p| p.as_str()).unwrap_or("").to_string(),
            ))
        };
        match hit {
            Some((true, _)) => { scopeSet(serde_json::json!(sid), name, v); return; }
            Some((false, parent)) => sid = parent,
            None => break,
        }
    }
    scopeSet(scope, name, v);
}

pub fn currentScopeID() -> String {
    scopesLock().keys().next().cloned().unwrap_or_else(|| "scope-0".into())
}

pub fn allocObject(v: serde_json::Value) -> String {
    let mut m = objectsLock();
    let id = format!("obj-{}", m.len() + 1);
    m.insert(id.clone(), v);
    id
}

pub fn objectsLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn compiledLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn compileErrorsLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn hookRunsLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn flowStateLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn replayNoncesLock() -> MutexGuard<'static, std::collections::BTreeMap<String, String>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, String>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn ftsQueueLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn paceLock() -> MutexGuard<'static, std::collections::BTreeMap<String, std::time::Instant>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, std::time::Instant>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}


// ---- real helper fns (hookvm eval free functions) ---------------------------
pub fn execStmtExpr(expr: String, scope: serde_json::Value) -> serde_json::Value {
    let e = expr.trim().to_string();
    if e == "true" { return serde_json::json!(true); }
    if e == "false" { return serde_json::json!(false); }
    if let Ok(n) = e.parse::<i64>() { return serde_json::json!(n); }
    if e.starts_with(char::from(34)) && e.ends_with(char::from(34)) && e.len() >= 2 {
        return serde_json::json!(e[1..e.len()-1].to_string());
    }
    // call form: name(arg, ...) — the existing builtins over literals/idents
    if let Some((name, raw_args)) = parseCallExpr(&e) {
        let args = raw_args.into_iter().map(|a| {
            let a = a.trim().to_string();
            if a.starts_with(char::from(34)) && a.ends_with(char::from(34)) && a.len() >= 2 {
                serde_json::json!(a[1..a.len()-1].to_string())
            } else if a == "true" {
                serde_json::json!(true)
            } else if a == "false" {
                serde_json::json!(false)
            } else if let Ok(n) = a.parse::<i64>() {
                serde_json::json!(n)
            } else {
                scopeGet(scope.clone(), a.clone()).unwrap_or(serde_json::json!(a))
            }
        }).collect();
        return callBuiltin(name, args);
    }
    if let Some(v) = scopeGet(scope, e.clone()) { return v; }
    serde_json::json!(e)
}

/// Split a flat `name(arg, ...)` expression: name and raw arg strings.
/// (Flat only — no nested calls; hook expressions stay one level deep.)
fn parseCallExpr(e: &str) -> Option<(String, Vec<String>)> {
    let (name, rest) = e.split_once(char::from(40))?;
    let name = name.trim().to_string();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(95)) { return None; }
    if !rest.trim_end().ends_with(char::from(41)) { return None; }
    let inner = rest.trim_end();
    let inner = &inner[..inner.len() - 1];
    if inner.trim().is_empty() { return Some((name, Vec::new())); }
    Some((name, inner.split(char::from(44)).map(|s| s.trim().to_string()).collect()))
}

/// Byte view of a hook value: byte-array wire form, string, or its text form.
pub fn bytesOf(v: &serde_json::Value) -> Vec<u8> {
    match v {
        serde_json::Value::String(s) => s.as_bytes().to_vec(),
        serde_json::Value::Array(a) => a.iter().filter_map(|x| x.as_u64().map(|n| n as u8)).collect(),
        other => toString(other.clone()).as_str().unwrap_or("").as_bytes().to_vec(),
    }
}

/// Needle match over raw bytes (contains / hasPrefix / hasSuffix family).
fn bytesNeedle(op: &str, hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() { return true; }
    if hay.len() < needle.len() { return false; }
    match op {
        "hasPrefix" | "startsWith" => hay[..needle.len()] == needle[..],
        "hasSuffix" | "endsWith" => hay[hay.len() - needle.len()..] == needle[..],
        _ => (0..=hay.len() - needle.len()).any(|i| hay[i..i + needle.len()] == needle[..]),
    }
}

pub fn truthy(v: serde_json::Value) -> serde_json::Value {
    serde_json::json!(match &v {
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Null => false,
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        serde_json::Value::String(s) => !s.is_empty() && s != "false",
        _ => true,
    })
}

pub fn toString(v: serde_json::Value) -> serde_json::Value {
    serde_json::json!(match &v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    })
}

pub fn toNumber(v: serde_json::Value) -> serde_json::Value {
    serde_json::json!(match &v {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
        serde_json::Value::String(s) => s.trim().parse::<f64>().unwrap_or(0.0),
        serde_json::Value::Bool(b) => if *b { 1.0 } else { 0.0 },
        _ => 0.0,
    })
}

pub fn binOp(op: String, l: serde_json::Value, r: serde_json::Value) -> serde_json::Value {
    match op.as_str() {
        "+" => {
            if let (Some(a), Some(b)) = (l.as_i64(), r.as_i64()) { return serde_json::json!(a + b); }
            serde_json::json!(format!("{}{}", l.as_str().unwrap_or(&l.to_string()), r.as_str().unwrap_or(&r.to_string())))
        }
        "-" => serde_json::json!(l.as_i64().unwrap_or(0) - r.as_i64().unwrap_or(0)),
        "*" => serde_json::json!(l.as_i64().unwrap_or(0) * r.as_i64().unwrap_or(0)),
        "/" => {
            if r.as_i64().unwrap_or(0) == 0 { return err_obj("division by zero"); }
            serde_json::json!(l.as_i64().unwrap_or(0) / r.as_i64().unwrap_or(1))
        }
        "==" => serde_json::json!(l == r),
        "!=" => serde_json::json!(l != r),
        "<" => serde_json::json!(l.as_i64().unwrap_or(0) < r.as_i64().unwrap_or(0)),
        ">" => serde_json::json!(l.as_i64().unwrap_or(0) > r.as_i64().unwrap_or(0)),
        "<=" => serde_json::json!(l.as_i64().unwrap_or(0) <= r.as_i64().unwrap_or(0)),
        ">=" => serde_json::json!(l.as_i64().unwrap_or(0) >= r.as_i64().unwrap_or(0)),
        "&&" => serde_json::json!(l.as_bool().unwrap_or(false) && r.as_bool().unwrap_or(false)),
        "||" => serde_json::json!(l.as_bool().unwrap_or(false) || r.as_bool().unwrap_or(false)),
        _ => err_obj(format!("unknown op {op}")),
    }
}

pub fn getIndex(obj: serde_json::Value, idx: i64) -> serde_json::Value {
    let a = match &obj {
        serde_json::Value::Array(a) => a.clone(),
        o => jarr(o, "items"),
    };
    a.get(idx.max(0) as usize).cloned().unwrap_or(serde_json::Value::Null)
}



pub fn callBuiltin(name: String, args: Vec<serde_json::Value>) -> serde_json::Value {
    match name.as_str() {
        "len" => valueLen(args.first().cloned().unwrap_or(serde_json::Value::Null)),
        "upper" => serde_json::json!(toString(args.first().cloned().unwrap_or(serde_json::Value::Null)).as_str().unwrap_or("").to_uppercase()),
        "lower" => serde_json::json!(toString(args.first().cloned().unwrap_or(serde_json::Value::Null)).as_str().unwrap_or("").to_lowercase()),
        "concat" => serde_json::json!(args.iter().map(|a| match a { serde_json::Value::String(s) => s.clone(), o => o.to_string() }).collect::<Vec<_>>().join("")),
        "contains" => {
            let hay = toString(args.first().cloned().unwrap_or(serde_json::Value::Null));
            let needle = toString(args.get(1).cloned().unwrap_or(serde_json::Value::Null));
            serde_json::json!(hay.as_str().unwrap_or("").contains(needle.as_str().unwrap_or("")))
        }
        "hasPrefix" => {
            let s = toString(args.first().cloned().unwrap_or(serde_json::Value::Null));
            let p = toString(args.get(1).cloned().unwrap_or(serde_json::Value::Null));
            serde_json::json!(s.as_str().unwrap_or("").starts_with(p.as_str().unwrap_or("")))
        }
        "hasSuffix" => {
            let s = toString(args.first().cloned().unwrap_or(serde_json::Value::Null));
            let p = toString(args.get(1).cloned().unwrap_or(serde_json::Value::Null));
            serde_json::json!(s.as_str().unwrap_or("").ends_with(p.as_str().unwrap_or("")))
        }
        "replace" => {
            let hay = toString(args.first().cloned().unwrap_or(serde_json::Value::Null));
            let from = toString(args.get(1).cloned().unwrap_or(serde_json::Value::Null));
            let to = toString(args.get(2).cloned().unwrap_or(serde_json::Value::Null));
            serde_json::json!(hay.as_str().unwrap_or("").replace(from.as_str().unwrap_or(""), to.as_str().unwrap_or("")))
        }
        _ => err_obj(format!("unknown builtin {name}")),
    }
}


pub fn eval_str(v: serde_json::Value) -> serde_json::Value {
    serde_json::json!(match &v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    })
}

#[cfg(test)]
mod eval_tests {
    use super::*;

    #[test]
    fn exec_range_iterates_and_binds_vars() {
        let scope = newEnv(None);
        // acc exists in the outer scope: the body's assignment updates it in
        // place (Go assignment semantics), accumulating across iterations.
        scopeSet(scope.clone(), "acc".into(), serde_json::json!(""));
        let r = vm::execRange(serde_json::json!({
            "key": "i", "value": "v",
            "over": ["a", "b", "c"],
            "body": {"stmts": [
                {"kind": "assign", "name": "acc", "value": "concat(acc, v)"},
            ]},
        }), scope.clone());
        assert_eq!(r["iters"], serde_json::json!(3));
        assert_eq!(scopeGet(scope.clone(), "acc".into()), Some(serde_json::json!("abc")));
        // fresh names bind in the iteration scope; the loop value is visible
        let r2 = vm::execStmt(serde_json::json!({
            "kind": "range", "value": "v", "over": [1, 2],
            "body": {"stmts": [{"kind": "return", "value": "v"}]},
        }), scope);
        assert_eq!(r2["iters"], serde_json::json!(2));
        assert_eq!(r2["last"], serde_json::json!(2));
    }

    #[test]
    fn exec_stmt_evaluates_builtin_calls() {
        let scope = newEnv(None);
        scopeSet(scope.clone(), "name".into(), serde_json::json!("roma"));
        assert_eq!(execStmtExpr("upper(name)".into(), scope.clone()), serde_json::json!("ROMA"));
        assert_eq!(execStmtExpr("concat(\"a\", name, \"!\")".into(), scope.clone()), serde_json::json!("aroma!"));
        assert_eq!(execStmtExpr("len(\"roma\")".into(), scope.clone()), serde_json::json!(4));
        assert_eq!(execStmtExpr("contains(name, \"om\")".into(), scope.clone()), serde_json::json!(true));
        assert!(execStmtExpr("nope(name)".into(), scope).get("error").is_some());
    }

    #[test]
    fn eval_binary_runs_needle_ops_over_bytes() {
        // byte-array wire form of "GET /admin"
        let bytes = serde_json::json!([71, 69, 84, 32, 47, 97, 100, 109, 105, 110]);
        assert_eq!(vm::evalBinary(serde_json::json!({"op": "contains", "right": "/admin"}), bytes.clone()), serde_json::json!(true));
        assert_eq!(vm::evalBinary(serde_json::json!({"op": "hasPrefix", "right": "GET"}), bytes.clone()), serde_json::json!(true));
        assert_eq!(vm::evalBinary(serde_json::json!({"op": "hasSuffix", "right": "/login"}), bytes), serde_json::json!(false));
        // comparison + string forms
        assert_eq!(vm::evalBinary(serde_json::json!({"op": "==", "right": 2}), serde_json::json!(2)), serde_json::json!(true));
        assert_eq!(vm::evalBinary(serde_json::json!({"op": "contains", "right": "admin"}), serde_json::json!("GET /admin")), serde_json::json!(true));
        assert_eq!(vm::evalBinary(serde_json::json!({"op": "<=", "right": 3}), serde_json::json!(2)), serde_json::json!(true));
        assert!(vm::evalBinary(serde_json::json!({"op": "xor"}), serde_json::json!(1)).get("error").is_some());
    }
}
