// Ported from `db/chat_bridge_approvals.go` (170 Go LOC).
// Std/external deps: context, sql, json, errors, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct ChatBridgePush {
    pub ChatID: String,
    pub ChatType: String,
    pub PendingID: i64,
    pub TaskID: String,
    pub AgentName: String,
    pub ToolName: String,
    pub ToolInput: serde_json::Value,
    pub Reason: String,
    pub DecisionSource: String,
    pub TargetKey: serde_json::Value,
    pub CreatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct ChatBridgeApproval {
    pub ID: i64,
    pub Kind: String,
    pub ChatID: String,
    pub PendingID: i64,
    pub MessageID: String,
    pub MessageText: String,
    pub ExpiresAt: String,
    pub PendingStatus: String,
    pub DecidedBy: String,
}

// methods on `DB` (defined in another file of this package): ChatBridgeApprovalsToPush(), CreateChatBridgeApproval(), SetChatBridgeApprovalMessage(), UseChatBridgeApproval(), ChatBridgeApprovalsToClose(), CloseChatBridgeApproval()

// var out []ChatBridgePush - package-level var, see Go source
// var p ChatBridgePush - package-level var, see Go source
// var input []byte - package-level var, see Go source
// var a ChatBridgeApproval - package-level var, see Go source
// var out []ChatBridgeApproval - package-level var, see Go source
// var a ChatBridgeApproval - package-level var, see Go source
