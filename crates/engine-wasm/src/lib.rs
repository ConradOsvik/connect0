//! Browser bindings. Everything crosses the boundary as plain numbers, so the
//! module needs no generated JavaScript glue.

use std::cell::RefCell;

use engine::{Board, Search, Status};

thread_local! {
    static BOARD: RefCell<Board> = RefCell::default();
    static SEARCH: RefCell<Search> = RefCell::new(Search::new(Board::default(), 0));
}

fn with_search<T>(f: impl FnOnce(&mut Search) -> T) -> T {
    SEARCH.with_borrow_mut(f)
}

/// Clears the board. Call `play` for each move, then `start_search`.
#[unsafe(no_mangle)]
pub extern "C" fn reset() {
    BOARD.set(Board::default());
}

/// Returns 0 and changes nothing if the move is illegal.
#[unsafe(no_mangle)]
pub extern "C" fn play(col: u32) -> u32 {
    BOARD.with_borrow_mut(|board| {
        let legal = board.status() == Status::Ongoing && board.can_play(col as usize);
        if legal {
            board.play(col as usize);
        }
        legal.into()
    })
}

/// 0: ongoing, 1: the last player to move won, 2: draw.
#[unsafe(no_mangle)]
pub extern "C" fn status() -> u32 {
    match BOARD.with_borrow(Board::status) {
        Status::Ongoing => 0,
        Status::Won => 1,
        Status::Draw => 2,
    }
}

/// A bitmask with bit `col * 7 + row` set for each winning cell.
#[unsafe(no_mangle)]
pub extern "C" fn winning_cells() -> u64 {
    BOARD.with_borrow(Board::winning_cells)
}

#[unsafe(no_mangle)]
pub extern "C" fn start_search(seed: u32) {
    let board = BOARD.with_borrow(|board| *board);
    SEARCH.set(Search::new(board, seed.into()));
}

#[unsafe(no_mangle)]
pub extern "C" fn search(simulations: u32) {
    with_search(|search| search.run(simulations));
}

#[unsafe(no_mangle)]
pub extern "C" fn column_visits(col: u32) -> u32 {
    with_search(|search| search.column(col as usize).map_or(0, |stats| stats.visits))
}

#[unsafe(no_mangle)]
pub extern "C" fn column_win_rate(col: u32) -> f32 {
    with_search(|search| {
        search
            .column(col as usize)
            .map_or(0.0, |stats| stats.win_rate)
    })
}

/// The column of the `index`th move in the expected line, or -1 past its end.
#[unsafe(no_mangle)]
pub extern "C" fn expected_move(index: u32) -> i32 {
    with_search(|search| {
        search
            .expected_line()
            .nth(index as usize)
            .map_or(-1, |col| col as i32)
    })
}
