use std::{collections::HashMap, fs};

use crate::{defs::PPDirective, kit};

trait CDefine {
    fn replace(&self) -> &Vec<u8>;
    fn print(&self) -> &str;
    fn line(&self) -> usize;
}

struct CObjDefine {
    line: usize,
    replace: Vec<u8>,
}

struct CFunDefine {
    line: usize,
    args: Vec<Vec<u8>>,
    has_var_arg: bool,
    replace: Vec<u8>,
}

pub struct PreProcessor {
    source: Vec<u8>,
    start: usize,
    current: usize,
    line: usize,
    macros: HashMap<Vec<u8>, Box<dyn CDefine>>,
    pp_directive_map: HashMap<&'static str, PPDirective>,
}

// ---------------------------------------------------------------------------

impl CObjDefine {
    fn new(line: usize, replace: Vec<u8>) -> Box<dyn CDefine> {
        Box::new(Self { line, replace })
    }
}

impl CDefine for CObjDefine {
    fn replace(&self) -> &Vec<u8> {
        &self.replace
    }

    fn print(&self) -> &str {
        str::from_utf8(&self.replace).unwrap()
    }

    fn line(&self) -> usize {
        self.line
    }
}

impl CFunDefine {
    fn new(line: usize, args: Vec<Vec<u8>>, has_var_arg: bool, replace: Vec<u8>)
        -> Box<dyn CDefine> {
        Box::new(Self { line, args, has_var_arg, replace })
    }
}

impl CDefine for CFunDefine {
    fn replace(&self) -> &Vec<u8> {
        todo!()
    }

    fn print(&self) -> &str {
        todo!()
    }

    fn line(&self) -> usize {
        self.line
    }
}

