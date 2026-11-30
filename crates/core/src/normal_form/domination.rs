//! Strict and weak domination, and iterated elimination of strictly dominated strategies.

use super::{Game, Player};

/// True if, for `player`, strategy `a` pays strictly more than strategy `b`
/// against every strategy of the opponent.
pub fn strictly_dominates(game: &Game, player: Player, a: usize, b: usize) -> bool {
    let n = game.strategy_count(player.opponent());
    let all: Vec<usize> = (0..n).collect();
    strictly_dominates_among(game, player, a, b, &all)
}

/// True if, for `player`, strategy `a` pays strictly more than strategy `b`
/// against every strategy of the opponent listed in `opponents`
/// (the ones still in play during iterated elimination).
pub fn strictly_dominates_among(
    game: &Game,
    player: Player,
    a: usize,
    b: usize,
    opponents: &[usize],
) -> bool {
    let payoff = |own: usize, opponent: usize| game.payoff(player, own, opponent);

    for &o in opponents {
        if payoff(a, o) <= payoff(b, o) {
            return false;
        }
    }
    true
}

/// True if, for `player`, strategy `a` never pays less than strategy `b`
/// and pays strictly more against at least one strategy of the opponent.
pub fn weakly_dominates(game: &Game, player: Player, a: usize, b: usize) -> bool {
    let mut strictly_better = false;
    let payoff = |own: usize, opponent: usize| game.payoff(player, own, opponent);

    let n = game.strategy_count(player.opponent());

    for c in 0..n {
        if payoff(a, c) > payoff(b, c) {
            strictly_better = true;
        }
        if payoff(a, c) < payoff(b, c) {
            return false;
        }
    }
    strictly_better
}

/// Strategies removed during one round of iterated elimination, as indices
/// into the original game. Both players are checked against the same table,
/// so everything dominated at the start of the round is removed together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub rows: Vec<usize>,
    pub cols: Vec<usize>,
}

/// Result of iterated elimination of strictly dominated strategies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elimination {
    /// One entry per round, in order. Its length is the number of rounds.
    pub rounds: Vec<Round>,
    /// Row strategies left at the end, as indices into the original game.
    pub rows: Vec<usize>,
    /// Column strategies left at the end, as indices into the original game.
    pub cols: Vec<usize>,
}

/// Removes strictly dominated strategies, round after round, until none is
/// left. In each round, every strategy dominated in the current table, for
/// either player, is removed at once.
pub fn iterated_elimination(game: &Game) -> Elimination {
    let mut rows: Vec<usize> = (0..game.row_strategies.len()).collect();
    let mut cols: Vec<usize> = (0..game.col_strategies.len()).collect();
    let mut rounds = Vec::new();

    loop {
        let mut dead_row: Vec<usize> = Vec::new();
        for &x in &rows {
            for &y in &rows {
                if y != x && strictly_dominates_among(game, Player::Row, y, x, &cols) {
                    dead_row.push(x);
                    break;
                }
            }
        }
        let mut dead_cols: Vec<usize> = Vec::new();
        for &x in &cols {
            for &y in &cols {
                if y != x && strictly_dominates_among(game, Player::Column, y, x, &rows) {
                    dead_cols.push(x);
                    break;
                }
            }
        }
        if dead_row.is_empty() && dead_cols.is_empty() {
            break;
        }
        rows.retain(|r| !dead_row.contains(r));
        cols.retain(|c| !dead_cols.contains(c));

        rounds.push(Round {
            rows: dead_row,
            cols: dead_cols,
        });
    }
    Elimination { rounds, rows, cols }
}
