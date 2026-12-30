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
/// Construct a game with [`Game::new`] or [`crate::table::parse`]. Both
/// validate the matrix before exposing it for read-only access.
#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    row_strategies: Vec<String>,
    col_strategies: Vec<String>,
    payoffs: Vec<Vec<(f64, f64)>>,
}

impl Game {
    /// Build a game, rejecting missing strategies, mismatched dimensions
    /// and non-finite payoffs with the same errors as [`validate`].
    pub fn new(
        row_strategies: Vec<String>,
        col_strategies: Vec<String>,
        payoffs: Vec<Vec<(f64, f64)>>,
    ) -> Result<Self, GameError> {
        let game = Self {
            row_strategies,
            col_strategies,
            payoffs,
        };
        validate(&game)?;
        Ok(game)
    }

    /// The row player's strategies, in matrix order.
    pub fn row_strategies(&self) -> &[String] {
        &self.row_strategies
    }

    /// The column player's strategies, in matrix order.
    pub fn col_strategies(&self) -> &[String] {
        &self.col_strategies
    }

    /// Payoff pairs indexed by row, then column.
    pub fn payoffs(&self) -> &[Vec<(f64, f64)>] {
        &self.payoffs
    }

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
