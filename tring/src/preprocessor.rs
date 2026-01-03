/// Translation phase 1 is skipped
/// Translation phase 2-4 is implemented as the preprocessing stage

// NOTE: for now this parse one single file, but include keyword is supported

use std::collections::HashMap;
use crate::{defs::Token, lexer::Lexer};

enum MacroKind {
    Object,   // object like macro
    Function,  // function like macro
}

struct MacroInfo {
    kind: MacroKind,
    // TODO: maybe find an better way to store paramters for function like macro
    params: Option<Vec<String>>,
    rp_list: Option<String>,
}

pub struct PPStage {
    lexer: Lexer,
    macros: HashMap<String, MacroInfo>,
}

impl PPStage {
    pub fn new(path: &str) -> Self {
        // TODO: init predefined macros
        let macros = HashMap::new();

        Self {
            lexer: Lexer::new(path),
            macros,
        }
    }

    fn parse_if(&mut self) {
    }

    pub fn pp(&mut self) {
        loop {
            match self.lexer.peek_char() {
                Some(ch) => {
                    if ch == b'#' {
                        self.lexer.next_char();
                        match self.lexer.next_pp_token() {
                            Token::PP_if => {
                                self.parse_if();
                            }
                            Token::PP_ifdef => {
                            }
                            Token::PP_ifndef => {
                            }
                            Token::PP_elif => {
                            }
                            Token::PP_else => {
                            }
                            Token::PP_endif => {
                            }
                            Token::PP_include => {
                            }
                            Token::PP_define => {
                            }
                            Token::PP_undef => {
                            }
                            Token::PP_line => {
                            }
                            Token::PP_error => {
                            }
                            Token::PP_pargma => {
                            }
                            Token::PP_non => {
                            }
                            _ => {
                                todo!("not implemented");
                            }
                        }
                    } else if ch.is_ascii_whitespace() && ch != b'\n' {
                        self.lexer.skip_white_space();
                    } else {  // Text line
                        self.lexer.next_line();
                    }
                }
                None => break
            }
        }
    }
}
