use serde::{Deserialize, Serialize};
use crate::lsp::NotificationMsg;

type DocumentUri = String;

#[derive(Serialize, Deserialize, Debug)]
struct TextDocumentIdentifier {
    uri: DocumentUri,
}

#[derive(Serialize, Deserialize, Debug)]
struct VersionedTextDocumentIdentifier {
    #[serde(flatten)]
    text_document_identifier: TextDocumentIdentifier,
    version: i32,
}

#[derive(Serialize, Deserialize, Debug)]
struct TextDocumentItem {
    uri: DocumentUri,
    #[serde(rename = "languageId")]
    language_id: String,
    version: i32,
    text: String,
}

// didOpen

#[derive(Serialize, Deserialize, Debug)]
pub struct DidOpenTextDocumentMsg {
    #[serde(flatten)]
    req_msg: NotificationMsg,
    params: DidOpenTextDocumentParams,
}

#[derive(Serialize, Deserialize, Debug)]
struct DidOpenTextDocumentParams {
    #[serde(rename = "textDocument")]
    text_document: TextDocumentItem,
}


// didChange

#[derive(Serialize, Deserialize, Debug)]
struct DidChangeTextDocumentParams {
    #[serde(rename = "textDocument")]
    text_document: VersionedTextDocumentIdentifier,
    #[serde(rename = "contentChanges")]
    content_changes: Vec<TextDocumentContentChangeEvent>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
enum TextDocumentContentChangeEvent {
    Text {
        text: String,
    },
    Struct {
        range: Range,
        #[serde(rename = "rangeLength")]
        range_length: Option<u32>,
        text: String,
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct Range {
    start: Position,
    end: Position,
}

#[derive(Serialize, Deserialize, Debug)]
struct Position {
    line: u32,
    character: u32,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DidChangeTextDocumentMsg {
    #[serde(flatten)]
    req_msg: NotificationMsg,
    params: DidChangeTextDocumentParams,
}

// didSave
#[derive(Serialize, Deserialize, Debug)]
struct DidSaveTextDocumentParams {
    #[serde(rename = "textDocument")]
    text_document: TextDocumentIdentifier,
    text: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DidSaveTextDocumentMsg {
    #[serde(flatten)]
    req_msg: NotificationMsg,
    params: DidSaveTextDocumentParams,
}

// didClose
#[derive(Serialize, Deserialize, Debug)]
struct DidCloseTextDocumentParams {
    #[serde(rename = "textDocument")]
    text_document: TextDocumentIdentifier,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DidCloseTextDocumentMsg {
    #[serde(flatten)]
    req_msg: NotificationMsg,
    params: DidCloseTextDocumentParams,
}
