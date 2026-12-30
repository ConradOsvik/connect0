use crate::board::{Board, COLS, Status, column_of};
use crate::rng::Rng;

/// How strongly UCB1 favours moves it has rarely tried.
const EXPLORATION: f32 = 1.2;

/// Stands for "not in the tree yet". Index 0 is the root, which is nobody's child.
const NONE: u32 = 0;

#[derive(Clone, Default)]
struct Node {
    children: [u32; COLS],
    visits: u32,
    /// Wins plus half the draws, for the player who moved into this node.
    score: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnStats {
    pub visits: u32,
    /// Expected result for the player to move: 1 is a win, 0.5 a draw.
    pub win_rate: f32,
}

/// Monte Carlo tree search with UCB1 selection and uniformly random playouts.
pub struct Search {
    root: Board,
    nodes: Vec<Node>,
    path: Vec<u32>,
    rng: Rng,
}

impl Search {
    pub fn new(root: Board, seed: u64) -> Self {
        Self {
            root,
            nodes: vec![Node::default()],
            path: Vec::new(),
            rng: Rng::new(seed),
        }
    }

    /// Plays `count` more simulated games. Can be called repeatedly.
    pub fn run(&mut self, count: u32) {
        if self.root.status() != Status::Ongoing {
            return;
        }
        for _ in 0..count {
            self.simulate();
        }
    }

    pub fn visits(&self) -> u32 {
        self.nodes[0].visits
    }

    /// `None` for a column that is full or has not been tried.
    pub fn column(&self, col: usize) -> Option<ColumnStats> {
        let child = *self.nodes[0].children.get(col)?;
        (child != NONE).then(|| {
            let node = &self.nodes[child as usize];
            ColumnStats {
                visits: node.visits,
                win_rate: node.score / node.visits as f32,
            }
        })
    }

    pub fn best_column(&self) -> Option<usize> {
        self.most_visited(0).map(|(col, _)| col)
    }

    /// The line of play the search considers most likely, best move first.
    pub fn expected_line(&self) -> impl Iterator<Item = usize> {
        let mut node = 0;
        std::iter::from_fn(move || {
            let (col, child) = self.most_visited(node)?;
            node = child;
            Some(col)
        })
    }

    fn most_visited(&self, node: usize) -> Option<(usize, usize)> {
        self.nodes[node]
            .children
            .iter()
            .enumerate()
            .filter(|&(_, &child)| child != NONE)
            .map(|(col, &child)| (col, child as usize))
            .max_by_key(|&(_, child)| self.nodes[child].visits)
    }

    fn simulate(&mut self) {
        let mut board = self.root;
        let mut node = 0;
        self.path.clear();
        self.path.push(0);

        // Walk down the tree until the game ends or a new move is added.
        let mut score = loop {
            match board.status() {
                Status::Won => break 1.0,
                Status::Draw => break 0.5,
                Status::Ongoing => {}
            }
            let (cell, is_new) = self.select(node, &board);
            let col = column_of(cell);
            board.play_cell(cell);
            if is_new {
                self.nodes[node].children[col] = self.nodes.len() as u32;
                self.nodes.push(Node::default());
            }
            node = self.nodes[node].children[col] as usize;
            self.path.push(node as u32);
            if is_new {
                break self.playout(board);
            }
        };

        // `score` belongs to whoever moved last, so it flips at every step up.
        for &index in self.path.iter().rev() {
            let node = &mut self.nodes[index as usize];
            node.visits += 1;
            node.score += score;
            score = 1.0 - score;
        }
    }

    /// Picks a random untried move if there is one, otherwise the best by UCB1.
    fn select(&mut self, node: usize, board: &Board) -> (u64, bool) {
        let node = &self.nodes[node];
        let moves = board.landing_cells();

        let untried = bits(moves)
            .filter(|&cell| node.children[column_of(cell)] == NONE)
            .fold(0, |all, cell| all | cell);
        if untried != 0 {
            return (random_bit(untried, &mut self.rng), true);
        }

        let log_visits = (node.visits as f32).ln();
        let mut best = (0, f32::NEG_INFINITY);
        for cell in bits(moves) {
            let child = &self.nodes[node.children[column_of(cell)] as usize];
            let visits = child.visits as f32;
            let ucb = child.score / visits + EXPLORATION * (log_visits / visits).sqrt();
            if ucb > best.1 {
                best = (cell, ucb);
            }
        }
        (best.0, false)
    }

    /// Plays random moves to the end. Returns the score for whoever moved last
    /// in `board`.
    fn playout(&mut self, mut board: Board) -> f32 {
        let mut score_if_won = 1.0;
        loop {
            match board.status() {
                Status::Won => return score_if_won,
                Status::Draw => return 0.5,
                Status::Ongoing => {}
            }
            board.play_cell(random_bit(board.landing_cells(), &mut self.rng));
            score_if_won = 1.0 - score_if_won;
        }
    }
}

fn bits(mut set: u64) -> impl Iterator<Item = u64> {
    std::iter::from_fn(move || {
        let lowest = set.isolate_lowest_one();
        set ^= lowest;
        (lowest != 0).then_some(lowest)
    })
}

fn random_bit(set: u64, rng: &mut Rng) -> u64 {
    let skip = rng.below(set.count_ones()) as usize;
    bits(set).nth(skip).expect("set is not empty")
}
