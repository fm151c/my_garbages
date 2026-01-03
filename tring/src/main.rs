use preprocessor::PPStage;

mod defs;
mod preprocessor;
mod lexer;
mod parser;

fn main() {
    let mut pps = PPStage::new("main.c");
    pps.pp();
}
