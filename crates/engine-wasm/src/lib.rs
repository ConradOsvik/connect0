//! Browser bindings. Everything crosses the boundary as plain numbers, so the
//! module needs no generated JavaScript glue.

use std::cell::RefCell;

use engine::{Board, ColumnStats, GuidedSearch, Network, Search, Status};

enum Thinker {
    Plain(Search),
    Guided(GuidedSearch),
}

impl Thinker {
    fn column(&self, col: usize) -> Option<ColumnStats> {
        match self {
            Self::Plain(search) => search.column(col),
            Self::Guided(search) => search.column(col),
        }
    }

    fn expected_move(&self, index: usize) -> Option<usize> {
        match self {
            Self::Plain(search) => search.expected_line().nth(index),
            Self::Guided(search) => search.expected_line().nth(index),
        }
    }
}

thread_local! {
    static BOARD: RefCell<Board> = RefCell::default();
    static NETWORK: RefCell<Option<Network>> = const { RefCell::new(None) };
    static UPLOAD: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static THINKER: RefCell<Thinker> =
        RefCell::new(Thinker::Plain(Search::new(Board::default(), 0)));
}

/// Makes room for a network file and returns where to write it.
#[unsafe(no_mangle)]
pub extern "C" fn prepare_network(size: usize) -> *mut u8 {
    UPLOAD.with_borrow_mut(|upload| {
        *upload = vec![0; size];
        upload.as_mut_ptr()
    })
}

/// Loads the file written to the address from `prepare_network`. Returns 0 if
/// it is not a valid network.
#[unsafe(no_mangle)]
pub extern "C" fn load_network() -> u32 {
    let network = Network::from_bytes(&UPLOAD.take());
    let valid = network.is_some();
    NETWORK.set(network);
    valid.into()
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

/// Starts the plain search, which finishes games with random moves.
#[unsafe(no_mangle)]
pub extern "C" fn start_search(seed: u32) {
    let board = BOARD.with_borrow(|board| *board);
    THINKER.set(Thinker::Plain(Search::new(board, seed.into())));
}

/// Starts the search guided by the loaded network. The game must not be over.
#[unsafe(no_mangle)]
pub extern "C" fn start_network_search() {
    let board = BOARD.with_borrow(|board| *board);
    THINKER.set(Thinker::Guided(GuidedSearch::new(board)));
}

/// Runs more simulations. Does nothing if the network is needed but missing.
#[unsafe(no_mangle)]
pub extern "C" fn search(simulations: u32) {
    THINKER.with_borrow_mut(|thinker| match thinker {
        Thinker::Plain(search) => search.run(simulations),
        Thinker::Guided(search) => NETWORK.with_borrow(|network| {
            let Some(network) = network else { return };
            let target = search.visits() + simulations;
            while let Some(board) = search.next_position(target) {
                search.evaluate(&network.evaluate(&board));
            }
        }),
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn column_visits(col: u32) -> u32 {
    THINKER.with_borrow(|thinker| thinker.column(col as usize).map_or(0, |stats| stats.visits))
}

#[unsafe(no_mangle)]
pub extern "C" fn column_win_rate(col: u32) -> f32 {
    THINKER.with_borrow(|thinker| {
        thinker
            .column(col as usize)
            .map_or(0.0, |stats| stats.win_rate)
    })
}

/// The column of the `index`th move in the expected line, or -1 past its end.
#[unsafe(no_mangle)]
pub extern "C" fn expected_move(index: u32) -> i32 {
    THINKER.with_borrow(|thinker| {
        thinker
            .expected_move(index as usize)
            .map_or(-1, |col| col as i32)
    })
}
