//! httpx — HTTP engine over ureq: fetch with redirect chains, link/form/asset
//! extraction, robots/sitemap, directory brute-force, JSON probe.

use std::collections::BTreeSet;
use std::io::Read;
use std::time::Duration;

pub struct Resp {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub final_url: String,
    pub redirect_chain: Vec<String>,
    pub elapsed_ms: u128,
    pub body_bytes: usize,
    pub content_type: String,
}

impl Resp {
    pub fn header(&self, name: &str) -> Option<&str> {
        let n = name.to_lowercase();
        self.headers.iter().find(|(k, _)| k.to_lowercase() == n).map(|(_, v)| v.as_str())
    }
}

pub const UA: &str = "rtools/0.1 (authorized-engagement)";

fn agent(timeout_ms: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(timeout_ms.max(300)))
        .timeout(Duration::from_secs(15))
        .user_agent(UA)
        .build()
}

/// GET a URL, tracking redirects.
pub fn get(url: &str, timeout_ms: u64) -> Result<Resp, String> {
    let start = std::time::Instant::now();
    let a = agent(timeout_ms);
    let chain = Vec::new();
    let resp = match a.get(url).call() {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => return Ok(convert(code, r, url, chain, start)),
        Err(e) => return Err(e.to_string()),
    };
    Ok(convert(resp.status(), resp, url, chain, start))
}

fn convert(status: u16, resp: ureq::Response, url: &str, mut chain: Vec<String>, start: std::time::Instant) -> Resp {
    let mut headers = Vec::new();
    for k in resp.headers_names() {
        if let Some(v) = resp.header(&k) {
            headers.push((k.clone(), v.to_string()));
        }
    }
    let final_url = resp.get_url().to_string();
    if final_url != url { chain.push(final_url.clone()); }
    let ctype = resp.header("content-type").unwrap_or("").to_string();
    let mut body = String::new();
    let mut reader = resp.into_reader().take(4 * 1024 * 1024);
    let _ = reader.read_to_string(&mut body);
    let n = body.len();
    Resp {
        status,
        headers,
        body,
        final_url,
        redirect_chain: chain,
        elapsed_ms: start.elapsed().as_millis(),
        body_bytes: n,
        content_type: ctype,
    }
}

/// POST a JSON body.
pub fn post_json(url: &str, body: &str, timeout_ms: u64) -> Result<Resp, String> {
    let start = std::time::Instant::now();
    let a = agent(timeout_ms);
    let resp = match a.post(url)
        .set("Content-Type", "application/json")
        .send_string(body)
    {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => return Ok(convert(code, r, url, vec![], start)),
        Err(e) => return Err(e.to_string()),
    };
    Ok(convert(resp.status(), resp, url, vec![], start))
}

/// POST a form body (application/x-www-form-urlencoded).
pub fn post_form(url: &str, body: &str, timeout_ms: u64) -> Result<Resp, String> {
    let start = std::time::Instant::now();
    let a = agent(timeout_ms);
    let resp = match a.post(url)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .send_string(body)
    {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => return Ok(convert(code, r, url, vec![], start)),
        Err(e) => return Err(e.to_string()),
    };
    Ok(convert(resp.status(), resp, url, vec![], start))
}

/// Raw request with arbitrary method.
pub fn request(method: &str, url: &str, headers: &[(&str, &str)], timeout_ms: u64) -> Result<Resp, String> {
    let start = std::time::Instant::now();
    let a = agent(timeout_ms);
    let m: ureq::Request = a.request(method, url);
    let mut m = m;
    for (k, v) in headers {
        m = m.set(k, v);
    }
    let resp = match m.call() {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => return Ok(convert(code, r, url, vec![], start)),
        Err(e) => return Err(e.to_string()),
    };
    Ok(convert(resp.status(), resp, url, vec![], start))
}

// ---------- extraction ----------

/// Extract href/src/action/url-style links from an HTML-ish body.
pub fn extract_links(body: &str, base: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for marker in ["href=\"", "href='", "src=\"", "src='", "action=\"", "action='", "data-url=\"", "content=\""] {
        for seg in body.split(marker).skip(1) {
            let end = seg.find(['"', '\'']).unwrap_or(0);
            let link = &seg[..end];
            if link.is_empty() || link.starts_with('#') || link.starts_with("javascript:") || link.starts_with("data:") || link.starts_with("mailto:") {
                continue;
            }
            out.insert(crate::netx::join_url(base, link));
            if out.len() >= 2000 { break; }
        }
    }
    out.into_iter().collect()
}

