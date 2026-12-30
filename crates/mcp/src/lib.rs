mod server;
mod tools;

use server::Server;
use std::io::{stdin, stdout};
use std::path::PathBuf;
use std::process::ExitCode;

pub fn run() -> ExitCode {
    let Some(d) = std::env::args_os().nth(1) else {
        eprintln!("Start this from the block in Strevo, Settings, Connect Claude.");
        return ExitCode::FAILURE;
    };
    let mut s = Server::new(PathBuf::from(d).join("strevo.db"));
    match s.serve(stdin().lock(), stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
