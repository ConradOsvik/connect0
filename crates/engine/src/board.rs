pub const COLS: usize = 7;
pub const ROWS: usize = 6;

/// Bits per column. The extra bit on top stops lines from wrapping into the
/// next column and catches overflow when a column is full.
const STRIDE: usize = ROWS + 1;

const BOTTOM: u64 = {
    let mut bits = 0;
    let mut col = 0;
    while col < COLS {
        bits |= 1 << (col * STRIDE);
        col += 1;
    }
    bits
};
const CELLS: u64 = BOTTOM * ((1 << ROWS) - 1);

/// Directions as bit steps: vertical, horizontal and the two diagonals.
const STEPS: [usize; 4] = [1, STRIDE, STRIDE - 1, STRIDE + 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ongoing,
    /// The player who just moved has four in a row.
    Won,
    Draw,
}

/// A position stored as two bitboards. Bit `col * 7 + row` is one cell, with
/// row 0 at the bottom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Board {
    /// Discs of the player to move.
    mover: u64,
    /// Discs of both players.
    all: u64,
}

impl Board {
    pub fn can_play(&self, col: usize) -> bool {
        col < COLS && self.landing_cells() & column(col) != 0
    }

    /// Drops a disc for the player to move. The column must have room.
    pub fn play(&mut self, col: usize) {
        debug_assert!(self.can_play(col));
        self.play_cell(self.landing_cells() & column(col));
    }

    /// One bit per open column, at the cell where a disc would land.
    pub(crate) fn landing_cells(&self) -> u64 {
        (self.all + BOTTOM) & CELLS
    }

    pub(crate) fn play_cell(&mut self, cell: u64) {
        self.mover ^= self.all;
        self.all |= cell;
    }

    pub fn status(&self) -> Status {
        if self.last_player_won() {
            Status::Won
        } else if self.all == CELLS {
            Status::Draw
        } else {
            Status::Ongoing
        }
    }

    fn last_player_won(&self) -> bool {
        let discs = self.mover ^ self.all;
        STEPS.iter().any(|&step| {
            let pairs = discs & (discs >> step);
            pairs & (pairs >> (2 * step)) != 0
        })
    }

    /// The network's input: one 6x7 plane with the mover's discs, then one with
    /// the opponent's. Row 0 is the bottom row.
    pub fn planes(&self) -> [f32; 2 * ROWS * COLS] {
        let mut planes = [0.0; 2 * ROWS * COLS];
        for (plane, discs) in [self.mover, self.mover ^ self.all].into_iter().enumerate() {
            for row in 0..ROWS {
                for col in 0..COLS {
                    if discs >> (col * STRIDE + row) & 1 == 1 {
                        planes[(plane * ROWS + row) * COLS + col] = 1.0;
                    }
                }
            }
        }
        planes
    }

    /// Every cell that is part of a winning line, as `col * 7 + row` bits.
    pub fn winning_cells(&self) -> u64 {
        let discs = self.mover ^ self.all;
        STEPS.iter().fold(0, |cells, &step| {
            let pairs = discs & (discs >> step);
            let starts = pairs & (pairs >> (2 * step));
            cells | (0..4).fold(0, |line, i| line | (starts << (i * step)))
        })
    }
}

fn column(col: usize) -> u64 {
    ((1 << ROWS) - 1) << (col * STRIDE)
}

pub(crate) fn column_of(cell: u64) -> usize {
    cell.trailing_zeros() as usize / STRIDE
}
