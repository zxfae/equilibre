//! Best responses and pure-strategy Nash equilibria.

use super::{Game, Player};

/// Best responses of `player` when the opponent plays strategy `opponent`:
/// every strategy that pays the most against it, in table order (several on a tie).
pub fn best_responses(game: &Game, player: Player, opponent: usize) -> Vec<usize> {
    let payoff = |own: usize| game.payoff(player, own, opponent);
    let n = game.strategy_count(player);

    let mut best = f64::NEG_INFINITY;

    for s in 0..n {
        if payoff(s) > best {
            best = payoff(s);
        }
    }

    let mut responses = Vec::new();

    for s in 0..n {
        if payoff(s) == best {
            responses.push(s);
        }
    }

    responses
}

/// Pure-strategy Nash equilibria: every cell `(row, col)` where each player's
/// payoff is a best response to the other's strategy, in table order. Empty when
/// the game has no pure equilibrium.
pub fn pure_nash(game: &Game) -> Vec<(usize, usize)> {
    let mut equilibria: Vec<(usize, usize)> = Vec::new();
    let rows: Vec<usize> = (0..game.row_strategies.len()).collect();
    let cols: Vec<usize> = (0..game.col_strategies.len()).collect();

    for &r in &rows {
        for &c in &cols {
            let row_ok = best_responses(game, Player::Row, c).contains(&r);
            let col_ok = best_responses(game, Player::Column, r).contains(&c);
            if row_ok && col_ok {
                equilibria.push((r, c));
            }
        }
    }
    equilibria
}
