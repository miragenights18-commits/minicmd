mod executor;
mod parser;
mod shell;
mod tokenizer;

fn main() {
    let exit_code = shell::run_repl();
    std::process::exit(exit_code);
}