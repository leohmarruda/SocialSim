//! Choosing at random.

/// An index below `len` other than `own`, from a draw in [0, 1). Needs `len` above 1.
pub fn other_index(draw: f64, own: usize, len: usize) -> usize {
    let k = (draw * (len - 1) as f64) as usize;
    k + (k >= own) as usize
}
