use crate::parser::SimpleCommand;
use std::process::Command;

pub fn execute_external(command:&SimpleCommand) -> Result<i32,String>{
    let program = match &command.program{
        Some(prog) => prog,
        None => return Ok(0),
    };

    let mut cmd = Command::new(program);

    cmd.args(&command.args);

    let status = cmd.status().map_err(|err| format!("minicmd: {}: {}",program,err))?;

    let exit_code = status.code().unwrap_or(1);
    Ok(exit_code)
}