impl PreProcessor {
    pub fn new(path: &str) -> Self {
        let source = fs::read(path).unwrap_or_else(|err| {
            eprintln!("read file {path} failed: {err}");
            std::process::exit(1);
        });

        let pp_directive_map = HashMap::from([
            ("if", PPDirective::IF),
            ("ifdef", PPDirective::IFDEF),
            ("ifndef", PPDirective::IFNDEF),
            ("elif", PPDirective::ELIF),
            ("else", PPDirective::ELSE),
            ("endif", PPDirective::ENDIF),
            ("include", PPDirective::INCLUDE),
            ("define", PPDirective::DEFINE),
            ("undef", PPDirective::UNDEF),
            ("line", PPDirective::LINE),
            ("error", PPDirective::ERROR),
            ("pragma", PPDirective::PRAGMA),
            ("defined", PPDirective::DEFINED),
        ]);

        Self {
            source,
            start: 0,
            current: 0,
            line: 1,
            macros: HashMap::new(),
            pp_directive_map,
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

    fn skip_white_space_and_backslash_newline(&mut self) {
        loop {
            if kit::is_white_space_no_new_line(self.peek(0)) {
                self.advence();
            } else if self.peek(0) == b'\\' && self.peek(1) == b'\n' {
                self.advence();
                self.advence();
                self.line += 1;
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, ch: u8) {
        if self.peek(0) == ch {
            self.advence();
        } else {
            panic!("expect {ch}, but found {}", self.peek(0));
        }
    }

    fn parse_ident(&mut self) -> Vec<u8> {
        let mut ident = Vec::new();

        if kit::is_alpha(self.peek(0)) {
            ident.push(self.advence());
            self.skip_backslash_newline();
            while kit::is_alpha_numeric(self.peek(0)) {
                ident.push(self.advence());
                self.skip_backslash_newline();
            }
        }

        ident
    }

    fn parse_argument_list(&mut self) -> Vec<Vec<u8>> {
        let mut args = Vec::new();
        self.skip_white_space_and_backslash_newline();

        while self.peek(0) != b')' && self.peek(0) != b'\n' && !self.is_at_end() {
            args.push(self.parse_ident());
            self.skip_white_space_and_backslash_newline();
            self.expect(b',');
            self.skip_white_space_and_backslash_newline();
        }
        self.expect(b')');

        args
    }

    fn parse_define(&mut self, line: usize) {
        self.skip_white_space_and_backslash_newline();
        let mut is_obj = true;
        let mut has_var_arg = false;
        let mut name = Vec::new();
        let mut replace = Vec::new();
        let mut args: Vec<Vec<u8>> = Vec::new();

        // 1. parse macro name
        if kit::is_alpha(self.peek(0)) {
            name.push(self.advence());
            self.skip_backslash_newline();
            while kit::is_alpha_numeric(self.peek(0)) {
                name.push(self.advence());
                self.skip_backslash_newline();
            }

            if self.peek(0) == b'(' {
                is_obj = false;
                self.advence();
                args = self.parse_argument_list();
            }

            // self.expect(b' ');  // TODO: expect ' ' or '\t'

            // parse replacement list
            while self.peek(0) != b'\n' && !self.is_at_end(){
                self.skip_backslash_newline();
                if self.peek(0) == b' ' || self.peek(0) == b'\t' {
                    if replace.len() > 0 {
                        replace.push(b' ');
                    }
                    self.skip_white_space_and_backslash_newline();
                    continue;
                }
                replace.push(self.advence());
            }

            if let Some(cdef) = self.macros.get(&name) {
                if cdef.replace() != &replace {
                    eprintln!("\x1b[1;36mWARN\x1b[0m: redefined macro `{}` at {}", str::from_utf8(&name).unwrap(), cdef.line());
                }
            }
            if is_obj {
                self.macros.insert(name, CObjDefine::new(line, replace));
            } else {
                self.macros.insert(name, CFunDefine::new(line, args, has_var_arg, replace));
            }
        } else {
            todo!("report error");
        }
    }

    fn text_line(&mut self) {
        // let cur_line = self.line;
        let mut line: Vec<u8> = Vec::new();

        while self.peek(0) != b'\n' && !self.is_at_end() {
            self.skip_backslash_newline();
            if kit::is_alpha(self.peek(0)) {
                let cur = self.current;
                let mut ident = Vec::new();
                ident.push(self.advence());
                self.skip_backslash_newline();

                while kit::is_alpha_numeric(self.peek(0)) {
                    ident.push(self.advence());
                    self.skip_backslash_newline();
                }

                if let Some(cdef) = self.macros.get(&ident) {
                    line.extend_from_slice(cdef.replace());
                } else {
                    line.extend_from_slice(&ident);
                }

            } else {
                line.push(self.advence());
            }
        }

        println!("{}", std::str::from_utf8(&line).unwrap());
    }

    fn parse_undef(&mut self) {
        self.skip_white_space_and_backslash_newline();

        if kit::is_alpha(self.peek(0)) {
            let mut ident = Vec::new();
            ident.push(self.advence());
            self.skip_backslash_newline();

            while kit::is_alpha_numeric(self.peek(0)) {
                ident.push(self.advence());
                self.skip_backslash_newline();
            }

            while self.peek(0) != b'\n' && !self.is_at_end() {
                // TODO: if there any non white space character, need to report
                // an warning
                self.advence();
                self.skip_backslash_newline();
            }

            self.macros.remove(&ident);
        } else {
            todo!("report error");
        }
    }

    fn pp_one_real_line(&mut self) {
        // remove the leading white spaces of the line
        self.skip_white_space_and_backslash_newline();
        let cur_line = self.line;

        if self.peek(0) == b'#' {
            self.advence();
            self.skip_white_space_and_backslash_newline();

            if kit::is_alpha(self.peek(0)) {
                let mut directive: Vec<u8> = Vec::new();
                directive.push(self.advence());
                self.skip_backslash_newline();

                while kit::is_alpha_numeric(self.peek(0)) {
                    directive.push(self.advence());
                    self.skip_backslash_newline();
                }

                if let Some(directive_type) = self.pp_directive_map.get(std::str::from_utf8(&directive).unwrap()) {
                    match directive_type {
                        PPDirective::DEFINE => {
                            self.parse_define(cur_line);
                        }
                        PPDirective::UNDEF => {
                            self.parse_undef();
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
            self.text_line();
        }

        if self.peek(0) == b'\n' {  // only a new-line
            self.advence();
            self.line += 1;
        } else if self.peek(0) == b'\0' {
        } else {
            unreachable!();
        }
    }

    pub fn preprocesss(&mut self) {
        while !self.is_at_end() {
            self.start = self.current;
            self.pp_one_real_line();
        }
    }

    pub fn print(&self) {
        println!("---------------------------------------------------------");
        for (name, replace) in &self.macros {
            println!("{}: {}", str::from_utf8(name).unwrap(), replace.print());
        }
        println!("---------------------------------------------------------");
    }
}
