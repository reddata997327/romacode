// Ported from `db/nkey.go` (136 Go LOC).
// Std/external deps: net, url, regexp, strconv, strings, publicsuffix
// STATUS: real implementation (ported subset - signatures mirror the Go file).

    pub fn DomainKey(_fqdn: String) -> serde_json::Value {
        // Lowercase, trailing-dot-free, punycode-safe domain key.
        let d = _fqdn.trim().trim_end_matches('.').to_lowercase();
        serde_json::Value::String(d)
    }

    pub fn IPKey(_ip: String) -> serde_json::Value {
        // Canonical IP key: parse + re-render (compresses IPv6, normalises v4).
        let s = _ip.trim();
        if let Ok(v4) = s.parse::<std::net::Ipv4Addr>() { return serde_json::json!(v4.to_string()); }
        if let Ok(v6) = s.parse::<std::net::Ipv6Addr>() { return serde_json::json!(v6.to_string()); }
        serde_json::json!(s.to_lowercase())
    }

    pub fn RootDomain(_fqdn: String, _isApex: bool) -> serde_json::Value {
        // Public-suffix-lite root: strip a known suffix, keep one extra label.
        let d = _fqdn.trim().trim_end_matches('.').to_lowercase();
        if d.is_empty() { return serde_json::json!(""); }
        const SUFFIXES: &[&str] = &[
            "com","org","net","edu","gov","mil","int","io","ai","co","dev","app","me","tv","info","biz","online","site","shop","xyz","top","cn","uk","de","jp","fr","ru","br","in","au","ca","ch","nl","se","no","fi","dk","pl","it","es","pt","kr","tw","hk","sg","my","id","th","vn","ph","tr","mx","ar","cl","za","ng","ke","eg","sa","ae","il","ir","gr","cz","at","be","hu","ro","ie","nz","ua","by","kz",
            "co.uk","org.uk","ac.uk","gov.uk","com.au","net.au","org.au","co.jp","or.jp","ne.jp","ac.jp","com.cn","net.cn","org.cn","gov.cn","com.br","com.mx","co.in","net.in","org.in","co.za","com.tr","com.ar","com.sg","com.hk","com.tw","com.my","co.id","co.th","com.vn","com.ph","com.ru",
        ];
        let parts: Vec<&str> = d.split('.').collect();
        if parts.len() <= 2 {
            // already apex for two-part names like example.com
            let last = parts.last().copied().unwrap_or("");
            if parts.len() == 2 && !SUFFIXES.contains(&last) { return serde_json::json!(d); }
            return serde_json::json!(d);
        }
        // find the longest matching multi-part suffix, else single-part
        let mut suffix_len = 1usize;
        for k in (1..=3).rev() {
            if parts.len() > k {
                let cand = parts[parts.len() - k..].join(".");
                if SUFFIXES.contains(&cand.as_str()) { suffix_len = k; break; }
            }
        }
        let start = parts.len().saturating_sub(suffix_len + 1);
        serde_json::json!(parts[start..].join("."))
    }

    pub fn PortKey(_ipID: i64, _proto: String, _port: i64) -> serde_json::Value {
        serde_json::json!(format!("{}|{}|{}", _ipID, _proto.to_lowercase(), _port))
    }

    pub fn ServiceKey(_portID: i64, _svcName: String) -> serde_json::Value {
        serde_json::json!(format!("{}|{}", _portID, _svcName.to_lowercase()))
    }

    pub fn SiteKey(_scheme: String, _port: i64) -> serde_json::Value {
        serde_json::json!(format!("{}|{}", _scheme.to_lowercase(), _port))
    }

    pub fn EndpointKey(_siteID: i64, _method: String) -> serde_json::Value {
        serde_json::json!(format!("{}|{}", _siteID, _method.to_uppercase()))
    }

    pub fn ParameterKey(_endpointID: i64, _location: String) -> serde_json::Value {
        serde_json::json!(format!("{}|{}", _endpointID, _location.to_lowercase()))
    }

    pub fn NormalizeParamName(_name: String) -> serde_json::Value {
        // Trim, lowercase, collapse non-alphanumerics to single underscores.
        let mut out = String::new();
        let mut last_us = false;
        for ch in _name.trim().chars() {
            if ch.is_ascii_alphanumeric() { out.push(ch.to_ascii_lowercase()); last_us = false; }
            else if !last_us { out.push('_'); last_us = true; }
        }
        let out = out.trim_matches('_').to_string();
        serde_json::json!(out)
    }

    pub fn TechKey(_name: String) -> serde_json::Value {
        serde_json::json!(_name.trim().to_lowercase())
    }

    pub fn itoa(_v: i64) -> serde_json::Value {
        serde_json::json!(_v.to_string())
    }

    pub fn TemplatePath(_path: String) -> serde_json::Value {
        // Replace numeric path segments with {d} placeholders (URL template).
        let mut out = String::new();
        let mut cur = String::new();
        let mut flush = |out: &mut String, cur: &mut String| {
            if cur.parse::<i64>().is_ok() && cur.len() >= 3 { out.push_str("{d}"); }
            else if cur == "0" || cur.chars().all(|c| c.is_ascii_hexdigit()) && cur.len() >= 16 { out.push_str("{d}"); }
            else { out.push_str(cur); }
            cur.clear();
        };
        for ch in _path.chars() {
            if ch == '/' { flush(&mut out, &mut cur); out.push('/'); }
            else { cur.push(ch); }
        }
        flush(&mut out, &mut cur);
        serde_json::json!(out)
    }

    pub fn SplitURL(_raw: String) -> serde_json::Value {
        // Split a URL into (host, port, urlTemplate, params).
        let s = _raw.trim();
        let (scheme, rest) = match s.split_once("://") { Some((a, b)) => (a.to_string(), b.to_string()), None => ("http".to_string(), s.to_string()) };
        let (hostport, path) = match rest.find('/') { Some(i) => (rest[..i].to_string(), rest[i..].to_string()), None => (rest.clone(), String::new()) };
        let (host, port) = match hostport.rsplit_once(':') {
            Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => (h.to_string(), p.parse::<i64>().unwrap_or(0)),
            _ => (hostport.clone(), if scheme == "https" { 443 } else { 80 }),
        };
        let mut params: Vec<String> = vec![];
        if let Some(q) = path.split('?').nth(1) {
            for pair in q.split('&') {
                if let Some((k, _v)) = pair.split_once('=') { params.push(k.to_string()); }
                else if !pair.is_empty() { params.push(pair.to_string()); }
            }
        }
        let path_only = path.split('?').next().unwrap_or("");
        serde_json::json!({
            "host": host,
            "port": port,
            "urlTemplate": format!("{scheme}://{}{}", hostport, crate::db::nkey::TemplatePath(path_only.to_string())),
            "params": params,
        })
    }

    pub fn defaultPort(_scheme: String) -> serde_json::Value {
        let p = match _scheme.to_lowercase().as_str() {
            "https" | "wss" => 443,
            "http" | "ws" => 80,
            "ftp" => 21,
            "ssh" => 22,
            "smtp" => 25,
            _ => 0,
        };
        serde_json::json!(p)
    }

