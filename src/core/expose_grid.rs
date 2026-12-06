pub fn grid_columns(count: usize) -> usize {
    match count {
        0..=1 => 1,
        2..=4 => 2,
        5..=9 => 3,
        _ => 4,
    }
}

pub fn grid_next_index(current: usize, count: usize, cols: usize, dx: i32, dy: i32) -> usize {
    if count == 0 {
        return 0;
    }
    let cols = cols.max(1);
    let current = current.min(count - 1);
    let rows = count.div_ceil(cols);
    let row = (current / cols) as i64;
    let col = (current % cols) as i64;
    let row = (row + i64::from(dy)).clamp(0, rows as i64 - 1) as usize;
    let col = (col + i64::from(dx)).clamp(0, cols as i64 - 1) as usize;
    (row * cols + col).min(count - 1)
}
