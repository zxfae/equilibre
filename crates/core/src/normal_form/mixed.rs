//! Mixed strategies: players who randomize over their strategies.

use super::{Game, Player};

/// Why a mixed strategy cannot be used.
#[derive(Debug, Clone, PartialEq)]
pub enum MixError {
    /// The player's own strategy does not exist.
    UnknownStrategy { strategy: usize, count: usize },
    /// The mix does not have one frequency per opponent strategy.
    WrongLength { expected: usize, found: usize },
    /// A frequency is NaN or infinite.
    NonFinite { strategy: usize },
    /// A frequency is below zero.
    Negative { strategy: usize },
    /// The frequencies do not add up to 1.
    NotSummingToOne { sum: f64 },
}

impl std::fmt::Display for MixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MixError::UnknownStrategy { strategy, count } => {
                write!(
                    f,
                    "strategy {} does not exist, there are {count}",
                    strategy + 1
                )
            }
            MixError::WrongLength { expected, found } => {
                write!(f, "{found} frequencies, expected {expected}")
            }
            MixError::NonFinite { strategy } => {
                write!(f, "frequency {} is not a finite number", strategy + 1)
            }
            MixError::Negative { strategy } => {
                write!(f, "frequency {} is negative", strategy + 1)
            }
            MixError::NotSummingToOne { sum } => {
                write!(f, "frequencies add up to {sum}, expected 1")
            }
        }
    }
}

/// Expected payoff of `player` when they play strategy `own` and the opponent
/// randomizes with `opponent_mix`: `opponent_mix[o]` is how often the opponent
/// plays strategy `o`, as a fraction of 1.
pub fn expected_payoff(
    game: &Game,
    player: Player,
    own: usize,
    opponent_mix: &[f64],
) -> Result<f64, MixError> {
    if own >= game.strategy_count(player) {
        return Err(MixError::UnknownStrategy {
            strategy: own,
            count: game.strategy_count(player),
        });
    }

    if game.strategy_count(player.opponent()) != opponent_mix.len() {
        return Err(MixError::WrongLength {
            expected: game.strategy_count(player.opponent()),
            found: opponent_mix.len(),
        });
    }
    let mut total = 0.0;
    let mut sum = 0.0;

    for (i, &p) in opponent_mix.iter().enumerate() {
        if !p.is_finite() {
            return Err(MixError::NonFinite { strategy: i });
        }
        if p < 0.0 {
            return Err(MixError::Negative { strategy: i });
        }
        sum += p;
        total += p * game.payoff(player, own, i);
    }

    if (sum - 1.0).abs() > 1e-9 {
        return Err(MixError::NotSummingToOne { sum });
    }

    Ok(total)
}