/// Extract <script src> urls.
pub fn extract_scripts(body: &str, base: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lower = body.to_lowercase();
    let mut idx = 0;
    while let Some(p) = lower[idx..].find("<script") {
        let start = idx + p;
        let end_tag = lower[start..].find('>').map(|i| start + i).unwrap_or(body.len());
        let tag = &body[start..end_tag.min(body.len())];
        if let Some(v) = crate::netx::tag_attr(tag, "src") {
            out.push(crate::netx::join_url(base, &v));
        }
        idx = end_tag;
        if out.len() > 500 { break; }
    }
    out
}

pub struct Form {
    pub action: String,
    pub method: String,
    pub inputs: Vec<(String, String)>, // (name, type)
}

/// Extract <form> blocks with their inputs.
pub fn extract_forms(body: &str, base: &str) -> Vec<Form> {
    let mut forms = Vec::new();
    let lower = body.to_lowercase();
    let mut idx = 0;
    while let Some(p) = lower[idx..].find("<form") {
        let start = idx + p;
        let end_tag = lower[start..].find('>').map(|i| start + i).unwrap_or(start + 5);
        let open_tag = &body[start..end_tag.min(body.len())];
        let close = lower[end_tag..].find("</form>").map(|i| end_tag + i).unwrap_or(body.len().min(end_tag + 4000));
        let inner = &body[end_tag..close];
        let action = crate::netx::tag_attr(open_tag, "action").unwrap_or_default();
        let method = crate::netx::tag_attr(open_tag, "method").unwrap_or_else(|| "get".into()).to_lowercase();
        let mut inputs = Vec::new();
        let li = inner.to_lowercase();
        let mut j = 0;
        while let Some(q) = li[j..].find("<input") {
            let istart = j + q;
            let iend = li[istart..].find('>').map(|k| istart + k).unwrap_or(istart + 6);
            let tag = &inner[istart..iend.min(inner.len())];
            let name = crate::netx::tag_attr(tag, "name").unwrap_or_default();
            let ty = crate::netx::tag_attr(tag, "type").unwrap_or_else(|| "text".into());
            if !name.is_empty() { inputs.push((name, ty)); }
            j = iend;
            if inputs.len() > 40 { break; }
        }
        forms.push(Form { action: crate::netx::join_url(base, &action), method, inputs });
        idx = end_tag;
        if forms.len() > 50 { break; }
    }
    forms
}

/// Extract HTML comments.
pub fn extract_comments(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut idx = 0;
    while let Some(p) = body[idx..].find("<!--") {
        let s = idx + p + 4;
        let Some(e) = body[s..].find("-->") else { break };
        let c = body[s..s + e].trim().to_string();
        if !c.is_empty() { out.push(c.chars().take(200).collect()); }
        idx = s + e;
        if out.len() > 100 { break; }
    }
    out
}

/// Fetch robots.txt and return rule lines + sitemap hints.
pub fn robots(host_base: &str, timeout_ms: u64) -> (Vec<String>, Vec<String>) {
    let mut rules = Vec::new();
    let mut sitemaps = Vec::new();
    if let Ok(r) = get(&format!("{host_base}/robots.txt"), timeout_ms) {
        if r.status == 200 {
            for line in r.body.lines() {
                let l = line.trim();
                if l.to_lowercase().starts_with("sitemap:") {
                    sitemaps.push(l["sitemap:".len()..].trim().to_string());
                } else if !l.is_empty() && !l.starts_with('#') {
                    rules.push(l.to_string());
                }
            }
        }
    }
    (rules, sitemaps)
}

/// Fetch a sitemap and extract <loc> urls.
pub fn sitemap_urls(url: &str, timeout_ms: u64) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(r) = get(url, timeout_ms) {
        let mut idx = 0;
        while let Some(p) = r.body[idx..].find("<loc>") {
            let s = idx + p + 5;
            let Some(e) = r.body[s..].find("</loc>") else { break };
            out.push(r.body[s..s + e].trim().to_string());
            idx = s + e;
            if out.len() > 5000 { break; }
        }
    }
    out
}

