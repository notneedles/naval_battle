//! Bataille navale: a French naval battle game against the computer, in the terminal.

mod ai;
mod board;
mod game;
mod input;
mod rng;

use std::env;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

fn main() -> ExitCode {
    // Colour only on a terminal, and never when NO_COLOR is set (https://no-color.org).
    let color = io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    let result = game::run(
        io::stdin().lock(),
        io::stdout().lock(),
        rng::Rng::from_entropy(),
        color,
    );
    match result {
        Ok(_) => ExitCode::SUCCESS,
        // The reader went away (e.g. `| head`): nothing left to show.
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Erreur d'entrée/sortie : {err}");
            ExitCode::FAILURE
        }
    }
}
