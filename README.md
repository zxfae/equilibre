# Équilibre

[![CI](https://github.com/zxfae/equilibre/actions/workflows/ci.yml/badge.svg)](https://github.com/zxfae/equilibre/actions/workflows/ci.yml)

Game theory building blocks in Rust: pure, deterministic and fully tested.

Équilibre is a lab where I learn game theory by implementing it, then apply it to real
systems: protocol incentives, blockchain consensus, cryptography, fintech.
Notes on what I learn along the way: [zxfae/TIL](https://github.com/zxfae/TIL).

> [!NOTE]
> Work in progress. The tests are written first, the implementations follow.

## Principles

- **Deterministic core.** Rules, payoffs and equilibria are computed by plain code, never guessed.
- **No dependencies.** `equilibre-core` depends on nothing, so every block can be reused anywhere.
- **Tests first.** Each concept starts with hand-solved examples turned into tests. The Rust
  examples in this README are tests too.
- **Cross-checked.** The pure equilibria that `equilibre` finds in every file of `examples/` match
  those of [Nashpy](https://github.com/drvinceknight/Nashpy), an established Python library.
  Run the check with `scripts/check_nashpy.py`; continuous integration runs it on every change.

## Modules

| Module | Covers | Concepts |
|---|---|---|
| [`keynes`](crates/core/src/keynes.rs) | Keynesian beauty contest: pick a number, the closest to ⅔ of the average wins | best response, iterated reasoning (level-k), iterated elimination of dominated strategies, Nash equilibrium |
| [`normal_form`](crates/core/src/normal_form.rs) | Any two-player game written as a payoff matrix, such as the prisoner's dilemma | strict and weak domination, iterated elimination of strictly dominated strategies, depth of reasoning, best responses, pure Nash equilibria, measures of observed play, expected payoff against a mixed strategy, mixed Nash equilibrium check |

## Library

### Iterated elimination

A two-player game is a payoff matrix: `payoffs[row][col]` holds the row player's payoff,
then the column player's. `iterated_elimination` removes strictly dominated strategies,
round after round, and returns what was removed in each round and what is left.

```text
            Left     Center   Right
Top        (2, 1)   (3, 3)   (0, 2)
Middle     (1, 2)   (4, 3)   (1, 0)
Bottom     (0, 4)   (2, 2)   (5, 1)
```

```rust
use equilibre_core::normal_form::{iterated_elimination, Game};

let game = Game::new(
    vec!["top".into(), "middle".into(), "bottom".into()],
    vec!["left".into(), "center".into(), "right".into()],
    vec![
        vec![(2.0, 1.0), (3.0, 3.0), (0.0, 2.0)],
        vec![(1.0, 2.0), (4.0, 3.0), (1.0, 0.0)],
        vec![(0.0, 4.0), (2.0, 2.0), (5.0, 1.0)],
    ],
).unwrap();

let result = iterated_elimination(&game);
assert_eq!(result.rounds.len(), 4); // Right, then Bottom, then Left, then Top
assert_eq!(result.rows, vec![1]); // Middle
assert_eq!(result.cols, vec![1]); // Center
```

Each round removes, at once, every strategy that is strictly dominated for either player.
Bottom only becomes dominated once Right is gone: each removal makes the next one possible.

The number of rounds measures how far the players must reason about each other to reach
the result. The prisoner's dilemma takes a single round; this game takes four.

Only strict domination is used, so the result never depends on the order of removal.
`strictly_dominates` and `weakly_dominates` are also available to compare two strategies
directly.

### Reading a table

`table::parse` builds a `Game` from the plain-text format used in `examples/*.game`, so any
tool can load the same files.

```rust
use equilibre_core::{normal_form::pure_nash, table};

let game = table::parse("
           | Silent | Betray
    Silent | 3, 3   | 0, 5
    Betray | 5, 0   | 1, 1
").unwrap();
assert_eq!(pure_nash(&game), vec![(1, 1)]); // both betray
```

Build a game with `Game::new(rows, columns, payoffs)` instead of a struct literal.
The fields are now private: use `row_strategies()`, `col_strategies()` and `payoffs()`
to borrow them. The constructor runs `validate` before returning a game:

```rust
use equilibre_core::normal_form::Game;

let error = Game::new(
    vec!["top".into(), "bottom".into()],
    vec!["left".into(), "right".into()],
    vec![vec![(1.0, 1.0), (0.0, 0.0)], vec![(0.0, 0.0)]],
).unwrap_err();
assert_eq!(error.to_string(), "row 2 has 1 payoffs, expected 2");
```

### Best responses and equilibria

Two freelancers quote a day rate for the same project; the cheaper quote wins it, a tie
splits it (payoffs in thousands of euros).

```rust
use equilibre_core::normal_form::{best_responses, pure_nash, Player};
use equilibre_core::table;

let game = table::parse("
           | 550       | 530       | 515
    550    | 5.5, 5.5  | 0, 10.6   | 0, 10.3
    530    | 10.6, 0   | 5.3, 5.3  | 0, 10.3
    515    | 10.3, 0   | 10.3, 0   | 5.15, 5.15
").unwrap();

// Against 550, undercutting by one step (10.6) pays more than going to the floor (10.3).
assert_eq!(best_responses(&game, Player::Row, 0), vec![1]);
// Both at 515: each one's quote is a best response to the other's.
assert_eq!(pure_nash(&game), vec![(2, 2)]);
```

`best_responses` returns every strategy that pays the most, so ties are kept. A pure Nash
equilibrium is a cell where each player's strategy is a best response to the other's.

### Measuring observed play

Given the moves actually played, one `(row, column)` pair per round, two measures compare
real play to the theory, each as a share between 0 and 1:

- `equilibrium_share`: rounds played on a pure Nash equilibrium;
- `best_response_share`: rounds where a player chose a best response to what the other
  actually played.

```rust
use equilibre_core::normal_form::{best_response_share, equilibrium_share, Player};
use equilibre_core::table;

let game = table::parse("
           | 550       | 530       | 515
    550    | 5.5, 5.5  | 0, 10.6   | 0, 10.3
    530    | 10.6, 0   | 5.3, 5.3  | 0, 10.3
    515    | 10.3, 0   | 10.3, 0   | 5.15, 5.15
").unwrap();

// The column player always quotes 550; the row player tries 550, 530, 515, then 530.
let moves = [(0, 0), (1, 0), (2, 0), (1, 0)];

assert_eq!(equilibrium_share(&game, &moves), 0.0);
assert_eq!(best_response_share(&game, Player::Row, &moves), 0.5); // the two rounds at 530
```

Winning the project is not the same as playing well: 515 beats 550, but 530 pays more.

### Mixed strategies

Some games have no pure equilibrium: whatever one player does, the other wants to switch.
Then the players randomize. A mixed strategy is a list of frequencies, one per strategy,
adding up to 1.

`expected_payoff` gives the average payoff of one strategy against an opponent who
randomizes: each frequency times the payoff of that cell, added up. In a penalty kick the
shooter picks a side, the goalkeeper dives, and each cell is the chance of scoring. The game
is zero-sum: the goalkeeper loses what the shooter scores.

```rust
use equilibre_core::normal_form::{expected_payoff, MixError, Player};
use equilibre_core::table;

let game = table::parse("
              | Left       | Center     | Right
    Left      | 0.5, -0.5  | 1, -1      | 1, -1
    Center    | 1, -1      | 0, 0       | 1, -1
    Right     | 1, -1      | 1, -1      | 0, 0
").unwrap();

// The goalkeeper dives left half the time, center and right a quarter each.
let keeper = [0.5, 0.25, 0.25];

// Every side then scores three times out of four: the shooter has no better option.
assert_eq!(expected_payoff(&game, Player::Row, 0, &keeper), Ok(0.75));
assert_eq!(expected_payoff(&game, Player::Row, 1, &keeper), Ok(0.75));
assert_eq!(expected_payoff(&game, Player::Row, 2, &keeper), Ok(0.75));

// A goalkeeper who leaves the left a little more often can be exploited.
assert_eq!(expected_payoff(&game, Player::Row, 0, &[0.375, 0.375, 0.25]), Ok(0.8125));

// A mix must have one frequency per strategy, none negative, adding up to 1.
assert_eq!(
    expected_payoff(&game, Player::Row, 0, &[3.0, 6.0, 2.0]),
    Err(MixError::NotSummingToOne { sum: 11.0 })
);
```

The goalkeeper dives left most often although the left is where the shooter scores least:
it is the side where a dive saves only half the shots, so it needs the most cover. When
every side pays the same, the shooter is indifferent, and that indifference is what a mixed
equilibrium is made of.

`is_mixed_equilibrium` checks a pair of mixes. For each player it compares the payoff of
their mix with the payoff of their best pure strategy, against the other's mix. If a pure
strategy does strictly better, that player would switch, so it is not an equilibrium.

```rust
use equilibre_core::normal_form::is_mixed_equilibrium;
use equilibre_core::table;

let pennies = table::parse("
             | Heads  | Tails
    Heads    | 1, -1  | -1, 1
    Tails    | -1, 1  | 1, -1
").unwrap();

// Half and half each: every strategy pays 0 on average, nobody gains by switching.
assert_eq!(is_mixed_equilibrium(&pennies, &[0.5, 0.5], &[0.5, 0.5]), Ok(true));

// A column player leaning to Heads: the row player now earns 0.5 with Heads alone,
// against 0 with half and half, so it would switch.
assert_eq!(is_mixed_equilibrium(&pennies, &[0.5, 0.5], &[0.75, 0.25]), Ok(false));
```

## Tools

### `keynes`

Plays a beauty contest from a file of choices, one `name,choice` per line:

```text
# examples/class.csv
Tom,90
Leo,50
Emma,33
Zoe,20
Moi,0
```

```sh
cargo run -p equilibre-keynes -- examples/class.csv
```

```text
Players  5
Average  38.60
Target   25.73   (0.67 x average)
Winner   Zoe

Player  Choice  Distance  Level
Tom       90.0      64.3  dominated
Leo       50.0      24.3  level 0
Emma      33.0       7.3  level 1
Zoe       20.0       5.7  level 2
Moi        0.0      25.7  equilibrium
```

Each player gets a reasoning level: level 0 picks the middle of the range, level k plays
the best response to level k−1, and choices above ⅔ of the maximum can never win
(dominated). The Nash equilibrium is 0, yet the player who plays it rarely wins: being
fully rational is not enough when the others are not.

Install it with `cargo install --path crates/equilibre-keynes`, then run `keynes <file>`
(use `-` to read from standard input).

### `equilibre`

Solves a two-player game written as a payoff table: `|` between columns, and
`row payoff, column payoff` in each cell.

```text
# examples/three-by-three.game
          | Left   | Center | Right
Top       | 2, 1   | 3, 3   | 0, 2
Middle    | 1, 2   | 4, 3   | 1, 0
Bottom    | 0, 4   | 2, 2   | 5, 1
```

```sh
cargo run -p equilibre-cli -- examples/three-by-three.game
```

```text
Game     3 x 3
Rows     Top, Middle, Bottom
Columns  Left, Center, Right

Iterated elimination of strictly dominated strategies
  round 1  rows: -  columns: Right
  round 2  rows: Bottom  columns: -
  round 3  rows: -  columns: Left
  round 4  rows: Top  columns: -
  left     rows: Middle  columns: Center
  depth    4 rounds

Pure Nash equilibria
  (Middle, Center)  payoffs 4, 3
```

The report shows each round of elimination, how many rounds it takes (how far the players
must reason about each other), then every pure Nash equilibrium: a cell where neither player
gains by switching alone. A game can have one, several (`examples/meeting.game`) or none
(`examples/pennies.game`, `examples/penalty.game`), in which case the players must randomize.

Install it with `cargo install --path crates/equilibre-cli`, then run `equilibre <file>`
(use `-` to read from standard input).

### Classic games

`examples/` holds the standard two-player games, ready to run through `equilibre`:

| File | Game | Pure equilibria | Lesson |
|---|---|---|---|
| `dilemma.game` | Prisoner's dilemma | one, (Betray, Betray) | individual logic leads to an outcome both would rather avoid |
| `stag-hunt.game` | Stag hunt | two, (Stag, Stag) and (Hare, Hare) | the better equilibrium needs trust, the safer one does not |
| `meeting.game` | Battle of the sexes | two, one favouring each player | both want to coordinate but disagree on where |
| `chicken.game` | Chicken | two, one player goes straight, the other swerves | whoever commits first wins, a crash costs both |
| `pennies.game` | Matching pennies | none | being predictable loses, the players must randomize |
| `inspection.game` | Inspection | none | the inspector checks sometimes, the taxpayer cheats sometimes |
| `penalty.game` | Penalty kick | none | cover most the side where you are weakest |

## Layout

```text
crates/
├── core/                  # crate `equilibre-core`: the games, no dependencies
│   ├── src/
│   │   ├── keynes.rs      # beauty contest
│   │   ├── normal_form/   # two-player games
│   │   │   ├── game.rs          # Game, Player, validation
│   │   │   ├── domination.rs    # domination, iterated elimination
│   │   │   ├── equilibrium.rs   # best responses, pure Nash equilibria
│   │   │   ├── measures.rs      # observed play compared to the theory
│   │   │   └── mixed.rs         # mixed strategies, expected payoff, equilibrium check
│   │   └── table.rs       # plain-text payoff tables
│   └── tests/
├── equilibre-cli/        # the `equilibre` command
└── equilibre-keynes/     # the `keynes` command
examples/                  # sample inputs
scripts/check_nashpy.py    # cross-check against Nashpy (Python, outside the crates)
```

## Usage

```sh
cargo test                   # unit tests, and the Rust examples of this README
cargo clippy --all-targets
cargo fmt --check
```

Continuous integration runs these three commands and the Nashpy cross-check on every push
and pull request.

## License

[Apache-2.0](LICENSE)
