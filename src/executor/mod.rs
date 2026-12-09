pub mod builtin;
pub mod command;

use crate::parser::SimpleCommand;
use builtin::{execute_builtin, BuiltinResult};
use command::execute_external;

pub enum ExecutionControl {
    Continue(i32),
    Exit(i32),
}

pub fn execute_simple_command(command: &SimpleCommand) -> Result<ExecutionControl, String> {
    match execute_builtin(command) {
        BuiltinResult::Executed(code) => Ok(ExecutionControl::Continue(code)),
        BuiltinResult::Exit(code) => Ok(ExecutionControl::Exit(code)),
        BuiltinResult::NotBuiltin => {
            let code = execute_external(command)?;
            Ok(ExecutionControl::Continue(code))
        }
    }
}