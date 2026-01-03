use scanner::Scanner;

mod defs;
mod scanner;
mod kit;

fn main() {
    let mut pps = Scanner::new("main1.c");
    pps.scan_tokens();
}
