//! Reading a two-player game from a plain-text payoff table.
//!
//! The first line names the column player's strategies; each following line
//! starts with a row strategy, then one cell per column holding
//! `row payoff, column payoff`, cells separated by `|`. Empty lines and lines
//! starting with `#` are ignored.
//!
//! ```text
//!         | Left   | Right
//! Top     | 3, 3   | 0, 5
//! Bottom  | 5, 0   | 1, 1
//! ```

use crate::normal_form::{validate, Game};

/// Splits a table line on `|` and trims each cell.
fn cells(line: &str) -> Vec<&str> {
    line.split('|').map(str::trim).collect()
}

/// Parses a payoff table into a game.
pub fn parse(input: &str) -> Result<Game, String> {
    let mut lines = input
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'));

    let (header_line, header) = lines.next().ok_or("empty table")?;
    let header = cells(header);
    if header.len() < 2 {
        return Err(format!(
            "line {header_line}: expected column names separated by `|`"
        ));
    }
    let col_strategies: Vec<String> = header[1..].iter().map(|s| s.to_string()).collect();
    if col_strategies.iter().any(|s| s.is_empty()) {
        return Err(format!("line {header_line}: a column name is empty"));
    }

    let mut row_strategies = Vec::new();
    let mut payoffs = Vec::new();
    for (number, line) in lines {
        let parts = cells(line);
        if parts.len() != col_strategies.len() + 1 {
            return Err(format!(
                "line {number}: expected {} cells after the row name, got {}",
                col_strategies.len(),
                parts.len().saturating_sub(1)
            ));
        }
        if parts[0].is_empty() {
            return Err(format!("line {number}: missing row name"));
        }
        let mut row = Vec::new();
        for cell in &parts[1..] {
            row.push(parse_cell(cell).map_err(|e| format!("line {number}: {e}"))?);
        }
        row_strategies.push(parts[0].to_string());
        payoffs.push(row);
    }
    if row_strategies.is_empty() {
        return Err("the table has no rows".to_string());
    }

    let game = Game {
        row_strategies,
        col_strategies,
        payoffs,
    };
    validate(&game).map_err(|e| format!("invalid game: {e:?}"))?;
    Ok(game)
}

/// Parses `a, b` into a pair of payoffs.
fn parse_cell(cell: &str) -> Result<(f64, f64), String> {
    let (a, b) = cell
        .split_once(',')
        .ok_or_else(|| format!("expected `row payoff, column payoff`, got `{cell}`"))?;
    let number = |s: &str| match s.trim().parse::<f64>() {
        Ok(x) if x.is_finite() => Ok(x),
        _ => Err(format!("`{}` is not a finite number", s.trim())),
    };
    Ok((number(a)?, number(b)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DILEMMA: &str = "
        # prisoner's dilemma
                | Silent | Betray
        Silent  | 3, 3   | 0, 5
        Betray  | 5, 0   | 1, 1
    ";

    #[test]
    fn parses_names_and_payoffs() {
        let game = parse(DILEMMA).unwrap();
        assert_eq!(game.row_strategies, vec!["Silent", "Betray"]);
        assert_eq!(game.col_strategies, vec!["Silent", "Betray"]);
        assert_eq!(game.payoffs[0][1], (0.0, 5.0));
        assert_eq!(game.payoffs[1][0], (5.0, 0.0));
    }

    #[test]
    fn rejects_wrong_cell_count() {
        let err = parse("| A | B\nX | 1, 1\n").unwrap_err();
        assert!(err.starts_with("line 2"));
    }

    #[test]
    fn rejects_bad_cell() {
        let err = parse("| A\nX | 1 2\n").unwrap_err();
        assert!(err.contains("row payoff, column payoff"));
    }

    #[test]
    fn rejects_table_without_rows() {
        assert!(parse("| A | B\n").is_err());
    }

    #[test]
    fn rejects_nan_and_infinity() {
        for bad in ["NaN", "inf", "-inf"] {
            let err = parse(&format!("| A\nX | {bad}, 1\n")).unwrap_err();
            assert!(err.starts_with("line 2"), "{err}");
            assert!(err.contains("not a finite number"), "{err}");
        }
    }
}
