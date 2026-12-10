#![allow(clippy::print_stdout, clippy::print_stderr)]

mod layers;
mod task;

use std::process::ExitCode;

use crate::task::Task;

const USAGE: &str = "usage: cargo xtask <ci | layers | bindings>
  ci        run every check a branch must pass before merging
  layers    check crate dependencies against the layer table
  bindings  regenerate src/bindings.ts from the Rust command types";

fn main() -> ExitCode {
    let command = std::env::args().nth(1).unwrap_or_default();
    let result = match command.as_str() {
        "ci" => Task::ci().run(),
        "layers" => layers::check(),
        "bindings" => Task::write_bindings().run(),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("\nxtask: {message}");
            ExitCode::FAILURE
        }
    }
}
