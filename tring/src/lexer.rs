use std::fs;

use crate::defs::{Token, G_PP_STR2TOKEN};

pub struct Lexer {
    file_content: Vec<u8>,
    lnum: usize,
    off: usize,
}

impl Lexer {
    pub fn new(path: &str) -> Self {
        let file_content = fs::read(path).unwrap_or_else(|err| {
            eprintln!("read file {path} failed: {err}");
            std::process::exit(1);
        });

        Self {
            file_content,
            lnum: 1,
            off: 0,
        }
    }

    pub fn skip_white_space(&mut self) {  // except new line
        while self.off < self.file_content.len()
            && self.file_content[self.off].is_ascii_whitespace() {
            if self.file_content[self.off] == b'\n' {
                break;
            }
            self.off += 1;
        }
    }

    pub fn next_line(&mut self) {
        while self.off < self.file_content.len()
            && self.file_content[self.off] != b'\n' {
            self.off += 1;
        }
        self.off += 1;
        self.lnum += 1;
    }

    fn until_white_space(&mut self) {
        while self.off < self.file_content.len()
            && !self.file_content[self.off].is_ascii_whitespace() {
            self.off += 1;
        }
    }

    pub fn peek_char(&self) -> Option<u8> {
        if self.off < self.file_content.len() {
            Some(self.file_content[self.off])
        } else {
            None
        }
    }

    pub fn next_char(&mut self) -> Option<u8> {
        if self.off < self.file_content.len() {
            let ch = self.file_content[self.off];
            self.off += 1;
            Some(ch)
        } else {
            None
        }
    }

    pub fn next_pp_token(&mut self) -> Token {
        self.skip_white_space();
        let c = self.off;
        self.until_white_space();
        if self.off >= self.file_content.len() {
            Token::T_Eof
        } else if c == self.off {  // there must be a new line
            self.next_line();
            Token::PP_non
        } else {
            let s = str::from_utf8(&self.file_content[c..self.off]).unwrap();
            println!("{s}");
            for t in G_PP_STR2TOKEN {
                if t.0 == s {
                    return t.1;
                }
            }
            Token::T_Unknown
        }
    }

    pub fn next_token(&mut self) -> Token {
        todo!("not implemented")
    }
}
