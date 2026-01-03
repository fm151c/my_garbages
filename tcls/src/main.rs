use rpc::RpcCtx;
use utils::report_error;
use lsp::{
    initialize::{InitializeReqMsg, InitializeRespMsg},
    text_document::{DidChangeTextDocumentMsg, DidCloseTextDocumentMsg, DidOpenTextDocumentMsg, DidSaveTextDocumentMsg},
    LspMethod
};

mod rpc;
mod utils;
mod lsp;

fn main() {
    // NOTE: set logfile path
    let log_file_path = std::path::PathBuf::from("/home/jsj/code/tcls/tcls.log");

    if let Some(dir) = log_file_path.parent() {
        if !dir.exists() {
            std::fs::create_dir_all(dir).unwrap_or_else(|err| {
                report_error("create_dir_all failed", err);
            });
        }
    }

    let config = simplelog::ConfigBuilder::new()
        .set_location_level(simplelog::LevelFilter::Error)
        .build();

    let log_file = std::fs::File::create(log_file_path).unwrap_or_else(|err| {
        report_error("File::create failed", err);
    });

    simplelog::WriteLogger::init(log::LevelFilter::Info, config, log_file)
        .unwrap_or_else(|err| {
            report_error("simplelog::WriteLogger::init failed", err);
        });

    let mut rpc_ctx = RpcCtx::new();

    while let Some(msg) = rpc_ctx.read_lsp_msg() {
        let method: LspMethod = serde_json::from_str(&msg).unwrap();
        log::info!("Recevied method from client: {}", method.method);
        match method.method.as_str() {
            "initialize" => {
                let req_msg: InitializeReqMsg = serde_json::from_str(&msg)
                    .unwrap_or_else(|err| {
                        report_error("InitializeReqMsg des failed", err);
                    });

                let init_msg = InitializeRespMsg::new(req_msg.req_msg.id);
                let msg = serde_json::to_string(&init_msg).unwrap();
                rpc_ctx.write_lsp_msg(&msg);
            },
            "initialized" => {
                log::info!("initialize response confirmed from client!!!");
            },
            "shutdown" => {
                break;
            },
            "textDocument/didOpen" => {
                log::info!("{msg}");
                let req_msg: DidOpenTextDocumentMsg = serde_json::from_str(&msg)
                    .unwrap_or_else(|err| {
                        report_error("DidOpenTextDocumentMsg des failed", err);
                    });

                log::info!("{req_msg:?}");
            },
            "textDocument/didChange" => {
                log::info!("{msg}");
                let req_msg: DidChangeTextDocumentMsg = serde_json::from_str(&msg)
                    .unwrap_or_else(|err| {
                        report_error("DidChangeTextDocumentMsg des failed", err);
                    });

                log::info!("{req_msg:?}");
            },
            "textDocument/didSave" => {
                log::info!("{msg}");
                let req_msg: DidSaveTextDocumentMsg = serde_json::from_str(&msg)
                    .unwrap_or_else(|err| {
                        report_error("DidSaveTextDocumentMsg des failed", err);
                    });

                log::info!("{req_msg:?}");
            },
            "textDocument/didClose" => {
                log::info!("{msg}");
                let req_msg: DidCloseTextDocumentMsg = serde_json::from_str(&msg)
                    .unwrap_or_else(|err| {
                        report_error("DidCloseTextDocumentMsg des failed", err);
                    });

                log::info!("{req_msg:?}");
            },
            _ => {
                log::error!("should be unreachable");
            }
        }
    }

    log::info!("Quit tcls!!!");
}
