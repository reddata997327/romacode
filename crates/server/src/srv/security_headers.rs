//! Security headers for engine-served documents (Roma:
//! server/security_headers.rs): the header set the roma httpd adds on top
//! of `content-headers.rs` for the engine routes.

pub const HEADERS: [(&str, &str); 4] = [
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "deny"),
    ("referrer-policy", "no-referrer"),
    ("cache-control", "no-store"),
];

/// Apply the header set to a response (builder style: takes and returns).
pub fn apply(mut resp: romacode_server::httpd::Response) -> romacode_server::httpd::Response {
    for (k, v) in HEADERS {
        resp = resp.header(k, v);
    }
    resp
}
