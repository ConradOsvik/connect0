//! Four-in-a-row rules and a plain Monte Carlo tree search.

mod board;
mod mcts;
mod rng;

pub use board::{Board, COLS, ROWS, Status};
pub use mcts::{ColumnStats, Search};