/// Directory brute-force with calibration (404 baseline compare).
#[derive(Clone)]
pub struct BruteHit {
    pub path: String,
    pub status: u16,
    pub bytes: usize,
}

pub fn dir_brute(base: &str, words: &[String], concurrency: usize, timeout_ms: u64) -> Vec<BruteHit> {
    let base_len = get(base, timeout_ms).map(|r| r.body_bytes).unwrap_or(0);
    let queue = Arc::new(Mutex::new(words.to_vec()));
    let results: Arc<Mutex<Vec<BruteHit>>> = Arc::new(Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..concurrency.clamp(1, 64) {
            let (q, r) = (Arc::clone(&queue), Arc::clone(&results));
            s.spawn(move || {
                let agent = agent(timeout_ms);
                loop {
                    let Some(word) = ({ q.lock().unwrap().pop() }) else { break };
                    let url = format!("{}/{}", base.trim_end_matches('/'), word.trim_start_matches('/'));
                    match agent.get(&url).call() {
                        Ok(resp) => {
                            let st = resp.status();
                            let mut body = String::new();
                            let _ = resp.into_reader().take(1_000_000).read_to_string(&mut body);
                            // calibration: skip bodies identical to the 200-root baseline
                            if st == 200 && base_len > 0 && body.len() == base_len { continue; }
                            r.lock().unwrap().push(BruteHit { path: url, status: st, bytes: body.len() });
                        }
                        Err(ureq::Error::Status(st, resp)) => {
                            if st != 404 {
                                let mut body = String::new();
                                let _ = resp.into_reader().take(1_000_000).read_to_string(&mut body);
                                r.lock().unwrap().push(BruteHit { path: url, status: st, bytes: body.len() });
                            }
                        }
                        Err(_) => {}
                    }
                }
            });
        }
    });
    let mut v = results.lock().unwrap().clone();
    v.sort_by(|a, b| a.path.cmp(&b.path));
    v
}

/// Common sensitive paths used by wb-knownfiles / wb-healthcheck.
pub const SENSITIVE_PATHS: &str = ".git/config,.env,.env.local,.env.production,backup.sql,dump.sql,db.sql,.svn/entries,.htaccess,web.config,Dockerfile,docker-compose.yml,composer.json,package.json,.DS_Store,id_rsa,.aws/credentials,phpinfo.php,info.php,server-status,server-info,.well-known/security.txt,debug,var_dump,phpmyadmin,admin,administrator,wp-admin,wp-login.php,actuator,actuator/health,actuator/env,healthz,readyz,debug/vars,swagger.json,api-docs,openapi.json,graphql,.git/HEAD,.git/logs/HEAD,config.php.bak,wp-config.php.bak,app.config,web.config.bak,site.tar.gz,backup.zip,backup.tar.gz,dump.tar.gz,database.yml,secrets.yml,settings.py,credentials.json,service-account.json,terraform.tfstate";

pub fn sensitive_paths() -> Vec<String> {
    SENSITIVE_PATHS.split(',').map(String::from).collect()
}

/// Small common wordlist for dir/content discovery.
pub const COMMON_WORDS: &str = "admin,administrator,api,app,backup,bin,config,data,db,dev,docs,download,files,ftp,home,images,img,js,lib,login,mail,media,mobile,new,old,panel,private,public,rest,robots.txt,search,secure,server,setup,site,src,static,status,store,test,tmp,tools,upload,user,v1,v2,vendor,web,webmail,wp-content,wp-includes,wp-admin,assets,blog,forum,shop,portal,dashboard,api/v1,api/v2,actuator,graphql,.git,backup.zip,dump.sql,phpinfo.php,server-info,server-status,cgi-bin,includes,uploads,temp,logs,cache,install,setup.php,xmlrpc.php,wp-login.php,composer.json,package.json,yarn.lock,.env,.htaccess,Dockerfile";

pub fn common_words() -> Vec<String> {
    COMMON_WORDS.split(',').map(String::from).collect()
}

use std::sync::{Arc, Mutex};
