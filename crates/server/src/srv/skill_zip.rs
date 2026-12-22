//! Skill zip (Roma: server/skill_zip.rs): a skill folder packaged as a
//! single document (name + description + body) — the import/export shape.

pub fn pack(name: &str, description: &str, body: &str) -> romacode_server::json::J {
    romacode_server::json::o(vec![
        ("name", romacode_server::json::s(name)),
        ("description", romacode_server::json::s(description)),
        ("body", romacode_server::json::s(body)),
    ])
}

/// Unpack a packaged skill into a SKILL.md text (frontmatter + body).
pub fn unpack(doc: &romacode_server::json::J) -> Result<String, String> {
    let name = doc.get("name").and_then(|v| v.as_str()).ok_or("name is required")?;
    let description = doc.get("description").and_then(|v| v.as_str()).unwrap_or("");
    let body = doc.get("body").and_then(|v| v.as_str()).unwrap_or("");
    Ok(format!("---\nname: {name}\ndescription: {description}\n---\n\n{body}"))
}
