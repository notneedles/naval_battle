//! The game loop: setup, alternating turns and display, over any reader/writer.

use std::io::{self, BufRead, Write};

use crate::ai::Ai;
use crate::board::{Board, Cell, Coord, PlacementError, SIZE, ShipKind, ShotResult};
use crate::input::{is_quit, parse_coord, parse_placement, read_line};
use crate::rng::Rng;

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    PlayerWon,
    ComputerWon,
    Quit,
}

const RESET: &str = "\x1b[0m";
const BLUE: &str = "\x1b[34m";
const GREEN: &str = "\x1b[1;32m";
const RED: &str = "\x1b[1;31m";
const YELLOW: &str = "\x1b[33m";
/// Visible width of one rendered grid, plus the gap between two grids.
const GRID_WIDTH: usize = 2 + 2 * SIZE;
const GAP: &str = "      ";

/// Plays one game. Returns how it ended; I/O errors are passed on.
pub fn run<R: BufRead, W: Write>(
    input: R,
    out: W,
    mut rng: Rng,
    color: bool,
) -> io::Result<Outcome> {
    let mut console = Console { input, out, color };
    writeln!(console.out, "=== Bataille navale ===")?;
    writeln!(
        console.out,
        "Tapez q (ou quitter) à tout moment pour quitter."
    )?;

    let Some(mut player) = console.setup_fleet(&mut rng)? else {
        return console.quit();
    };
    let mut enemy = Board::random(&mut rng);
    let mut ai = Ai::new();

    loop {
        console.show_grids("Vos tirs", &enemy, false, &player)?;

        // Player's turn: re-prompt until a new, valid cell is given.
        let (target, result) = loop {
            let Some(line) = console.prompt("Entrez les coordonnées (ex: A5) : ")? else {
                return console.quit();
            };
            let Some(target) = parse_coord(&line) else {
                writeln!(console.out, "Coordonnées invalides. Essayez encore.")?;
                continue;
            };
            match enemy.shoot(target) {
                ShotResult::AlreadyShot => writeln!(console.out, "Déjà tiré ici !")?,
                result => break (target, result),
            }
        };
        let message = match result {
            ShotResult::Sunk(kind) => {
                format!("Touché-coulé ! Le {} ennemi est coulé.", kind.name())
            }
            other => describe(other),
        };
        writeln!(console.out, "\nVous tirez en {target} : {message}")?;
        if enemy.all_sunk() {
            console.show_grids("Flotte ennemie", &enemy, true, &player)?;
            writeln!(
                console.out,
                "Victoire ! Vous avez coulé toute la flotte ennemie."
            )?;
            console.out.flush()?;
            return Ok(Outcome::PlayerWon);
        }

        // Computer's turn.
        let shot = ai
            .next_shot(&mut rng)
            .ok_or_else(|| io::Error::other("l'ordinateur n'a plus de case à viser"))?;
        let result = player.shoot(shot);
        let message = match result {
            ShotResult::Hit => {
                ai.record_hit(shot);
                describe(result)
            }
            ShotResult::Sunk(kind) => {
                ai.record_sunk(player.ship_cells_at(shot));
                format!("Touché-coulé ! Votre {} est coulé.", kind.name())
            }
            _ => describe(result),
        };
        writeln!(console.out, "L'ordinateur tire en {shot} : {message}")?;
        if player.all_sunk() {
            console.show_grids("Flotte ennemie", &enemy, true, &player)?;
            writeln!(
                console.out,
                "Défaite... L'ordinateur a coulé toute votre flotte."
            )?;
            console.out.flush()?;
            return Ok(Outcome::ComputerWon);
        }
    }
}

fn describe(result: ShotResult) -> String {
    match result {
        ShotResult::Miss => "À l'eau !".to_string(),
        ShotResult::Hit => "Touché !".to_string(),
        ShotResult::Sunk(kind) => format!("Touché-coulé ! {} coulé.", kind.name()),
        ShotResult::AlreadyShot => "Déjà tiré ici !".to_string(),
    }
}

