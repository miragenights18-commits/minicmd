use crate::parser::SimpleCommand;
use std::env;
use std::path::PathBuf;

pub enum BuiltinResult {
    NotBuiltin,
    Executed(i32),
    Exit(i32),
}

pub fn execute_builtin(command: &SimpleCommand) -> BuiltinResult {
    let Some(program) = &command.program else {
        return BuiltinResult::NotBuiltin;
    };

    match program.as_str() {
        "pwd" => builtin_pwd(),
        "cd" => builtin_cd(&command.args),
        "exit" => builtin_exit(&command.args),
        _ => BuiltinResult::NotBuiltin,
    }
}

fn builtin_pwd() -> BuiltinResult {
    match env::current_dir() {
        Ok(path) => {
            println!("{}", path.display());
            BuiltinResult::Executed(0)
        }
        Err(err) => {
            eprintln!("minicmd: pwd: {}", err);
            BuiltinResult::Executed(1)
        }
    }
}

fn builtin_cd(args: &[String]) -> BuiltinResult {
    let target: PathBuf = match args {
        [] => match env::var("HOME") {
            Ok(home) if !home.is_empty() => PathBuf::from(home),
            _ => {
                eprintln!("minicmd: cd: HOME not set");
                return BuiltinResult::Executed(1);
            }
        },
        [path] => PathBuf::from(path),
        _ => {
            eprintln!("minicmd: cd: too many arguments");
            return BuiltinResult::Executed(1);
        }
    };

    match env::set_current_dir(&target) {
        Ok(()) => BuiltinResult::Executed(0),
        Err(err) => {
            eprintln!("minicmd: cd: {}: {}", target.display(), err);
            BuiltinResult::Executed(1)
        }
    }
}

fn builtin_exit(args: &[String]) -> BuiltinResult {
    match args {
        [] => BuiltinResult::Exit(0),
        [code_str] => match code_str.parse::<i32>() {
            Ok(code) => BuiltinResult::Exit(code),
            Err(_) => {
                eprintln!("minicmd: exit: {}: numeric argument required", code_str);
                BuiltinResult::Exit(2)
            }
        },
        _ => {
            eprintln!("minicmd: exit: too many arguments");
            BuiltinResult::Executed(1)
        }
    }
}