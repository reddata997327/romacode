//! Fact input schema (Roma: server/fact_input_schema.rs): the field
//! descriptions the record_fact schema carries (schema text only).

pub use romacode_server::agent::fact_input::RECORD_FACT_FACTS_DESCRIPTION as FACTS_DESCRIPTION;

/// The full schema document for the record_fact tool.
pub fn schema() -> romacode_server::json::J {
    romacode_server::json::o(vec![
        ("name", romacode_server::json::s("record_fact")),
        ("description", romacode_server::json::s(FACTS_DESCRIPTION)),
    ])
}
