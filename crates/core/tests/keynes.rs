use equilibre_core::keynes::{
    compute_result, elimination_bounds, reasoning_level, KeynesError, Level, Rules,
};

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

//compute_result

#[test]
fn one_winner_school() {
    let choices = [
        ("Tom", 90.0),
        ("Leo", 50.0),
        ("Emma", 33.0),
        ("Zoe", 20.0),
        ("Moi", 0.0),
    ];
    let result = compute_result(&choices, &Rules::default()).unwrap();

    assert_eq!(result.n_players, 5);
    assert!(approx(result.average, 193.0 / 5.0));
    assert!(approx(result.target, 2.0 / 3.0 * 193.0 / 5.0));
    assert_eq!(result.winners, vec!["Zoe"]);
}

#[test]
fn one_high_winner_school() {
    let choices = [
        ("Tom", 100.0),
        ("Leo", 50.0),
        ("Emma", 33.0),
        ("Zoe", 20.0),
        ("Moi", 0.0),
    ];
    let result = compute_result(&choices, &Rules::default()).unwrap();

    assert_eq!(result.n_players, 5);
    assert!(approx(result.average, 203.0 / 5.0));
    assert!(approx(result.target, 2.0 / 3.0 * 203.0 / 5.0));
    assert_eq!(result.winners, vec!["Emma"]);
}

#[test]
fn two_winner_school() {
    let choices = [
        ("Tom", 90.0),
        ("Leo", 50.0),
        ("Emma", 20.0),
        ("Zoe", 20.0),
        ("Moi", 0.0),
    ];
    let result = compute_result(&choices, &Rules::default()).unwrap();

    assert_eq!(result.n_players, 5);
    assert!(approx(result.average, 180.0 / 5.0));
    assert!(approx(result.target, 2.0 / 3.0 * 180.0 / 5.0));
    assert_eq!(result.winners, vec!["Emma", "Zoe"]);
}

#[test]
fn low_limit() {
    let choices = [
        ("Tom", 90.0),
        ("Leo", 50.0),
        ("Emma", 20.0),
        ("Zoe", 20.0),
        ("Moi", -1.0),
    ];
    assert_eq!(
        compute_result(&choices, &Rules::default()),
        Err(KeynesError::OutOfRange)
    );
}

#[test]
fn high_limit() {
    let choices = [
        ("Tom", 90.0),
        ("Leo", 50.0),
        ("Emma", 20.0),
        ("Zoe", 20.0),
        ("Moi", 110.0),
    ];
    assert_eq!(
        compute_result(&choices, &Rules::default()),
        Err(KeynesError::OutOfRange)
    );
}

#[test]
fn zero_players() {
    assert_eq!(
        compute_result(&[], &Rules::default()),
        Err(KeynesError::NoPlayers)
    );
}

// reasoning_level

#[test]
fn level_zero() {
    assert_eq!(
        reasoning_level(50.0, &Rules::default()),
        Ok(Level::Reasoning(0))
    );
}

#[test]
fn level_two() {
    assert_eq!(
        reasoning_level(20.0, &Rules::default()),
        Ok(Level::Reasoning(2))
    );
}

#[test]
fn between_two_levels() {
    assert_eq!(
        reasoning_level(27.0, &Rules::default()),
        Ok(Level::Reasoning(2))
    );
}

#[test]
fn dominated() {
    assert_eq!(
        reasoning_level(90.0, &Rules::default()),
        Ok(Level::Dominated)
    );
}

#[test]
fn equilibrium() {
    assert_eq!(
        reasoning_level(0.0, &Rules::default()),
        Ok(Level::Equilibrium)
    );
}

#[test]
fn level_low_limit() {
    assert_eq!(
        reasoning_level(-5.0, &Rules::default()),
        Err(KeynesError::OutOfRange)
    );
}

#[test]
fn level_high_limit() {
    assert_eq!(
        reasoning_level(150.0, &Rules::default()),
        Err(KeynesError::OutOfRange)
    );
}

#[test]
fn levels_scale_with_range() {
    // range 0..1000: level 0 = 500, level 1 = 333.3
    let rules = Rules {
        low: 0.0,
        high: 1000.0,
        ..Rules::default()
    };
    assert_eq!(reasoning_level(333.0, &rules), Ok(Level::Reasoning(1)));
}

#[test]
fn dominated_scales_with_range() {
    let rules = Rules {
        low: 0.0,
        high: 1000.0,
        ..Rules::default()
    };
    assert_eq!(reasoning_level(900.0, &rules), Ok(Level::Dominated));
}

// elimination_bounds

#[test]
fn first_bounds() {
    let bounds = elimination_bounds(&Rules::default(), 1.0).unwrap();
    assert!(approx(bounds[0], 200.0 / 3.0));
    assert!(approx(bounds[1], 400.0 / 9.0));
    assert!(approx(bounds[2], 800.0 / 27.0));
}

