use std::collections::HashMap;
use std::{fs, mem::ManuallyDrop};

use crate::defs::PPTokenType;
use crate::kit;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum LiteralTag {
    Str,
    Int,
    UInt,
    Float,
    Double,
}

pub union LiteralVal {
    pub s: ManuallyDrop<String>,
    pub d: f64,
    pub f: f32,
    pub ui: u64,
    pub si: i64,
}

pub struct Literal {
    tag: LiteralTag,
    pub val: LiteralVal,
}


#[derive(Clone)]
pub struct PPToken {
    pub ty: PPTokenType,
    lexeme: Option<String>,
    pub literal: Option<Literal>,
    line: usize,
}

pub struct Scanner {
    source: Vec<u8>,
    start: usize,
    current: usize,
    line: usize,
    tokens: Vec<PPToken>,
    pp_keyword: HashMap<&'static str, PPTokenType>,
}

// ---------------------------------------------------------------------------
impl Literal {
    pub fn new_double(val: f64) -> Self {
        Self {
            tag: LiteralTag::Double,
            val: LiteralVal { d: val },
        }
    }

    pub fn new_float(val: f32) -> Self {
        Self {
            tag: LiteralTag::Float,
            val: LiteralVal { f: val },
        }
    }

    pub fn new_uint(val: u64) -> Self {
        Self {
            tag: LiteralTag::UInt,
            val: LiteralVal { ui: val },
        }
    }

    pub fn new_int(val: i64) -> Self {
        Self {
            tag: LiteralTag::UInt,
            val: LiteralVal { si: val },
        }
    }

    pub fn new_str(val: &str) -> Self {
        Self {
            tag: LiteralTag::Str,
            val: LiteralVal { s: ManuallyDrop::new(val.to_string()) },
        }
    }
}

impl Drop for Literal {
    fn drop(&mut self) {
        if self.tag == LiteralTag::Str {
            unsafe { ManuallyDrop::drop(&mut self.val.s); }
        }
    }
}

impl Clone for Literal {
    fn clone(&self) -> Self {
        unsafe {
            match self.tag {
                LiteralTag::Str => Literal::new_str(&self.val.s),
                LiteralTag::Int => Literal::new_int(self.val.si),
                LiteralTag::UInt => Literal::new_uint(self.val.ui),
                LiteralTag::Float => Literal::new_float(self.val.f),
                LiteralTag::Double => Literal::new_double(self.val.d),
            }
        }
    }
}


// ---------------------------------------------------------------------------
impl PPToken {
    pub fn new(ty: PPTokenType, lexeme: Option<String>,
        literal: Option<Literal>, line: usize) -> Self {
        Self { ty, lexeme, literal, line }
    }
}


// ---------------------------------------------------------------------------
impl Scanner {
    pub fn new(path: &str) -> Self {
        let source = fs::read(path).unwrap_or_else(|err| {
            eprintln!("read file {path} failed: {err}");
            std::process::exit(1);
        });

        let pp_keyword = HashMap::from([
            ("if", PPTokenType::IF),
            ("ifdef", PPTokenType::IFDEF),
            ("ifndef", PPTokenType::IFNDEF),
            ("elif", PPTokenType::ELIF),
            ("else", PPTokenType::ELSE),
            ("endif", PPTokenType::ENDIF),
            ("include", PPTokenType::INCLUDE),
            ("define", PPTokenType::DEFINE),
            ("undef", PPTokenType::UNDEF),
            ("line", PPTokenType::LINE),
            ("error", PPTokenType::ERROR),
            ("pragma", PPTokenType::PRAGMA),
            ("defined", PPTokenType::DEFINED),
        ]);

        Self {
            source,
            start: 0,
            current: 0,
            line: 1,
            tokens: Vec::new(),
            pp_keyword,
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn advence(&mut self) -> u8 {
        self.current += 1;
        self.source[self.current - 1]
    }

    fn peek(&self, step: usize) -> u8 {
        if self.current + step >= self.source.len() {
            b'\0'
        } else {
            self.source[self.current + step]
        }
    }

    fn skip_white_space_except_newline(&mut self) {
        while kit::is_white_space_no_new_line(self.peek(0)) {
            self.advence();
        }
    }

    fn skip_backslash_newline(&mut self) {
        // FIXME: may have spaces between '\' and '\n', most compiler
        // treat this as a warning not an error, but it is not standard
        while self.peek(0) == b'\\' && self.peek(1) == b'\n' {
            self.advence();
            self.advence();
            self.line += 1;
        }
    }

    fn parse_define(&mut self) {
        self.skip_white_space_except_newline();
        self.skip_backslash_newline();
        // 1. parse macro name
        if kit::is_alpha(self.peek(0)) {
            let mut name: Vec<u8> = Vec::new();
            name.push(self.advence());
            self.skip_backslash_newline();
            while kit::is_alpha_numeric(self.peek(0)) {
                name.push(self.advence());
                self.skip_backslash_newline();
            }

            println!("define macro name: '{}'", std::str::from_utf8(&name).unwrap());

            let mut replacement_list: Vec<u8> = Vec::new();

            while self.peek(0) != b'\n' && !self.is_at_end(){
                // TODO: check is whitespace first?
                self.skip_backslash_newline();
                if self.peek(0) == b' ' || self.peek(0) == b'\t' {
                    if replacement_list.len() > 0 {
                        replacement_list.push(b' ');
                    }
                    while kit::is_white_space_no_new_line(self.peek(0)) {
                        self.skip_white_space_except_newline();
                        self.skip_backslash_newline();
                    }
                    continue;
                }
                replacement_list.push(self.advence());
            }
            println!("replacement list: '{}'", std::str::from_utf8(&replacement_list).unwrap());

        } else {
            todo!("report error");
        }
    }

    fn scan_token(&mut self) {
        // remove the leading white spaces of the line
        self.skip_white_space_except_newline();
        self.skip_backslash_newline();
        let cur_line = self.line;

        if self.peek(0) == b'#' {
            self.advence();
            self.skip_white_space_except_newline();
            self.skip_backslash_newline();

            if kit::is_alpha(self.peek(0)) {
                let mut directive: Vec<u8> = Vec::new();
                directive.push(self.advence());
                self.skip_backslash_newline();

                while kit::is_alpha_numeric(self.peek(0)) {
                    directive.push(self.advence());
                    self.skip_backslash_newline();
                }
                // println!("{} {}", cur_line, std::str::from_utf8(&directive).unwrap());
                if let Some(directive_type) = self.pp_keyword.get(std::str::from_utf8(&directive).unwrap()) {
                    match directive_type {
                        PPTokenType::DEFINE => {
                            self.parse_define();
                        }
                        _ => unreachable!()
                    }
                } else {
                    todo!("should report error");
                }
            } else if kit::is_digit(self.peek(0)) {
                // old version of line control directive
                // TODO: this is an old(before the ansi C) syntax of `#line`
            } else {
                // null-directive
            }
        } else {  // text-line
            let mut line: Vec<u8> = Vec::new();

            while self.peek(0) != b'\n' && !self.is_at_end() {
                self.skip_backslash_newline();
                line.push(self.advence());
            }
            println!("{} {}", cur_line, std::str::from_utf8(&line).unwrap());
        }

        if self.peek(0) == b'\n' {  // only a new-line
            self.advence();
            self.line += 1;
        } else if self.peek(0) == b'\0' {
        } else {
            unreachable!();
        }
    }

    pub fn scan_tokens(&mut self) {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }
        self.tokens.push(PPToken::new(PPTokenType::EOF, None, None, self.line));
    }
}
