use crate::board::{Board, COLS, Status};
use crate::mcts::ColumnStats;
use crate::rng::Rng;

/// How strongly PUCT favours moves the network likes but the search has rarely tried.
const EXPLORATION: f32 = 1.25;

/// Share of the root policy replaced by noise during self-play.
const NOISE: f32 = 0.25;

const NONE: u32 = 0;

/// What the network says about a position.
#[derive(Clone, Copy, Debug)]
pub struct Evaluation {
    /// How promising each column looks. Full columns are ignored and the rest
    /// is rescaled to sum to 1.
    pub policy: [f32; COLS],
    /// Expected result for the player to move: 1 is a win, 0.5 a draw.
    pub win_rate: f32,
}

#[derive(Clone, Default)]
struct Node {
    children: [u32; COLS],
    /// Zero for full columns.
    priors: [f32; COLS],
    visits: u32,
    /// Sum of results for the player who moved into this node.
    score: f32,
}

/// The AlphaZero search. A network's evaluation replaces random playouts, and
/// its policy decides which moves to look at first.
///
/// The network runs outside this crate, so searching is a conversation: call
/// `next_position`, evaluate what it returns, hand the answer to `evaluate`, repeat.
pub struct GuidedSearch {
    root: Board,
    nodes: Vec<Node>,
    path: Vec<u32>,
    leaf: Board,
}

impl GuidedSearch {
    /// `root` must not be a finished game.
    pub fn new(root: Board) -> Self {
        debug_assert_eq!(root.status(), Status::Ongoing);
        Self {
            root,
            nodes: vec![Node::default()],
            path: Vec::new(),
            leaf: root,
        }
    }

    /// Searches until a position needs the network, or returns `None` once the
    /// tree holds `simulations` results.
    pub fn next_position(&mut self, simulations: u32) -> Option<Board> {
        while self.nodes[0].visits < simulations {
            match self.descend() {
                Status::Ongoing => return Some(self.leaf),
                Status::Won => self.back_up(1.0),
                Status::Draw => self.back_up(0.5),
            }
        }
        None
    }

    /// The position `next_position` last returned.
    pub fn pending(&self) -> Board {
        self.leaf
    }

    /// Adds the network's answer for the pending position.
    pub fn evaluate(&mut self, evaluation: &Evaluation) {
        let index = *self.path.last().expect("next_position was called") as usize;
        self.nodes[index].priors = legal_policy(&self.leaf, &evaluation.policy);
        self.back_up(1.0 - evaluation.win_rate);
    }

    /// Mixes noise into the root policy, so self-play keeps trying new moves.
    /// Call it after the root has been evaluated.
    pub fn add_noise(&mut self, rng: &mut Rng) {
        // Normalised exponentials are a Dirichlet distribution with alpha 1.
        let noise = legal_policy(&self.root, &std::array::from_fn(|_| -rng.unit().ln()));
        for (prior, noise) in self.nodes[0].priors.iter_mut().zip(noise) {
            *prior += NOISE * (noise - *prior);
        }
    }

    pub fn visits(&self) -> u32 {
        self.nodes[0].visits
    }

    /// Visits per column, which is what the policy learns to predict.
    pub fn column_visits(&self) -> [u32; COLS] {
        self.nodes[0].children.map(|child| match child {
            NONE => 0,
            child => self.nodes[child as usize].visits,
        })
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

    /// The line of play the search considers most likely, best move first.
    pub fn expected_line(&self) -> impl Iterator<Item = usize> {
        let mut node = 0;
        std::iter::from_fn(move || {
            let children = self.nodes[node].children;
            let (col, child) = (0..COLS)
                .map(|col| (col, children[col] as usize))
                .filter(|&(_, child)| child != NONE as usize)
                .max_by_key(|&(_, child)| self.nodes[child].visits)?;
            node = child;
            Some(col)
        })
    }

    /// Follows the best moves to the first node the network has not seen.
    fn descend(&mut self) -> Status {
        self.leaf = self.root;
        self.path.clear();
        self.path.push(0);
        let mut node = 0;
        loop {
            let status = self.leaf.status();
            if status != Status::Ongoing || self.nodes[node].visits == 0 {
                return status;
            }
            let col = self.select(node);
            self.leaf.play(col);
            if self.nodes[node].children[col] == NONE {
                self.nodes[node].children[col] = self.nodes.len() as u32;
                self.nodes.push(Node::default());
            }
            node = self.nodes[node].children[col] as usize;
            self.path.push(node as u32);
        }
    }

    fn select(&self, index: usize) -> usize {
        let node = &self.nodes[index];
        // An untried move is assumed to be as good as the position itself.
        let expected = 1.0 - node.score / node.visits as f32;
        let scale = EXPLORATION * (node.visits as f32).sqrt();
        let puct = |col: usize| {
            let (win_rate, visits) = match node.children[col] {
                NONE => (expected, 0),
                child => {
                    let child = &self.nodes[child as usize];
                    (child.score / child.visits as f32, child.visits)
                }
            };
            win_rate + scale * node.priors[col] / (1 + visits) as f32
        };
        (0..COLS)
            .filter(|&col| node.priors[col] > 0.0)
            .max_by(|&a, &b| puct(a).total_cmp(&puct(b)))
            .expect("an ongoing game has a legal move")
    }

    fn back_up(&mut self, mut score: f32) {
        for &index in self.path.iter().rev() {
            let node = &mut self.nodes[index as usize];
            node.visits += 1;
            node.score += score;
            score = 1.0 - score;
        }
    }
}

/// Clears full columns and rescales the rest to sum to 1. Every legal move
/// keeps a tiny share, so the search can still reach it.
fn legal_policy(board: &Board, policy: &[f32; COLS]) -> [f32; COLS] {
    let legal: [f32; COLS] = std::array::from_fn(|col| {
        if board.can_play(col) {
            policy[col].max(1e-6)
        } else {
            0.0
        }
    });
    let total: f32 = legal.iter().sum();
    legal.map(|share| share / total)
}
