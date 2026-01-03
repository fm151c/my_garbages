use preprocessor::PreProcessor;

mod defs;
mod preprocessor;
mod kit;

fn main() {
    let mut pp = PreProcessor::new("main.c");
    pp.preprocesss();
    // pp.print();
}
