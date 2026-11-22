use equilibre_core::normal_form::{
    best_response_share, best_responses, equilibrium_share, pure_nash, Game, Player,
};

fn game(rows: &[&str], cols: &[&str], payoffs: Vec<Vec<(f64, f64)>>) -> Game {
    Game {
        row_strategies: rows.iter().map(|s| s.to_string()).collect(),
        col_strategies: cols.iter().map(|s| s.to_string()).collect(),
        payoffs,
    }
}

/// Prisoner's dilemma: both betray.
#[test]
fn prisoners_dilemma_has_one_equilibrium() {
    let g = game(
        &["silent", "betray"],
        &["silent", "betray"],
        vec![vec![(3.0, 3.0), (0.0, 5.0)], vec![(5.0, 0.0), (1.0, 1.0)]],
    );
    assert_eq!(pure_nash(&g), vec![(1, 1)]);
}

/// Freelance quote with strengths (relationship 30 €, portfolio 20 €),
/// payoffs in thousands of euros: both at 515, and I win.
#[test]
fn freelance_with_edge_has_one_equilibrium() {
    let g = game(
        &["me 550", "me 530", "me 515"],
        &["sam 550", "sam 530", "sam 515"],
        vec![
            vec![(11.0, 0.0), (0.0, 10.6), (0.0, 10.3)],
            vec![(10.6, 0.0), (10.6, 0.0), (0.0, 10.3)],
            vec![(10.3, 0.0), (10.3, 0.0), (10.3, 0.0)],
        ],
    );
    assert_eq!(pure_nash(&g), vec![(2, 2)]);
}

/// Meeting up: being together beats being alone, each prefers a different place.
/// Two equilibria: both at the cinema, or both at the restaurant.
#[test]
fn meeting_up_has_two_equilibria() {
    let g = game(
        &["cinema", "restaurant"],
        &["cinema", "restaurant"],
        vec![vec![(2.0, 1.0), (0.0, 0.0)], vec![(0.0, 0.0), (1.0, 2.0)]],
    );
    assert_eq!(pure_nash(&g), vec![(0, 0), (1, 1)]);
}

/// Matching pennies: I want to match, the opponent wants to differ.
/// No pure equilibrium.
#[test]
fn matching_pennies_has_no_pure_equilibrium() {
    let g = game(
        &["heads", "tails"],
        &["heads", "tails"],
        vec![
            vec![(1.0, -1.0), (-1.0, 1.0)],
            vec![(-1.0, 1.0), (1.0, -1.0)],
        ],
    );
    assert_eq!(pure_nash(&g), Vec::<(usize, usize)>::new());
}

fn price_war() -> Game {
    game(
        &["550", "530", "515"],
        &["550", "530", "515"],
        vec![
            vec![(5.5, 5.5), (0.0, 10.6), (0.0, 10.3)],
            vec![(10.6, 0.0), (5.3, 5.3), (0.0, 10.3)],
            vec![(10.3, 0.0), (10.3, 0.0), (5.15, 5.15)],
        ],
    )
}

fn meeting_up() -> Game {
    game(
        &["cinema", "restaurant"],
        &["cinema", "restaurant"],
        vec![vec![(2.0, 1.0), (0.0, 0.0)], vec![(0.0, 0.0), (1.0, 2.0)]],
    )
}

fn matching_pennies() -> Game {
    game(
        &["heads", "tails"],
        &["heads", "tails"],
        vec![
            vec![(1.0, -1.0), (-1.0, 1.0)],
            vec![(-1.0, 1.0), (1.0, -1.0)],
        ],
    )
}

/// No round played: nothing to measure, and no division by zero.
#[test]
fn share_of_an_empty_match_is_zero() {
    assert_eq!(equilibrium_share(&price_war(), &[]), 0.0);
}

/// Price war: 515/515 comes up in rounds 2 and 4.
#[test]
fn share_counts_rounds_on_the_equilibrium() {
    let moves = [(0, 0), (2, 2), (1, 2), (2, 2)];
    assert_eq!(equilibrium_share(&price_war(), &moves), 0.5);
}

/// Meeting up: any of the two equilibria counts, and the same one can count twice.
#[test]
fn share_counts_every_equilibrium() {
    let moves = [(0, 0), (1, 1), (0, 1), (1, 1)];
    assert_eq!(equilibrium_share(&meeting_up(), &moves), 0.75);
}

/// Matching pennies: no equilibrium, so no round can be on one.
#[test]
fn share_is_zero_without_equilibrium() {
    let moves = [(0, 0), (0, 1), (1, 0), (1, 1)];
    assert_eq!(equilibrium_share(&matching_pennies(), &moves), 0.0);
}

fn freelance_with_edge() -> Game {
    game(
        &["me 550", "me 530", "me 515"],
        &["sam 550", "sam 530", "sam 515"],
        vec![
            vec![(11.0, 0.0), (0.0, 10.6), (0.0, 10.3)],
            vec![(10.6, 0.0), (10.6, 0.0), (0.0, 10.3)],
            vec![(10.3, 0.0), (10.3, 0.0), (10.3, 0.0)],
        ],
    )
}

/// Against 550, undercutting by one step pays more than going to the floor.
#[test]
fn best_response_to_550_is_530() {
    assert_eq!(best_responses(&price_war(), Player::Row, 0), vec![1]);
}

/// Against 530, only 515 wins the project.
#[test]
fn best_response_to_530_is_515() {
    assert_eq!(best_responses(&price_war(), Player::Row, 1), vec![2]);
}

/// Against 515, matching it and splitting beats losing.
#[test]
fn best_response_to_515_is_515() {
    assert_eq!(best_responses(&price_war(), Player::Row, 2), vec![2]);
}

/// When I quote 515 with my edge, Sam earns nothing whatever he does:
/// all three of his prices are best responses.
#[test]
fn column_player_ties_on_every_strategy() {
    assert_eq!(
        best_responses(&freelance_with_edge(), Player::Column, 2),
        vec![0, 1, 2]
    );
}

/// A against a bot that always quotes 550: 530 is the best reply, 515 wins
/// the project but is not the best reply.
const AGAINST_BOT_550: [(usize, usize); 4] = [(0, 0), (1, 0), (2, 0), (1, 0)];

#[test]
fn row_best_response_share_against_a_fixed_bot() {
    assert_eq!(
        best_response_share(&price_war(), Player::Row, &AGAINST_BOT_550),
        0.5
    );
}

/// The bot never adapts, so it never plays a best response to A.
#[test]
fn column_best_response_share_of_a_fixed_bot() {
    assert_eq!(
        best_response_share(&price_war(), Player::Column, &AGAINST_BOT_550),
        0.0
    );
}

#[test]
fn best_response_share_of_an_empty_match_is_zero() {
    assert_eq!(best_response_share(&price_war(), Player::Row, &[]), 0.0);
}