struct Console<R, W> {
    input: R,
    out: W,
    color: bool,
}

impl<R: BufRead, W: Write> Console<R, W> {
    /// Shows `message` and reads a line. `None` means the player quit
    /// (`q`, `quitter` or end of input).
    fn prompt(&mut self, message: &str) -> io::Result<Option<String>> {
        write!(self.out, "{message}")?;
        self.out.flush()?;
        match read_line(&mut self.input)? {
            Some(line) if !is_quit(&line) => Ok(Some(line)),
            Some(_) => Ok(None),
            None => {
                writeln!(self.out)?;
                Ok(None)
            }
        }
    }

    fn quit(&mut self) -> io::Result<Outcome> {
        writeln!(self.out, "Au revoir !")?;
        self.out.flush()?;
        Ok(Outcome::Quit)
    }

    /// Asks for random or manual placement. `None` if the player quit.
    fn setup_fleet(&mut self, rng: &mut Rng) -> io::Result<Option<Board>> {
        loop {
            let message = "Placement de votre flotte : (a)léatoire ou (m)anuel ? ";
            let Some(line) = self.prompt(message)? else {
                return Ok(None);
            };
            match line.trim().to_lowercase().as_str() {
                "a" | "aléatoire" | "aleatoire" => return Ok(Some(Board::random(rng))),
                "m" | "manuel" => break,
                _ => writeln!(self.out, "Choix invalide. Tapez a ou m.")?,
            }
        }

        writeln!(
            self.out,
            "Pour chaque navire, donnez la case de départ et l'orientation :\n\
             H (vers la droite) ou V (vers le bas), par exemple A5 H ou A5 V."
        )?;
        let mut board = Board::empty();
        for kind in ShipKind::FLEET {
            writeln!(self.out)?;
            for line in self.grid_lines(&board, true) {
                writeln!(self.out, "{line}")?;
            }
            loop {
                let message = format!("{} ({} cases) : ", kind.name(), kind.size());
                let Some(line) = self.prompt(&message)? else {
                    return Ok(None);
                };
                let Some((start, orientation)) = parse_placement(&line) else {
                    writeln!(self.out, "Format invalide. Exemple : A5 H ou A5 V.")?;
                    continue;
                };
                match board.place(kind, start, orientation) {
                    Ok(()) => break,
                    Err(PlacementError::OutOfBounds) => {
                        writeln!(self.out, "Le navire dépasse de la grille. Essayez encore.")?
                    }
                    Err(PlacementError::Overlap) => writeln!(
                        self.out,
                        "Le navire chevauche un autre navire. Essayez encore."
                    )?,
                }
            }
        }
        Ok(Some(board))
    }

    /// Prints the enemy grid (ships hidden unless `reveal`) next to the player's fleet.
    fn show_grids(
        &mut self,
        enemy_title: &str,
        enemy: &Board,
        reveal: bool,
        player: &Board,
    ) -> io::Result<()> {
        let left = self.grid_lines(enemy, reveal);
        let right = self.grid_lines(player, true);
        writeln!(self.out)?;
        writeln!(
            self.out,
            "   {enemy_title:<width$}{GAP}   Votre flotte",
            width = GRID_WIDTH - 3
        )?;
        for (l, r) in left.iter().zip(&right) {
            writeln!(self.out, "{l}{GAP}{r}")?;
        }
        writeln!(
            self.out,
            "Légende : ~ eau/inconnu   B navire   X touché   O à l'eau"
        )
    }

