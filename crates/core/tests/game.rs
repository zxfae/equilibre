use equilibre_core::normal_form::{Game, Player};

/// Two rows, three columns: not square, so swapping the players shows up.
fn two_by_three() -> Game {
    Game::new(
        vec!["top".into(), "bottom".into()],
        vec!["left".into(), "center".into(), "right".into()],
        vec![
            vec![(1.0, 2.0), (3.0, 4.0), (5.0, 6.0)],
            vec![(7.0, 8.0), (9.0, 10.0), (11.0, 12.0)],
        ],
    )
    .unwrap()
}

#[test]
fn strategy_count_follows_the_player() {
    let game = two_by_three();
    assert_eq!(game.strategy_count(Player::Row), 2);
    assert_eq!(game.strategy_count(Player::Column), 3);
}
