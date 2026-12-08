use std::io::{self, Write};
mod tokenizer;
mod parser;

use tokenizer::Token;

fn main() {
    loop {
        print!("rust> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => break, // Exit cleanly on Ctrl+D (EOF)
            Ok(_) => {}
            Err(error) => {
                eprintln!("Input error: {error}");
                continue;
            }
        }

        let clean_input = input.trim();

        if clean_input.is_empty() {
            continue;
        }

        if clean_input == "exit" {
            break;
        }

        let tokens = match tokenizer::tokenize(clean_input) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{e}");
                continue;
            }
        };

        for token in tokens {
            match token {
              Token::Word(w) => println!("Word ({})", w),
              Token::Pipe => println!("Pipe (|)"),
              Token::And => println!("And (&&)"),
              Token::Or => println!("Or (||)"),
              Token::Background => println!("Background (&)"),
              Token::InputRedirect => println!("InputRedirect (<)"),
              Token::OutputRedirect => println!("OutputRedirect (>)"),
              Token::AppendRedirect => println!("AppendRedirect (>>)"),
              Token::Semicolon => println!("Semicolon (;)"),
}
        }
    }
}