    /// The header and rows of one grid, each exactly `GRID_WIDTH` visible characters.
    fn grid_lines(&self, board: &Board, show_ships: bool) -> Vec<String> {
        let mut header = String::from("  ");
        for col in 0..SIZE {
            header.push(' ');
            header.push(char::from(b'A' + col as u8));
        }
        let mut lines = vec![header];
        for row in 0..SIZE {
            let mut line = format!("{:2}", row + 1);
            for col in 0..SIZE {
                let (symbol, color) = match board.cell(Coord { col, row }) {
                    Cell::Ship(_) if show_ships => ('B', GREEN),
                    Cell::Water | Cell::Ship(_) => ('~', BLUE),
                    Cell::Hit(_) => ('X', RED),
                    Cell::Miss => ('O', YELLOW),
                };
                line.push(' ');
                if self.color {
                    line.push_str(color);
                    line.push(symbol);
                    line.push_str(RESET);
                } else {
                    line.push(symbol);
                }
            }
            lines.push(line);
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(script: &str, seed: u64) -> (Outcome, String) {
        let mut out = Vec::new();
        let outcome = run(script.as_bytes(), &mut out, Rng::from_seed(seed), false).unwrap();
        (outcome, String::from_utf8(out).unwrap())
    }

    fn all_cells() -> String {
        Coord::all().map(|c| format!("{c}\n")).collect()
    }

    #[test]
    fn scripted_game_runs_to_a_winner() {
        let script = format!("a\n{}", all_cells());
        let (outcome, out) = play(&script, 42);
        assert_ne!(outcome, Outcome::Quit);
        assert!(out.contains("Victoire !") || out.contains("Défaite..."));
        assert!(out.contains("Touché-coulé !"));
        assert!(!out.contains("Au revoir"));
    }

    #[test]
    fn player_who_hits_every_ship_wins() {
        // Rebuild the enemy fleet the game will draw: player fleet first, then enemy.
        let seed = 9;
        let mut rng = Rng::from_seed(seed);
        let _player = Board::random(&mut rng);
        let enemy = Board::random(&mut rng);
        let targets: String = Coord::all()
            .filter(|&c| matches!(enemy.cell(c), Cell::Ship(_)))
            .map(|c| format!("{c}\n"))
            .collect();
        let (outcome, out) = play(&format!("a\n{targets}"), seed);
        assert_eq!(outcome, Outcome::PlayerWon);
        assert_eq!(out.matches("ennemi est coulé.").count(), 5);
        assert!(out.contains("Le Porte-avions ennemi est coulé."));
        assert!(out.contains("Victoire ! Vous avez coulé toute la flotte ennemie."));
    }

    #[test]
    fn manual_placement_reprompts_then_plays() {
        let script = "\
            x\n\
            m\n\
            A5\n\
            G1 H\n\
            A1 H\n\
            A1 V\n\
            A2 H\n\
            A3 H\n\
            A4 H\n\
            A5 H\n\
            A1\n\
            A1\n\
            é5\n\
            q\n";
        let (outcome, out) = play(script, 1);
        assert_eq!(outcome, Outcome::Quit);
        assert!(out.contains("Choix invalide."));
        assert!(out.contains("Format invalide."));
        assert!(out.contains("Le navire dépasse de la grille."));
        assert!(out.contains("Le navire chevauche un autre navire."));
        assert!(out.contains("Déjà tiré ici !"));
        assert!(out.contains("Coordonnées invalides. Essayez encore."));
        assert!(out.contains("   A B C D E F G H I J\n 1 B B B B B ~ ~ ~ ~ ~\n"));
        assert!(out.ends_with("Au revoir !\n"));
        // Repeating A1 did not cost a turn: the computer fired exactly once.
        assert_eq!(out.matches("L'ordinateur tire en").count(), 1);
    }

    #[test]
    fn end_of_input_quits_at_any_prompt() {
        for script in ["", "a\n", "m\nA1 H\n", "a\nA1\nB1"] {
            let (outcome, out) = play(script, 5);
            assert_eq!(outcome, Outcome::Quit);
            assert!(out.ends_with("Au revoir !\n"));
        }
    }

    #[test]
    fn plain_output_has_no_escape_codes_but_colour_does() {
        let (_, plain) = play("a\nA1\n", 2);
        assert!(!plain.contains('\x1b'));
        let mut out = Vec::new();
        run("a\nA1\n".as_bytes(), &mut out, Rng::from_seed(2), true).unwrap();
        let coloured = String::from_utf8(out).unwrap();
        assert!(coloured.contains(BLUE) && coloured.contains(GREEN) && coloured.contains(RESET));
    }
}
