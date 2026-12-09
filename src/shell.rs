use crate::executor::{execute_simple_command, ExecutionControl};
use crate::parser::Parser;
use crate::tokenizer::tokenize;
use std::io::{self, Write};

pub fn run_repl() -> i32 {
    let mut last_status = 0;

    loop {
        print!("minicmd> ");
        // Flush stdout so "minicmd> " appears before read_line() waits for input
        if let Err(err) = io::stdout().flush() {
            eprintln!("minicmd: stdout error: {}", err);
            return 1;
        }

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                // User pressed Ctrl+D (End-Of-File)
                println!();
                break;
            }
            Ok(_) => {}
            Err(err) => {
                eprintln!("minicmd: read error: {}", err);
                last_status = 1;
                continue;
            }
        }

        let tokens = match tokenize(&input) {
            Ok(toks) => toks,
            Err(err) => {
                eprintln!("minicmd: {}", err);
                last_status = 2;
                continue;
            }
        };

        let mut parser = Parser::new(tokens);
        let ast = match parser.parse_command_list() {
            Ok(list) => list,
            Err(err) => {
                eprintln!("minicmd: {}", err);
                last_status = 2;
                continue;
            }
        };

        // Ignore empty lines (pressing Enter with no command)
        if ast.items.is_empty() {
            continue;
        }

        // Execute the first simple command (until we add list/and-or/pipeline execution)
        let first_cmd = &ast.items[0].command.first.commands[0];
        match execute_simple_command(first_cmd) {
            Ok(ExecutionControl::Continue(code)) => {
                last_status = code;
            }
            Ok(ExecutionControl::Exit(code)) => {
                last_status = code;
                break;
            }
            Err(err) => {
                eprintln!("{}", err);
                last_status = 127;
            }
        }
    }

    last_status
}