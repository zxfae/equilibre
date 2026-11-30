//! The game itself: players, strategies, payoffs, and the checks a game must pass.

/// Which player we look at: the one choosing a row, or the one choosing a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    Row,
    Column,
}

impl Player {
    /// The other player.
    pub fn opponent(self) -> Player {
        match self {
            Player::Row => Player::Column,
            Player::Column => Player::Row,
        }
    }
}

/// A two-player game in normal form.
///
/// `payoffs[r][c]` is `(row payoff, column payoff)` when the row player
/// plays strategy `r` and the column player plays strategy `c`.
///
/// The solving functions assume a valid game: check games built by hand
/// with [`validate`] first. [`crate::table::parse`] already does.
#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub row_strategies: Vec<String>,
    pub col_strategies: Vec<String>,
    pub payoffs: Vec<Vec<(f64, f64)>>,
}

impl Game {
    /// Payoff of `player` when they play `own` and the opponent plays `opponent`.
    pub fn payoff(&self, player: Player, own: usize, opponent: usize) -> f64 {
        match player {
            Player::Row => self.payoffs[own][opponent].0,
            Player::Column => self.payoffs[opponent][own].1,
        }
    }

    /// Number of strategies available to `player`.
    pub fn strategy_count(&self, player: Player) -> usize {
        match player {
            Player::Row => self.row_strategies.len(),
            Player::Column => self.col_strategies.len(),
        }
    }
}

/// Why a game cannot be solved.
#[derive(Debug, Clone, PartialEq)]
pub enum GameError {
    /// A player has no strategy.
    NoStrategies,
    /// The payoff matrix does not have one row per row strategy.
    RowCount { expected: usize, found: usize },
    /// A payoff row does not have one cell per column strategy.
    RowLength {
        row: usize,
        expected: usize,
        found: usize,
    },
    /// A payoff is NaN or infinite: comparisons with it are meaningless.
    NonFinite { row: usize, col: usize },
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::NoStrategies => write!(f, "a player has no strategy"),
            GameError::RowCount { expected, found } => {
                write!(f, "{found} payoff rows, expected {expected}")
            }
            GameError::RowLength {
                row,
                expected,
                found,
            } => {
                write!(
                    f,
                    "row {} has {found} payoffs, expected {expected}",
                    row + 1
                )
            }
            GameError::NonFinite { row, col } => {
                write!(
                    f,
                    "payoff at row {}, column {} is not a finite number",
                    row + 1,
                    col + 1
                )
            }
        }
    }
}
/// Checks that the payoff matrix matches the strategy lists and that every
/// payoff is a finite number.
pub fn validate(game: &Game) -> Result<(), GameError> {
    let rows = game.row_strategies.len();
    let cols = game.col_strategies.len();
    if rows == 0 || cols == 0 {
        return Err(GameError::NoStrategies);
    }
    if game.payoffs.len() != rows {
        return Err(GameError::RowCount {
            expected: rows,
            found: game.payoffs.len(),
        });
    }
    for (r, row) in game.payoffs.iter().enumerate() {
        if row.len() != cols {
            return Err(GameError::RowLength {
                row: r,
                expected: cols,
                found: row.len(),
            });
        }
        for (c, &(a, b)) in row.iter().enumerate() {
            if !a.is_finite() || !b.is_finite() {
                return Err(GameError::NonFinite { row: r, col: c });
            }
        }
    }
    Ok(())
}
