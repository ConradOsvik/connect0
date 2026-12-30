//! Python bindings for training. Games run side by side, so the network can
//! evaluate one position from each of them in a single batch.

use engine::{Board, COLS, Evaluation, GuidedSearch, Network, ROWS, Rng, Search, Status};
use numpy::{
    PyArray1, PyArray2, PyArray4, PyArrayMethods, PyReadonlyArray1, PyReadonlyArray2,
    PyReadonlyArray4, ToPyArray,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Self-play picks these first moves at random, weighted by visits, for variety.
const OPENING_MOVES: usize = 10;

/// The most moves a random opening can have.
const MAX_RANDOM_MOVES: u32 = 8;

struct Game {
    board: Board,
    search: GuidedSearch,
    /// Every position so far, with the share of visits each column got.
    history: Vec<(Board, [f32; COLS])>,
    /// Whether the network moves first. Only used in matches.
    network_starts: bool,
}

impl Game {
    fn new(board: Board) -> Self {
        Self {
            board,
            search: GuidedSearch::new(board),
            history: Vec::new(),
            network_starts: true,
        }
    }

    fn play(&mut self, col: usize) -> Status {
        self.board.play(col);
        let status = self.board.status();
        if status == Status::Ongoing {
            self.search = GuidedSearch::new(self.board);
        }
        status
    }
}

/// A position after 1 to `MAX_RANDOM_MOVES` random moves, with nobody winning yet.
fn random_opening(rng: &mut Rng) -> Board {
    loop {
        let mut board = Board::default();
        for _ in 0..=rng.below(MAX_RANDOM_MOVES) {
            let col = rng.below(COLS as u32) as usize;
            if board.status() == Status::Ongoing && board.can_play(col) {
                board.play(col);
            }
        }
        if board.status() == Status::Ongoing {
            return board;
        }
    }
}

fn most_visited(visits: [u32; COLS]) -> usize {
    (0..COLS)
        .max_by_key(|&col| visits[col])
        .expect("there are columns")
}

fn random_by_visits(visits: [u32; COLS], rng: &mut Rng) -> usize {
    let mut ticket = rng.below(visits.iter().sum());
    for (col, count) in visits.into_iter().enumerate() {
        if ticket < count {
            return col;
        }
        ticket -= count;
    }
    unreachable!("the ticket is below the total")
}

type Batch<'py> = Bound<'py, PyArray4<f32>>;

fn to_batch<'py>(py: Python<'py>, boards: impl Iterator<Item = Board>) -> PyResult<Batch<'py>> {
    let planes: Vec<f32> = boards.flat_map(|board| board.planes()).collect();
    let count = planes.len() / (2 * ROWS * COLS);
    planes.to_pyarray(py).reshape([count, 2, ROWS, COLS])
}

fn evaluations(
    policy: &PyReadonlyArray2<f32>,
    win_rate: &PyReadonlyArray1<f32>,
    expected: usize,
) -> PyResult<Vec<Evaluation>> {
    let (policy, win_rate) = (policy.as_array(), win_rate.as_array());
    if policy.shape() != [expected, COLS] || win_rate.len() != expected {
        return Err(PyValueError::new_err(format!(
            "expected shapes ({expected}, {COLS}) and ({expected},), got {:?} and {:?}",
            policy.shape(),
            win_rate.shape(),
        )));
    }
    if !policy
        .iter()
        .chain(win_rate)
        .all(|x| (0.0..=1.0).contains(x))
    {
        return Err(PyValueError::new_err(
            "policy and win_rate must be probabilities between 0 and 1",
        ));
    }
    Ok(policy
        .rows()
        .into_iter()
        .zip(win_rate)
        .map(|(row, &win_rate)| Evaluation {
            policy: std::array::from_fn(|col| row[col]),
            win_rate,
        })
        .collect())
}

#[pyclass]
struct SelfPlay {
    games: Vec<Game>,
    simulations: u32,
    /// Share of games that start from a random opening, 0 to 1.
    random_openings: f32,
    rng: Rng,
    samples: Vec<(Board, [f32; COLS], f32)>,
}

