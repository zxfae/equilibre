//! Two-player games in normal form: strategies and a payoff matrix.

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

/// Share of observed rounds (between 0 and 1) in which `player` played a best
/// response to what the opponent actually played that round. `moves` lists
/// each round as `(row choice, column choice)`.
pub fn best_response_share(game: &Game, player: Player, moves: &[(usize, usize)]) -> f64 {
    share_of_rounds(moves, |r, c| match player {
        Player::Row => best_responses(game, Player::Row, c).contains(&r),
        Player::Column => best_responses(game, Player::Column, r).contains(&c),
    })
}
