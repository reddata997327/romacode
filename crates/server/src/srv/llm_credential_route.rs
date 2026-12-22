//! LLM credential route (Roma: server/llm_credential_route.rs): which
//! credential source a model call uses — env (roma providers) or the masked
//! store. A routing note, no secret material.

pub fn route(provider_id: &str) -> romacode_server::json::J {
    let from_env = std::env::var("ROMACODE_PASSWORD").is_ok();
    romacode_server::json::o(vec![
        ("provider", romacode_server::json::s(provider_id)),
        ("source", romacode_server::json::s(if from_env { "environment" } else { "roma-provider-config" })),
        ("masked", romacode_server::json::b(true)),
    ])
}
