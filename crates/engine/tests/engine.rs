use engine::{Board, COLS, Search, Status};

fn board(moves: &[usize]) -> Board {
    let mut board = Board::default();
    for &col in moves {
        assert!(board.can_play(col));
        assert_eq!(board.status(), Status::Ongoing);
        board.play(col);
    }
    board
}

fn best(moves: &[usize], simulations: u32) -> usize {
    let mut search = Search::new(board(moves), 1);
    search.run(simulations);
    search.best_column().unwrap()
}

/// Positions reachable in exactly `depth` moves, stopping at finished games.
fn count(board: Board, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    if board.status() != Status::Ongoing {
        return 0;
    }
    (0..COLS)
        .filter(|&col| board.can_play(col))
        .map(|col| {
            let mut next = board;
            next.play(col);
            count(next, depth - 1)
        })
        .sum()
}

#[test]
fn move_counts_match_published_values() {
    assert_eq!(count(Board::default(), 6), 117_649);
    // The first full columns show up at depth 7, the first wins at depth 8.
    assert_eq!(count(Board::default(), 7), 823_536);
    assert_eq!(count(Board::default(), 8), 5_673_234);
}

#[test]
fn detects_wins_in_every_direction() {
    for (name, moves) in [
        ("vertical", &[0, 1, 0, 1, 0, 1, 0][..]),
        ("horizontal", &[0, 0, 1, 1, 2, 2, 3]),
        ("rising", &[0, 1, 1, 2, 2, 3, 2, 3, 3, 6, 3]),
        ("falling", &[6, 5, 5, 4, 4, 3, 4, 3, 3, 0, 3]),
    ] {
        let board = board(moves);
        assert_eq!(board.status(), Status::Won, "{name}");
        assert_eq!(board.winning_cells().count_ones(), 4, "{name}");
    }
}

#[test]
fn lines_do_not_wrap_between_columns() {
    // Three at the top of column 0 and one at the bottom of column 1.
    let board = board(&[6, 0, 6, 0, 5, 0, 0, 5, 0, 5, 0, 4, 1]);
    assert_eq!(board.status(), Status::Ongoing);
}

#[test]
fn full_columns_are_closed() {
    let board = board(&[3, 3, 3, 3, 3, 3]);
    assert!(!board.can_play(3));
    assert!(!board.can_play(COLS));
}

#[test]
fn takes_a_win() {
    assert_eq!(best(&[0, 6, 1, 6, 2, 5], 2_000), 3);
}

#[test]
fn blocks_a_loss() {
    assert_eq!(best(&[0, 6, 1, 6, 2], 2_000), 3);
}

#[test]
fn opens_in_the_centre() {
    assert_eq!(best(&[], 50_000), 3);
}

#[test]
fn reports_consistent_statistics() {
    let mut search = Search::new(board(&[3, 3, 3, 3, 3, 3]), 7);
    search.run(3_000);
    search.run(2_000);
    assert_eq!(search.visits(), 5_000);
    assert!(search.column(3).is_none());
    let total: u32 = (0..COLS)
        .filter_map(|col| search.column(col))
        .map(|stats| stats.visits)
        .sum();
    assert_eq!(total, 5_000);

    let mut line = board(&[3, 3, 3, 3, 3, 3]);
    for col in search.expected_line() {
        assert!(line.can_play(col));
        line.play(col);
    }
}

#[test]
fn does_nothing_once_the_game_is_over() {
    let mut search = Search::new(board(&[0, 1, 0, 1, 0, 1, 0]), 1);
    search.run(100);
    assert_eq!(search.visits(), 0);
    assert_eq!(search.best_column(), None);
}

#[test]
fn thinking_longer_plays_better() {
    let mut wins = 0;
    for game in 0..20 {
        let mut board = Board::default();
        let mut strong_to_move = game % 2 == 0;
        while board.status() == Status::Ongoing {
            let mut search = Search::new(board, game);
            search.run(if strong_to_move { 3_000 } else { 100 });
            board.play(search.best_column().unwrap());
            strong_to_move = !strong_to_move;
        }
        if board.status() == Status::Won && !strong_to_move {
            wins += 1;
        }
    }
    assert!(wins >= 16, "strong player only won {wins} of 20");
}