impl SelfPlay {
    fn new_game(&mut self) -> Game {
        // `unit` is never 0, so a share of 0 means never and 1 means always.
        Game::new(if self.rng.unit() <= self.random_openings {
            random_opening(&mut self.rng)
        } else {
            Board::default()
        })
    }

    /// Moves one game along until it needs the network again. Starts a new one
    /// whenever it finishes.
    fn advance(&mut self, game: &mut Game) {
        if game.search.visits() == 1 {
            game.search.add_noise(&mut self.rng);
        }
        while game.search.next_position(self.simulations).is_none() {
            let visits = game.search.column_visits();
            let total: u32 = visits.iter().sum();
            game.history
                .push((game.board, visits.map(|count| count as f32 / total as f32)));
            let col = if game.history.len() <= OPENING_MOVES {
                random_by_visits(visits, &mut self.rng)
            } else {
                most_visited(visits)
            };
            let mut result = match game.play(col) {
                Status::Ongoing => continue,
                Status::Won => 1.0,
                Status::Draw => 0.5,
            };
            // The last position belongs to the player who just moved.
            for (board, policy) in game.history.drain(..).rev() {
                self.samples.push((board, policy, result));
                result = 1.0 - result;
            }
            *game = self.new_game();
        }
    }
}

type Samples<'py> = (
    Batch<'py>,
    Bound<'py, PyArray2<f32>>,
    Bound<'py, PyArray1<f32>>,
);

#[pymethods]
impl SelfPlay {
    #[new]
    fn new(games: usize, simulations: u32, random_openings: f32, seed: u64) -> PyResult<Self> {
        if games == 0 || simulations < 2 || !(0.0..=1.0).contains(&random_openings) {
            return Err(PyValueError::new_err(
                "needs at least 1 game, 2 simulations, and a share of random openings from 0 to 1",
            ));
        }
        let mut this = Self {
            games: Vec::new(),
            simulations,
            random_openings,
            rng: Rng::new(seed),
            samples: Vec::new(),
        };
        for _ in 0..games {
            let mut game = this.new_game();
            game.search.next_position(simulations);
            this.games.push(game);
        }
        Ok(this)
    }

    fn positions<'py>(&self, py: Python<'py>) -> PyResult<Batch<'py>> {
        to_batch(py, self.games.iter().map(|game| game.search.pending()))
    }

    fn step(
        &mut self,
        policy: PyReadonlyArray2<f32>,
        win_rate: PyReadonlyArray1<f32>,
    ) -> PyResult<()> {
        let answers = evaluations(&policy, &win_rate, self.games.len())?;
        let mut games = std::mem::take(&mut self.games);
        for (game, answer) in games.iter_mut().zip(&answers) {
            game.search.evaluate(answer);
            self.advance(game);
        }
        self.games = games;
        Ok(())
    }

    fn take_samples<'py>(&mut self, py: Python<'py>) -> PyResult<Samples<'py>> {
        let samples = std::mem::take(&mut self.samples);
        let positions = to_batch(py, samples.iter().map(|sample| sample.0))?;
        let policies: Vec<f32> = samples.iter().flat_map(|sample| sample.1).collect();
        let results: Vec<f32> = samples.iter().map(|sample| sample.2).collect();
        Ok((
            positions,
            policies.to_pyarray(py).reshape([samples.len(), COLS])?,
            results.to_pyarray(py),
        ))
    }
}

#[pyclass]
struct Match {
    /// Games still going, all waiting for the network.
    games: Vec<Game>,
    simulations: u32,
    opponent_simulations: u32,
    rng: Rng,
    /// Points and games finished when the network went first, then second.
    results: [(f32, u32); 2],
}

impl Match {
    fn finish(&mut self, game: &Game, points: f32) {
        let side = &mut self.results[usize::from(!game.network_starts)];
        side.0 += points;
        side.1 += 1;
    }

