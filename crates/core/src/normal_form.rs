//! Two-player games in normal form: strategies and a payoff matrix.

mod domination;
mod equilibrium;
mod game;
mod measures;

pub use domination::*;
pub use equilibrium::*;
pub use game::*;
pub use measures::*;
