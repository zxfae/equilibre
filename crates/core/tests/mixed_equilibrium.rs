use equilibre_core::normal_form::{is_mixed_equilibrium, Game, MixError};
use equilibre_core::table;

/// Matching pennies: the row player wants the coins to match, the column player wants them to differ.
fn pennies() -> Game {
    table::parse(
        "
                 | Heads  | Tails
        Heads    | 1, -1  | -1, 1
        Tails    | -1, 1  | 1, -1
        ",
    )
    .unwrap()
}

/// Penalty kick, zero-sum: each cell is the shooter's chance of scoring.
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

/// Prisoner's dilemma: betraying is better whatever the other one does.
fn dilemma() -> Game {
    table::parse(
        "
                 | Silent | Betray
        Silent   | 3, 3   | 0, 5
        Betray   | 5, 0   | 1, 1
        ",
    )
    .unwrap()
}

#[test]
fn half_and_half_is_an_equilibrium_of_matching_pennies() {
    let g = pennies();
    assert_eq!(is_mixed_equilibrium(&g, &[0.5, 0.5], &[0.5, 0.5]), Ok(true));
}

#[test]
fn a_column_leaning_to_heads_lets_the_row_player_gain_by_switching() {
    let g = pennies();
    assert_eq!(
        is_mixed_equilibrium(&g, &[0.5, 0.5], &[0.75, 0.25]),
        Ok(false)
    );
}

#[test]
fn half_quarter_quarter_is_the_equilibrium_of_the_penalty_kick() {
    let g = penalty();
    let mix = [0.5, 0.25, 0.25];
    assert_eq!(is_mixed_equilibrium(&g, &mix, &mix), Ok(true));
}

#[test]
fn a_pure_equilibrium_is_a_mixed_equilibrium_with_all_the_weight_on_one_strategy() {
    let g = dilemma();
    let always_betray = [0.0, 1.0];
    assert_eq!(
        is_mixed_equilibrium(&g, &always_betray, &always_betray),
        Ok(true)
    );
}

#[test]
fn a_row_mix_that_does_not_sum_to_one_is_rejected() {
    let g = pennies();
    assert_eq!(
        is_mixed_equilibrium(&g, &[0.9, 0.9], &[0.75, 0.25]),
        Err(MixError::NotSummingToOne { sum: 1.8 })
    );
}

#[test]
fn a_row_mix_with_too_many_entries_is_reported_as_wrong_length() {
    let g = pennies();
    assert_eq!(
        is_mixed_equilibrium(&g, &[0.5, 0.25, 0.25], &[0.5, 0.5]),
        Err(MixError::WrongLength {
            expected: 2,
            found: 3
        })
    );
}

#[test]
fn a_column_mix_with_too_many_entries_is_reported_as_wrong_length() {
    let g = pennies();
    assert_eq!(
        is_mixed_equilibrium(&g, &[0.5, 0.5], &[0.5, 0.25, 0.25]),
        Err(MixError::WrongLength {
            expected: 2,
            found: 3
        })
    );
}

/// very large payoff, both players mix two thirds, one third,
fn payoff_scale() -> Game {
    table::parse(
        "
                 | A                | B
        Up       | 3.7e20, 0        | 0, 3.7e20
        Down     | 0, 7.4e20        | 7.4e20, 0
        ",
    )
    .unwrap()
}

#[test]
fn an_equilibrium_with_payoffs_in_very_large_payoff_survives_rounding() {
    let g = payoff_scale();
    let mix = [2.0 / 3.0, 1.0 / 3.0];
    assert_eq!(is_mixed_equilibrium(&g, &mix, &mix), Ok(true));
}

#[test]
fn a_real_gap_with_very_large_payoffs_is_still_detected() {
    let g = payoff_scale();
    let half = [0.5, 0.5];
    assert_eq!(is_mixed_equilibrium(&g, &half, &half), Ok(false));
}

/// Only losses, up to 4e20: the row player mixes one third, two thirds,
/// the column player four fifths, one fifth.
fn large_losses() -> Game {
    table::parse(
        "
                 | A                 | B
        Up       | -1e20, 0          | 0, -2e20
        Down     | 0, -1e20          | -4e20, 0
        ",
    )
    .unwrap()
}

#[test]
fn an_equilibrium_with_very_large_losses_survives_rounding() {
    let g = large_losses();
    assert_eq!(
        is_mixed_equilibrium(&g, &[1.0 / 3.0, 2.0 / 3.0], &[4.0 / 5.0, 1.0 / 5.0]),
        Ok(true)
    );
}

/// Small payoffs: moving to Up earns the row player one millionth more than Down.
fn tiny_gap() -> Game {
    table::parse(
        "
                 | A            | B
        Up       | 1.000001, 0  | 1.000001, 0
        Down     | 1, 0         | 1, 0
        ",
    )
    .unwrap()
}

#[test]
fn a_tiny_real_gap_with_small_payoffs_is_still_detected() {
    let g = tiny_gap();
    assert_eq!(
        is_mixed_equilibrium(&g, &[0.0, 1.0], &[0.5, 0.5]),
        Ok(false)
    );
}
