use serde::{Deserialize, Serialize};
use super::{RequestMsg, ResponseMsg};

// Request

#[derive(Serialize, Deserialize, Debug)]
pub struct InitializeReqMsg {
    #[serde(flatten)]
    pub req_msg: RequestMsg,

    params: InitializeParams,
}

#[derive(Serialize, Deserialize, Debug)]
struct InitializeParams {
    #[serde(rename = "processId")]
    process_id: Option<i32>,

    #[serde(rename = "clientInfo")]
    client_info: Option<ClientInfo>,
}

#[derive(Serialize, Deserialize, Debug)]
struct ClientInfo {
    name: String,
    version: Option<String>,
}

// Response

#[derive(Serialize, Deserialize, Debug)]
pub struct InitializeRespMsg {
    #[serde(flatten)]
    resp_msg: ResponseMsg,
    result: InitializeResult,
}

#[derive(Serialize, Deserialize, Debug)]
struct InitializeResult {
    capabilities: ServerCapabilities,
    #[serde(rename = "serverInfo")]
    server_info: Option<ServerInfo>,
}

#[derive(Serialize, Deserialize, Debug)]
struct ServerCapabilities {
    #[serde(rename = "textDocumentSync")]
    text_document_sync: i32,
}

#[derive(Serialize, Deserialize, Debug)]
struct ServerInfo {
    name: String,
    version: Option<String>,
}

impl InitializeRespMsg {
    pub fn new(id: super::Id) -> Self {
        Self {
            resp_msg: ResponseMsg {
                jsonrpc: "2.0".to_string(),
                id: Some(id),
            },
            result: InitializeResult {
                capabilities: ServerCapabilities {
                    text_document_sync: 1,
                },
                server_info: Some(ServerInfo {
                    name: "tcls".to_string(),
                    version: Some("0.0.1".to_string()),
                }),
            },
        }
    }
}
