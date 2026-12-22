//! Conversations + per-task chat (Roma: server/conversations.rs +
//! ask_operator.rs, backed by the roma main agent runner).

use super::dto;
use super::Server;
use romacode_server::json::{self, J};

/// GET /api/conversations
pub fn list(srv: &Server) -> Result<J, J> {
    let convs = srv.manager.store().list_conversations(200).map_err(dto::internal)?;
    let items: Vec<J> = convs
        .iter()
        .map(|cv| {
            json::o(vec![
                ("id", json::n(cv.id as f64)),
                ("agent_key", json::s(&cv.agent_key)),
                ("title", json::s(&cv.title)),
                ("updated_at", json::s(&cv.updated_at)),
            ])
        })
        .collect();
    Ok(json::o(vec![("items", J::Arr(items))]))
}

/// GET /api/conversations/{id}/messages
pub fn messages(srv: &Server, id: i64) -> Result<J, J> {
    let hist = srv.manager.store().chat_history(id, 200).map_err(dto::internal)?;
    let items: Vec<J> = hist
        .into_iter()
        .map(|(role, text, ts)| json::o(vec![("role", json::s(&role)), ("text", json::s(&text)), ("ts", json::s(&ts))]))
        .collect();
    Ok(json::o(vec![("items", J::Arr(items))]))
}

/// DELETE /api/conversations/{id}
pub fn delete(srv: &Server, id: i64) -> Result<J, J> {
    let n = srv.manager.store().delete_conversation(id).map_err(dto::internal)?;
    if n == 0 {
        return Err(dto::err_doc(404, "conversation not found"));
    }
    Ok(json::o(vec![("deleted", json::n(id as f64))]))
}

/// POST /api/tasks/{id}/chat  {message}
pub fn chat(srv: &Server, id: i64, req: &J) -> Result<J, J> {
    let (message, conversation_id_req) = dto::parse_chat(req).map_err(|e| dto::err_doc(400, &e))?;
    let task = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    let conversation_id = if conversation_id_req > 0 {
        conversation_id_req
    } else {
        srv.manager
            .store()
            .create_conversation("mainagent", &format!("task-{id}"))
            .map_err(dto::internal)?
    };
    let agent = romacode_server::agent::mainagent::MainAgent::new(
        &srv.manager.state,
        &task.session_id,
        &srv.manager.work_dir.to_string_lossy(),
    );
    let reply = agent
        .chat(&message, &task.goal)
        .map_err(|e| dto::internal(e.into()))?;
    srv.manager
        .store()
        .append_chat_message(conversation_id, "human", &message)
        .map_err(dto::internal)?;
    srv.manager
        .store()
        .append_chat_message(conversation_id, "assistant", &reply)
        .map_err(dto::internal)?;
    Ok(json::o(vec![
        ("reply", json::s(&reply)),
        ("conversation_id", json::n(conversation_id as f64)),
    ]))
}
