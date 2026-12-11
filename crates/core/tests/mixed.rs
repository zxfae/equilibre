use equilibre_core::normal_form::{expected_payoff, Game, MixError, Player};
use equilibre_core::table;

/// Penalty kick, zero-sum: each cell is the shooter's chance of scoring,
/// and the goalkeeper loses what the shooter scores.
fn penalty() -> Game {
    table::parse(
        "
                  | Left       | Center     | Right
        Left      | 0.5, -0.5  | 1, -1      | 1, -1
        Center    | 1, -1      | 0, 0       | 1, -1
        Right     | 1, -1      | 1, -1      | 0, 0
        ",
    )
    .unwrap()
}

/// The goalkeeper's equilibrium mix: left half the time, center and right a quarter each.
const GOALKEEPER_EQUILIBRIUM: [f64; 3] = [0.5, 0.25, 0.25];

#[test]
fn shooting_left_against_the_equilibrium_scores_three_quarters() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 0, &GOALKEEPER_EQUILIBRIUM),
        Ok(0.75)
    );
}

#[test]
fn shooting_center_against_the_equilibrium_scores_three_quarters() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 1, &GOALKEEPER_EQUILIBRIUM),
        Ok(0.75)
    );
}

#[test]
fn shooting_right_against_the_equilibrium_scores_three_quarters() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 2, &GOALKEEPER_EQUILIBRIUM),
        Ok(0.75)
    );
}

/// The goalkeeper moves one dive from left to center (3, 3, 2 out of 8):
/// shooting left now scores more, so the deviation can be exploited.
#[test]
fn shooting_left_exploits_a_goalkeeper_who_leaves_the_left() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 0, &[0.375, 0.375, 0.25]),
        Ok(0.8125)
    );
}

/// From the goalkeeper's side: always diving left against the shooter's
/// equilibrium mix concedes three quarters of a goal per shot.
#[test]
fn diving_left_against_the_shooter_equilibrium_concedes_three_quarters() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Column, 0, &[0.5, 0.25, 0.25]),
        Ok(-0.75)
    );
}

/// A mix that always plays the same strategy gives back the plain cell.
#[test]
fn a_pure_mix_gives_the_cell_payoff() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 0, &[1.0, 0.0, 0.0]),
        Ok(0.5)
    );
}

/// The penalty table is symmetric, so it cannot tell whether the column
/// player reads its own column. This table is not: the column player sticks
/// to B against a row player who mixes half and half, and gets ½ × 2 + ½ × 4.
#[test]
fn the_column_player_reads_its_own_column_in_an_asymmetric_game() {
    let g = table::parse(
        "
                  | A      | B
        Up        | 3, 1   | 0, 2
        Down      | 1, 0   | 2, 4
        ",
    )
    .unwrap();
    assert_eq!(expected_payoff(&g, Player::Column, 1, &[0.5, 0.5]), Ok(3.0));
}

/// Strategies are numbered from 0: the shooter has 0, 1 and 2, so 3 is the
/// first one that does not exist.
#[test]
fn an_unknown_own_strategy_is_rejected() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 3, &GOALKEEPER_EQUILIBRIUM),
        Err(MixError::UnknownStrategy {
            strategy: 3,
            count: 3
        })
    );
}

/// The goalkeeper has three strategies, so the mix needs three frequencies.
#[test]
fn a_mix_of_the_wrong_length_is_rejected() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 0, &[0.5, 0.5]),
        Err(MixError::WrongLength {
            expected: 3,
            found: 2
        })
    );
}

#[test]
fn a_frequency_that_is_not_a_number_is_rejected() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 0, &[f64::NAN, 0.25, 0.25]),
        Err(MixError::NonFinite { strategy: 0 })
    );
}

/// The frequencies still add up to 1, so the negative one is the only defect.
#[test]
fn a_negative_frequency_is_rejected() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 0, &[1.25, -0.25, 0.0]),
        Err(MixError::Negative { strategy: 1 })
    );
}

#[test]
fn frequencies_that_do_not_add_up_to_one_are_rejected() {
    let g = penalty();
    assert_eq!(
        expected_payoff(&g, Player::Row, 0, &[3.0, 6.0, 2.0]),
        Err(MixError::NotSummingToOne { sum: 11.0 })
    );
}
