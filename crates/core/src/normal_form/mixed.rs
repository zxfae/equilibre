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

/// Whether `row_mix` and `column_mix` form a mixed Nash equilibrium: neither player can
/// do better with a pure strategy than with their own mix, against the other's mix.
/// Checking pure strategies is enough, since a mix is an average of them.
/// A pure equilibrium is the case where each mix puts all its weight on one strategy.
/// Both mixes are validated first, with the errors of [`expected_payoff`].
pub fn is_mixed_equilibrium(
    game: &Game,
    row_mix: &[f64],
    column_mix: &[f64],
) -> Result<bool, MixError> {
    if row_mix.len() != game.strategy_count(Player::Row) {
        return Err(MixError::WrongLength {
            expected: game.strategy_count(Player::Row),
            found: row_mix.len(),
        });
    }

    let mut row_mix_payoff = 0.0;
    let mut best_row_payoff = f64::NEG_INFINITY;
    for (i, &p) in row_mix.iter().enumerate() {
        let payoff = expected_payoff(game, Player::Row, i, column_mix)?;
        if payoff > best_row_payoff {
            best_row_payoff = payoff;
        }
        row_mix_payoff += p * payoff;
    }

    let mut column_mix_payoff = 0.0;
    let mut best_column_payoff = f64::NEG_INFINITY;
    for (i, &p) in column_mix.iter().enumerate() {
        let payoff = expected_payoff(game, Player::Column, i, row_mix)?;
        if payoff > best_column_payoff {
            best_column_payoff = payoff;
        }
        column_mix_payoff += p * payoff;
    }

    let mut largest = 0.0_f64;
    for row in game.payoffs() {
        for &(row_gain, column_gain) in row {
            largest = largest.max(row_gain.abs()).max(column_gain.abs());
        }
    }

    let margin = 1e-9 * largest.max(1.0);

    if best_row_payoff > row_mix_payoff + margin {
        return Ok(false);
    }
    if best_column_payoff > column_mix_payoff + margin {
        return Ok(false);
    }
    Ok(true)
}
