use serde::{Deserialize, Serialize};

pub mod initialize;
pub mod text_document;

#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
pub enum Id {
    String(String),
    Integer(i32),
}

#[derive(Serialize, Deserialize, Debug)]
pub struct LspMethod {
    pub method: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RequestMsg {
    jsonrpc: String,
    pub id: Id,  // i32 | String, but nvim always send int
    pub method: String,
    // Params
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ResponseMsg {
    jsonrpc: String,
    id: Option<Id>,  // i32 | String | NULL, but nvim always send int
    // result
    // error
}

#[derive(Serialize, Deserialize, Debug)]
pub struct NotificationMsg {
    jsonrpc: String,
    pub method: String,
    // Params
}
