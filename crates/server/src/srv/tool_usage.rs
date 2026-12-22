//! Tool usage (Roma: server/tool_usage.rs): the per-tool call counters of
//! a session (coverage rows), rendered for the API.

pub fn list(session: &str) -> romacode_server::json::J {
    let rows = romacode_server::agent::coverage::per_intent(session);
    let doc: Vec<romacode_server::json::J> = rows
        .into_iter()
        .map(|(intent, tools)| {
            romacode_server::json::o(vec![
                ("intent", romacode_server::json::s(&intent)),
                ("tools", romacode_server::json::J::Arr(tools.iter().map(|t| romacode_server::json::s(t)).collect())),
            ])
        })
        .collect();
    romacode_server::json::o(vec![("items", romacode_server::json::J::Arr(doc))])
}