    /// Lets the plain search move. Returns whether the game goes on.
    fn opponent_moves(&mut self, game: &mut Game) -> bool {
        let seed = u64::from(self.rng.below(u32::MAX));
        let mut search = Search::new(game.board, seed);
        search.run(self.opponent_simulations);
        let col = search.best_column().expect("the game is not over");
        match game.play(col) {
            Status::Ongoing => return true,
            Status::Won => self.finish(game, 0.0),
            Status::Draw => self.finish(game, 0.5),
        }
        false
    }

    /// Moves one game along until it needs the network. Returns whether it goes on.
    fn advance(&mut self, game: &mut Game) -> bool {
        while game.search.next_position(self.simulations).is_none() {
            match game.play(most_visited(game.search.column_visits())) {
                Status::Ongoing => {}
                Status::Won => {
                    self.finish(game, 1.0);
                    return false;
                }
                Status::Draw => {
                    self.finish(game, 0.5);
                    return false;
                }
            }
            if !self.opponent_moves(game) {
                return false;
            }
        }
        true
    }
}

#[pymethods]
impl Match {
    #[new]
    fn new(games: usize, simulations: u32, opponent_simulations: u32, seed: u64) -> PyResult<Self> {
        if simulations < 2 || opponent_simulations == 0 {
            return Err(PyValueError::new_err(
                "needs at least 2 games, 2 simulations, and 1 simulation for the opponent",
            ));
        }
        let mut this = Self {
            games: Vec::new(),
            simulations,
            opponent_simulations,
            rng: Rng::new(seed),
            results: [(0.0, 0); 2],
        };
        for index in 0..games {
            let mut game = Game::new(Board::default());
            if index % 2 == 1 {
                game.network_starts = false;
                this.opponent_moves(&mut game);
            }
            game.search.next_position(simulations);
            this.games.push(game);
        }
        Ok(this)
    }

    fn positions<'py>(&self, py: Python<'py>) -> PyResult<Batch<'py>> {
        to_batch(py, self.games.iter().map(|game| game.search.pending()))
    }

    fn step(
        &mut self,
        policy: PyReadonlyArray2<f32>,
        win_rate: PyReadonlyArray1<f32>,
    ) -> PyResult<()> {
        let answers = evaluations(&policy, &win_rate, self.games.len())?;
        let games = std::mem::take(&mut self.games);
        for (mut game, answer) in games.into_iter().zip(&answers) {
            game.search.evaluate(answer);
            if self.advance(&mut game) {
                self.games.push(game);
            }
        }
        Ok(())
    }

    fn score(&self) -> (f32, f32) {
        let [first, second] = self.results.map(|(points, games)| points / games as f32);
        (first, second)
    }
}

/// Runs a published network the way the website does.
#[pyfunction]
fn evaluate<'py>(
    py: Python<'py>,
    network: &[u8],
    positions: PyReadonlyArray4<f32>,
) -> PyResult<(Bound<'py, PyArray2<f32>>, Bound<'py, PyArray1<f32>>)> {
    let network = Network::from_bytes(network)
        .ok_or_else(|| PyValueError::new_err("not a published network"))?;
    let positions = positions.as_array();
    if positions.shape()[1..] != [2, ROWS, COLS] {
        return Err(PyValueError::new_err(
            "positions must be (N, 2, ROWS, COLS)",
        ));
    }
    let planes: Vec<f32> = positions.iter().copied().collect();
    let (planes, _) = planes.as_chunks();
    let answers: Vec<Evaluation> = planes
        .iter()
        .map(|planes| network.evaluate_planes(planes))
        .collect();
    let policy: Vec<f32> = answers.iter().flat_map(|answer| answer.policy).collect();
    let win_rate: Vec<f32> = answers.iter().map(|answer| answer.win_rate).collect();
    Ok((
        policy.to_pyarray(py).reshape([answers.len(), COLS])?,
        win_rate.to_pyarray(py),
    ))
}

#[pymodule]
mod connect0_engine {
    #[pymodule_export]
    use super::{Match, SelfPlay, evaluate};

    #[pymodule_export]
    const ROWS: usize = engine::ROWS;
    #[pymodule_export]
    const COLS: usize = engine::COLS;
}
