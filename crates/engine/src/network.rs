use crate::board::{Board, COLS, ROWS};
use crate::guided::Evaluation;

const CELLS: usize = ROWS * COLS;
const PLANES: usize = 2;
/// Cells under a filter.
const KERNEL: usize = 3 * 3;

/// The trained network, small enough to run without a machine learning library.
///
/// Values are stored cell by cell with all channels of a cell side by side, so
/// the innermost loops run over channels and compile to SIMD.
pub struct Network {
    channels: usize,
    convolutions: Vec<Layer>,
    policy: Layer,
    value: Layer,
}

struct Layer {
    /// One row of `outputs` weights per input.
    weights: Vec<f32>,
    bias: Vec<f32>,
}

impl Network {
    /// Reads the format written by `training/src/connect0/publish.py`: the number
    /// of channels and convolutions as `u32`, then every layer's weights and bias
    /// as `f16`, all little-endian. Returns `None` if the size does not add up.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (header, values) = bytes.split_at_checked(8)?;
        let number = |at: usize| u32::from_le_bytes(header[at..at + 4].try_into().unwrap());
        let (channels, count) = (number(0) as usize, number(4) as usize);
        if !(1..=1024).contains(&channels) || !(1..=64).contains(&count) {
            return None;
        }

        let (pairs, []) = values.as_chunks() else {
            return None;
        };
        let mut values = pairs
            .iter()
            .map(|&pair| from_half(u16::from_le_bytes(pair)));
        let mut layer = |inputs: usize, outputs: usize| {
            let mut read = |count: usize| -> Option<Vec<f32>> {
                let list: Vec<f32> = values.by_ref().take(count).collect();
                (list.len() == count).then_some(list)
            };
            Some(Layer {
                weights: read(inputs * outputs)?,
                bias: read(outputs)?,
            })
        };
        let convolutions = (0..count)
            .map(|index| {
                let inputs = if index == 0 { PLANES } else { channels };
                layer(KERNEL * inputs, channels)
            })
            .collect::<Option<_>>()?;
        let policy = layer(CELLS * channels, COLS)?;
        let value = layer(CELLS * channels, 1)?;
        values.next().is_none().then_some(Self {
            channels,
            convolutions,
            policy,
            value,
        })
    }

    pub fn evaluate(&self, board: &Board) -> Evaluation {
        self.evaluate_planes(&board.planes())
    }

    /// Evaluates a position in the layout of `Board::planes`.
    pub fn evaluate_planes(&self, planes: &[f32; PLANES * CELLS]) -> Evaluation {
        let mut cells: Vec<f32> = (0..CELLS)
            .flat_map(|cell| (0..PLANES).map(move |plane| planes[plane * CELLS + cell]))
            .collect();
        for layer in &self.convolutions {
            cells = self.convolve(layer, &cells);
        }

        let policy = softmax(self.policy.apply(&cells));
        let value = self.value.apply(&cells)[0];
        Evaluation {
            policy: std::array::from_fn(|col| policy[col]),
            win_rate: 1.0 / (1.0 + (-value).exp()),
        }
    }

    /// A 3x3 convolution that keeps the board's size, followed by ReLU.
    fn convolve(&self, layer: &Layer, input: &[f32]) -> Vec<f32> {
        let inputs = input.len() / CELLS;
        let mut output = Vec::with_capacity(CELLS * self.channels);
        for row in 0..ROWS {
            for col in 0..COLS {
                let start = output.len();
                output.extend_from_slice(&layer.bias);
                let sums = &mut output[start..];
                for offset in 0..KERNEL {
                    // Off the board on the low side wraps to a huge number.
                    let from_row = (row + offset / 3).wrapping_sub(1);
                    let from_col = (col + offset % 3).wrapping_sub(1);
                    if from_row >= ROWS || from_col >= COLS {
                        continue;
                    }
                    let cell = (from_row * COLS + from_col) * inputs;
                    layer.add(offset * inputs, &input[cell..cell + inputs], sums);
                }
                for sum in sums {
                    *sum = sum.max(0.0);
                }
            }
        }
        output
    }
}

impl Layer {
    fn apply(&self, input: &[f32]) -> Vec<f32> {
        let mut sums = self.bias.clone();
        self.add(0, input, &mut sums);
        sums
    }

    /// Adds `input` times the weight rows starting at `first`.
    fn add(&self, first: usize, input: &[f32], sums: &mut [f32]) {
        let outputs = sums.len();
        let rows = self.weights[first * outputs..].chunks_exact(outputs);
        for (&value, weights) in input.iter().zip(rows) {
            // ReLU leaves many zeros, and skipping them is a big win.
            if value != 0.0 {
                for (sum, weight) in sums.iter_mut().zip(weights) {
                    *sum += value * weight;
                }
            }
        }
    }
}

fn softmax(mut values: Vec<f32>) -> Vec<f32> {
    let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    for value in &mut values {
        *value = (*value - max).exp();
    }
    let total: f32 = values.iter().sum();
    values.iter().map(|value| value / total).collect()
}

/// Expands a half-precision float. Infinities do not occur in trained weights.
fn from_half(bits: u16) -> f32 {
    let sign = if bits >> 15 == 1 { -1.0 } else { 1.0 };
    let exponent = i32::from(bits >> 10 & 0x1f);
    let fraction = f32::from(bits & 0x3ff) / 1024.0;
    let size = if exponent == 0 {
        fraction * 2f32.powi(-14)
    } else {
        (1.0 + fraction) * 2f32.powi(exponent - 15)
    };
    sign * size
}
