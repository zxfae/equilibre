use equilibre_core::normal_form::{validate, Game, GameError};

fn game(rows: usize, cols: usize, payoffs: Vec<Vec<(f64, f64)>>) -> Game {
    Game {
        row_strategies: (0..rows).map(|i| format!("r{i}")).collect(),
        col_strategies: (0..cols).map(|i| format!("c{i}")).collect(),
        payoffs,
    }
}

#[test]
fn accepts_a_well_formed_game() {
    let g = game(
        2,
        2,
        vec![vec![(3.0, 3.0), (0.0, 5.0)], vec![(5.0, 0.0), (1.0, 1.0)]],
    );
    assert_eq!(validate(&g), Ok(()));
}

#[test]
fn rejects_a_game_without_strategies() {
    assert_eq!(validate(&game(0, 2, vec![])), Err(GameError::NoStrategies));
}

#[test]
fn rejects_a_missing_row() {
    let g = game(2, 2, vec![vec![(3.0, 3.0), (0.0, 5.0)]]);
    assert_eq!(
        validate(&g),
        Err(GameError::RowCount {
            expected: 2,
            found: 1
        })
    );
}

#[test]
fn rejects_a_short_row() {
    let g = game(2, 2, vec![vec![(3.0, 3.0), (0.0, 5.0)], vec![(5.0, 0.0)]]);
    assert_eq!(
        validate(&g),
        Err(GameError::RowLength {
            row: 1,
            expected: 2,
            found: 1
        })
    );
}

#[test]
fn rejects_nan() {
    let g = game(1, 2, vec![vec![(1.0, 1.0), (f64::NAN, 0.0)]]);
    assert_eq!(validate(&g), Err(GameError::NonFinite { row: 0, col: 1 }));
}

#[test]
fn rejects_infinity() {
    let g = game(1, 1, vec![vec![(0.0, f64::NEG_INFINITY)]]);
    assert_eq!(validate(&g), Err(GameError::NonFinite { row: 0, col: 0 }));
}

/// Errors read as sentences, with rows and columns counted from 1.
#[test]
fn errors_read_as_sentences() {
    assert_eq!(
        GameError::NoStrategies.to_string(),
        "a player has no strategy"
    );
    assert_eq!(
        GameError::RowCount {
            expected: 3,
            found: 2
        }
        .to_string(),
        "2 payoff rows, expected 3"
    );
    assert_eq!(
        GameError::RowLength {
            row: 1,
            expected: 3,
            found: 2
        }
        .to_string(),
        "row 2 has 2 payoffs, expected 3"
    );
    assert_eq!(
        GameError::NonFinite { row: 0, col: 1 }.to_string(),
        "payoff at row 1, column 2 is not a finite number"
    );
}
