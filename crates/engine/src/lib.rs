//! Four-in-a-row rules and two Monte Carlo tree searches: a plain one, and one
//! guided by a neural network.

mod board;
mod guided;
mod mcts;
mod network;
mod rng;

pub use board::{Board, COLS, ROWS, Status};
pub use guided::{Evaluation, GuidedSearch};
pub use mcts::{ColumnStats, Search};
pub use network::Network;
pub use rng::Rng;