#[test]
fn rounds_until_threshold() {
    // 66.67, 44.44, ... 1.16, then 0.77: the first bound below 1 is kept
    let bounds = elimination_bounds(&Rules::default(), 1.0).unwrap();
    assert_eq!(bounds.len(), 12);
    assert!(bounds[11] < 1.0);
    assert!(bounds[10] >= 1.0);
}

#[test]
fn bounds_scale_with_range() {
    let rules = Rules {
        low: 0.0,
        high: 1000.0,
        ..Rules::default()
    };
    let bounds = elimination_bounds(&rules, 1.0).unwrap();
    assert!(approx(bounds[0], 2000.0 / 3.0));
    assert!(approx(bounds[1], 4000.0 / 9.0));
}

#[test]
fn bounds_always_decrease() {
    let bounds = elimination_bounds(&Rules::default(), 1.0).unwrap();
    for pair in bounds.windows(2) {
        assert!(pair[1] < pair[0]);
    }
}

#[test]
fn zero_threshold() {
    assert_eq!(
        elimination_bounds(&Rules::default(), 0.0),
        Err(KeynesError::InvalidThreshold)
    );
}

#[test]
fn negative_threshold() {
    assert_eq!(
        elimination_bounds(&Rules::default(), -1.0),
        Err(KeynesError::InvalidThreshold)
    );
}

fn with_fraction(fraction: f64) -> Rules {
    Rules {
        fraction,
        ..Rules::default()
    }
}

#[test]
fn fraction_of_one() {
    // the bound never goes down: nothing is ever eliminated
    assert_eq!(
        elimination_bounds(&with_fraction(1.0), 1.0),
        Err(KeynesError::InvalidFraction)
    );
}

#[test]
fn fraction_above_one() {
    assert_eq!(
        elimination_bounds(&with_fraction(1.5), 1.0),
        Err(KeynesError::InvalidFraction)
    );
}

#[test]
fn zero_fraction() {
    assert_eq!(
        elimination_bounds(&with_fraction(0.0), 1.0),
        Err(KeynesError::InvalidFraction)
    );
}

#[test]
fn negative_fraction() {
    assert_eq!(
        elimination_bounds(&with_fraction(-0.5), 1.0),
        Err(KeynesError::InvalidFraction)
    );
}

// non-finite values and supported rules

#[test]
fn nan_choice_is_rejected() {
    let choices = [("Tom", 50.0), ("Leo", f64::NAN)];
    assert_eq!(
        compute_result(&choices, &Rules::default()),
        Err(KeynesError::NonFinite)
    );
}

#[test]
fn infinite_choice_is_rejected() {
    assert_eq!(
        reasoning_level(f64::INFINITY, &Rules::default()),
        Err(KeynesError::NonFinite)
    );
}

#[test]
fn nan_rule_is_rejected() {
    assert_eq!(
        elimination_bounds(&with_fraction(f64::NAN), 1.0),
        Err(KeynesError::NonFinite)
    );
}

#[test]
fn nan_threshold_is_rejected() {
    // NaN compares false with everything: without the check the loop never ends.
    assert_eq!(
        elimination_bounds(&Rules::default(), f64::NAN),
        Err(KeynesError::InvalidThreshold)
    );
}

#[test]
fn negative_low_is_rejected() {
    let rules = Rules {
        low: -10.0,
        ..Rules::default()
    };
    assert_eq!(
        compute_result(&[("Tom", 0.0)], &rules),
        Err(KeynesError::InvalidRange)
    );
}

#[test]
fn empty_range_is_rejected() {
    let rules = Rules {
        low: 100.0,
        high: 100.0,
        ..Rules::default()
    };
    assert_eq!(
        reasoning_level(100.0, &rules),
        Err(KeynesError::InvalidRange)
    );
}

#[test]
fn bounds_stop_at_a_positive_low() {
    // range 10..100, fraction 2/3: 66.67, 44.44, 29.63, 19.75, 13.17, then 10
    let rules = Rules {
        low: 10.0,
        ..Rules::default()
    };
    let bounds = elimination_bounds(&rules, 1.0).unwrap();
    assert_eq!(bounds.len(), 6);
    assert!(approx(bounds[4], 100.0 * (2.0f64 / 3.0).powi(5)));
    assert_eq!(bounds[5], 10.0);
}

#[test]
fn equilibrium_is_a_positive_low() {
    // range 10..100: level 0 = 55, level 4 = 10.86, equilibrium = 10
    let rules = Rules {
        low: 10.0,
        ..Rules::default()
    };
    assert_eq!(reasoning_level(10.0, &rules), Ok(Level::Equilibrium));
    assert_eq!(reasoning_level(55.0, &rules), Ok(Level::Reasoning(0)));
}
