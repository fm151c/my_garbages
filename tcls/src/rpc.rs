use std::{io::{self, Read, Write}, str};
use crate::utils::report_error;

pub struct RpcCtx {
    inner_buf: Vec<u8>,
}

impl RpcCtx {
    pub fn new() -> Self {
        RpcCtx {
            inner_buf: Vec::new(),
        }
    }

    fn decode_msg(&self) -> Option<(&str, usize)> {
        let msg = str::from_utf8(self.inner_buf.as_slice())
            .unwrap_or_else(|err| {
                report_error("convert u8 slice to str failed", err);
            });
        if let Some((content_hdr, content)) = msg.split_once("\r\n\r\n") {
            let num: usize = (&content_hdr["Content-Length: ".len()..])
                .parse()
                .unwrap_or_else(|err| {
                    report_error("convert number string to integer failed", err);
                });
            if content.len() >= num {
                return Some((&content[0..num], content_hdr.len()));
            }
        }
        None
    }

    // TODO: convert to iterator
    pub fn read_lsp_msg(&mut self) -> Option<String> {
        let mut buf = [0u8; 1024];

        loop {
            let n = io::stdin().read(&mut buf).unwrap_or_else(|err| {
                report_error("read from stdin failed", err);
            });
            if n == 0 {  // EOF
                break;
            }
            self.inner_buf.extend_from_slice(&buf[0..n]);

            if let Some((content, hdr_len)) = self.decode_msg() {
                log::debug!("Recived msg: {}", content);
                let ret = content.to_string();
                self.inner_buf.drain(0..(content.len() + hdr_len + 4));
                return Some(ret);
            }
        }
        None
    }

    pub fn write_lsp_msg(&mut self, ctx: &str) {
        let mut stdout = io::stdout();

        let msg = format!("Content-Length: {}\r\n\r\n{ctx}", ctx.len());
        log::debug!("Send msg: {}", msg);

        stdout.write_all(msg.as_bytes()).unwrap_or_else(|err| {
            report_error("write_all to stdout failed", err);
        });
        stdout.flush().unwrap_or_else(|err| {
            report_error("flush stdout failed", err);
        });
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_msg() {
        let rpc_ctx = RpcCtx {
            inner_buf: b"Content-Length: 14\r\n\r\n{\"test\": true}".to_vec(),
        };
        assert_eq!(rpc_ctx.decode_msg(), Some(("{\"test\": true}", 18)));
    }
}
