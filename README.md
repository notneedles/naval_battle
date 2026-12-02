# About
Naval battle, also called touch-and-sink, is a board game in which two players must place “ships” on a secret grid and try to “hit” the opposing ships. 
The winner is the one who manages to sink all of the opponent's ships before all of his own are.

## In this version
A single-player game against the computer in the terminal, following the classic French rules. The game text is in French.

- Two 10×10 grids, columns `A`–`J` and rows `1`–`10`: yours, and the computer's hidden one.
- Each side has the same fleet: Porte-avions (5), Croiseur (4), Contre-torpilleur (3), Sous-marin (3) and Torpilleur (2). Ships are horizontal or vertical and may touch but not overlap.
- You shoot first, then turns alternate, one shot each. Every shot is answered with `À l'eau !`, `Touché !` or `Touché-coulé !`.
- The computer shoots at random until it hits, then works around its hits until the ship sinks.
- The first side to sink the whole enemy fleet wins.

No dependencies: only the Rust standard library.

# Installation
```
git clone https://github.com/cpasneedles/naval_battle.git
cd naval_battle
cargo run --release
```
The repository pins the nightly toolchain in `rust-toolchain.toml`, but the code also builds on stable Rust (1.85 or later, for edition 2024).

# How to play
- **Placement**: answer `a` to place your fleet at random, or `m` to place it by hand. By hand, give each ship's first cell and its orientation: `A5 H` extends to the right, `A5 V` extends down.
- **Shooting**: type a coordinate such as `A5` or `j10` (upper or lower case). Shooting a cell twice does not cost your turn.
- **Grids**: each turn shows your shots on the left and your fleet on the right. `~` water or unknown, `B` your ship, `X` hit, `O` miss. Colours are used on a terminal unless `NO_COLOR` is set.
- **Quitting**: type `q` (or `quitter`) at any prompt, or press Ctrl-D.

# Tests
```
cargo test
```
