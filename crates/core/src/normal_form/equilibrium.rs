//! Best responses and pure-strategy Nash equilibria.

use super::{Game, Player};

/// Best responses of `player` when the opponent plays strategy `opponent`:
/// every strategy that pays the most against it, in table order (several on a tie).
pub fn best_responses(game: &Game, player: Player, opponent: usize) -> Vec<usize> {
    let payoff = |own: usize| game.payoff(player, own, opponent);
    let n = game.strategy_count(player);

    let best = (0..n).map(payoff).fold(f64::NEG_INFINITY, f64::max);
    (0..n).filter(|&s| payoff(s) == best).collect()
}

/// Pure-strategy Nash equilibria: every cell `(row, col)` where each player's
/// payoff is a best response to the other's strategy, in table order. Empty when
/// the game has no pure equilibrium.
pub fn pure_nash(game: &Game) -> Vec<(usize, usize)> {
    let mut equilibria = Vec::new();

    for r in 0..game.strategy_count(Player::Row) {
        for c in 0..game.strategy_count(Player::Column) {
            let row_ok = best_responses(game, Player::Row, c).contains(&r);
            let col_ok = best_responses(game, Player::Column, r).contains(&c);
            if row_ok && col_ok {
                equilibria.push((r, c));
            }
        }
    }
    equilibria
}
