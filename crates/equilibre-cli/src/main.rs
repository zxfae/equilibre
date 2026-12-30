//! `equilibre`: solve a two-player game written as a payoff table.
//!
//! Input: a table with `|` between columns. The first line names the column
//! player's strategies; each following line starts with a row strategy, then one
//! cell per column holding `row payoff, column payoff`. Empty lines and lines
//! starting with `#` are ignored. Use `-` to read from standard input.
//!
//! ```text
//!         | Left   | Right
//! Top     | 3, 3   | 0, 5
//! Bottom  | 5, 0   | 1, 1
//! ```

use std::io::Read;
use std::process::ExitCode;

use equilibre_core::normal_form::{iterated_elimination, pure_nash, Game};
use equilibre_core::table::parse;

const USAGE: &str = "usage: equilibre <file>   (a payoff table, `-` for stdin)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = match args.as_slice() {
        [path] if path != "-h" && path != "--help" => path,
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    let input = match read_input(path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("error: cannot read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };

    match parse(&input) {
        Ok(game) => {
            print!("{}", report(&game));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn read_input(path: &str) -> std::io::Result<String> {
    if path == "-" {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text)?;
        Ok(text)
    } else {
        std::fs::read_to_string(path)
    }
}

fn names(all: &[String], picked: &[usize]) -> String {
    if picked.is_empty() {
        "-".to_string()
    } else {
        picked
            .iter()
            .map(|&i| all[i].as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn number(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{x:.0}")
    } else {
        format!("{x}")
    }
}

/// Builds the text report: elimination round by round, then the equilibria.
fn report(game: &Game) -> String {
    let rows = game.row_strategies();
    let cols = game.col_strategies();
    let mut out = String::new();

    out += &format!("Game     {} x {}\n", rows.len(), cols.len());
    out += &format!("Rows     {}\n", rows.join(", "));
    out += &format!("Columns  {}\n\n", cols.join(", "));

    let elimination = iterated_elimination(game);
    out += "Iterated elimination of strictly dominated strategies\n";
    if elimination.rounds.is_empty() {
        out += "  nothing is dominated\n";
    }
    for (i, round) in elimination.rounds.iter().enumerate() {
        out += &format!(
            "  round {}  rows: {}  columns: {}\n",
            i + 1,
            names(rows, &round.rows),
            names(cols, &round.cols)
        );
    }
    out += &format!(
        "  left     rows: {}  columns: {}\n",
        names(rows, &elimination.rows),
        names(cols, &elimination.cols)
    );
    let depth = elimination.rounds.len();
    out += &format!(
        "  depth    {depth} round{}\n\n",
        if depth == 1 { "" } else { "s" }
    );

    let equilibria = pure_nash(game);
    out += "Pure Nash equilibria\n";
    if equilibria.is_empty() {
        out += "  none: every cell leaves someone wanting to switch,\n";
        out += "  so the players must randomize (mixed strategies)\n";
    }
    for (r, c) in equilibria {
        let (a, b) = game.payoffs()[r][c];
        out += &format!(
            "  ({}, {})  payoffs {}, {}\n",
            rows[r],
            cols[c],
            number(a),
            number(b)
        );
    }
    out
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
    fn report_shows_rounds_and_equilibrium() {
        let text = report(&parse(DILEMMA).unwrap());
        assert!(text.contains("round 1  rows: Silent  columns: Silent"));
        assert!(text.contains("depth    1 round\n"));
        assert!(text.contains("(Betray, Betray)  payoffs 1, 1"));
    }

    #[test]
    fn report_explains_missing_equilibrium() {
        let pennies = "| H | T\nH | 1, -1 | -1, 1\nT | -1, 1 | 1, -1\n";
        let text = report(&parse(pennies).unwrap());
        assert!(text.contains("nothing is dominated"));
        assert!(text.contains("mixed strategies"));
    }
}
