//! Keynesian beauty contest: every player picks a number, the target is
//! `fraction × average`, and the closest player wins.
//!
//! Supported rules: finite numbers with `0 ≤ low < high`. The target pulls
//! every choice down toward `low`, so `low` is the Nash equilibrium (0 in the
//! usual game). With a negative `low` the pull would point to 0 instead, which
//! this module does not model: such rules are rejected.

/// The rules of the game, chosen by the designer.
#[derive(Debug, Clone)]
pub struct Rules {
    pub fraction: f64,
    pub low: f64,
    pub high: f64,
    /// Highest reasoning level modeled (a modeling assumption).
    pub max_level: u32,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            fraction: 2.0 / 3.0,
            low: 0.0,
            high: 100.0,
            max_level: 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeynesResult {
    pub n_players: usize,
    pub average: f64,
    pub target: f64,
    pub winners: Vec<String>,
}

/// Reasoning level of a choice.
#[derive(Debug, Clone, PartialEq)]
pub enum Level {
    /// Level 0 (= 50), 1, 2… up to `max_level`.
    Reasoning(u32),
    /// Closest to `low`, the Nash equilibrium.
    Equilibrium,
    /// Above `fraction × high`: a dominated strategy.
    Dominated,
}

#[derive(Debug, Clone, PartialEq)]
pub enum KeynesError {
    OutOfRange,
    NoPlayers,
    InvalidThreshold,
    /// The fraction must be strictly between 0 and 1, or nothing is ever eliminated.
    InvalidFraction,
    /// A rule or a choice is NaN or infinite.
    NonFinite,
    /// The range must satisfy `0 ≤ low < high`.
    InvalidRange,
}

/// Checks the assumptions listed in the module documentation.
fn check_rules(rules: &Rules) -> Result<(), KeynesError> {
    if !rules.fraction.is_finite() || !rules.low.is_finite() || !rules.high.is_finite() {
        return Err(KeynesError::NonFinite);
    }
    if rules.low < 0.0 || rules.low >= rules.high {
        return Err(KeynesError::InvalidRange);
    }
    Ok(())
}

/// Computes the average, the target and the winners (in input order).
pub fn compute_result(choices: &[(&str, f64)], rules: &Rules) -> Result<KeynesResult, KeynesError> {
    check_rules(rules)?;
    if choices.is_empty() {
        return Err(KeynesError::NoPlayers);
    }
    for (_, choice) in choices {
        // NaN fails every comparison, so it must be caught before the range check.
        if !choice.is_finite() {
            return Err(KeynesError::NonFinite);
        }
        if choice < &rules.low || choice > &rules.high {
            return Err(KeynesError::OutOfRange);
        }
    }
    // Average of all choices
    let sum: f64 = choices.iter().map(|(_, choice)| choice).sum();
    let average: f64 = sum / choices.len() as f64;
    let target = rules.fraction * average;

    let mut min_distance = f64::INFINITY;

    for (_, choice) in choices {
        let distance = (choice - target).abs();

        if distance < min_distance {
            min_distance = distance;
        }
    }

    let mut winners = Vec::new();
    for (player, choice) in choices {
        let distance = (choice - target).abs();

        if distance == min_distance {
            winners.push(player.to_string());
        }
    }

    Ok(KeynesResult {
        n_players: choices.len(),
        average,
        target,
        winners,
    })
}

/// Iterated elimination of dominated strategies: the upper bound left after
/// each round, until the first bound less than `threshold` above `low`
/// (included). The bound never goes below `low`, where the rounds stop.
pub fn elimination_bounds(rules: &Rules, threshold: f64) -> Result<Vec<f64>, KeynesError> {
    check_rules(rules)?;
    // NaN would never stop the loop below.
    if !threshold.is_finite() || threshold <= 0.0 {
        return Err(KeynesError::InvalidThreshold);
    };
    if rules.fraction >= 1.0 || rules.fraction <= 0.0 {
        return Err(KeynesError::InvalidFraction);
    }

    let mut bound = rules.high;
    let mut bounds = Vec::new();
    loop {
        bound = (bound * rules.fraction).max(rules.low);
        bounds.push(bound);

        if bound - rules.low < threshold {
            break;
        }
    }
    Ok(bounds)
}

/// Maps a choice to the closest reasoning level.
pub fn reasoning_level(choice: f64, rules: &Rules) -> Result<Level, KeynesError> {
    check_rules(rules)?;
    if !choice.is_finite() {
        return Err(KeynesError::NonFinite);
    }
    if choice < rules.low || choice > rules.high {
        return Err(KeynesError::OutOfRange);
    } else if choice > rules.fraction * rules.high {
        return Ok(Level::Dominated);
    }

    let mut targets: Vec<(Level, f64)> = Vec::new();
    let middle = (rules.low + rules.high) / 2.0;
    let mut value = middle;

    for level in 0..=rules.max_level {
        // Once the reasoning reaches `low`, deeper levels are the equilibrium.
        if value <= rules.low {
            break;
        }
        targets.push((Level::Reasoning(level), value));
        value *= rules.fraction;
    }
    targets.push((Level::Equilibrium, rules.low));

    let mut best = &targets[0];
    for target in &targets {
        if (target.1 - choice).abs() < (best.1 - choice).abs() {
            best = target;
        }
    }

    Ok(best.0.clone())
}
