//! Measures on observed play: how often real moves match the theory.

use super::{best_responses, pure_nash, Game, Player};

///Share of rounds(between 0 and 1) for which 'test(row,col)' is true.
///Enpty gives 0
fn share_of_rounds(moves: &[(usize, usize)], test: impl Fn(usize, usize) -> bool) -> f64 {
    if moves.is_empty() {
        return 0.0;
    }
    let mut count = 0;
    for &(r, c) in moves {
        if test(r, c) {
            count += 1;
        }
    }
    count as f64 / moves.len() as f64
}

/// Share of observed rounds (between 0 and 1) played on a pure Nash
/// equilibrium. `moves` lists each round as `(row choice, column choice)`.
/// Measures how close real play came to the theory.
pub fn equilibrium_share(game: &Game, moves: &[(usize, usize)]) -> f64 {
    let equilibria = pure_nash(game);
    share_of_rounds(moves, |r, c| equilibria.contains(&(r, c)))
}

/// Share of observed rounds (between 0 and 1) in which `player` played a best
/// response to what the opponent actually played that round. `moves` lists
/// each round as `(row choice, column choice)`.
pub fn best_response_share(game: &Game, player: Player, moves: &[(usize, usize)]) -> f64 {
    share_of_rounds(moves, |r, c| match player {
        Player::Row => best_responses(game, Player::Row, c).contains(&r),
        Player::Column => best_responses(game, Player::Column, r).contains(&c),
    })
}
