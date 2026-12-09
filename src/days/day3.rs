use super::Solution;

#[derive(Default)]
pub struct DaySolution;

struct Grid {
    cells: Vec<char>,
    width: usize,
    height: usize,
}

impl Grid {
    pub fn new(lines: Vec<String>) -> Self {
        let height = lines.len();
        let width = lines.first()
            .map(|line| line.len())
            .unwrap_or(0);

        let cells = lines.into_iter()
            .flat_map(|line| line.chars().collect::<Vec<char>>())
            .collect::<Vec<char>>();

        Self {
            cells,
            width,
            height,
        }
    }

    /// Faster value access
    pub fn get(&self, row: usize, col: usize) -> Option<char> {
        if row >= self.height || col >= self.width {
            return None;
        }

        let index = row * self.width + col;
        self.cells.get(index).copied()
    }

    /// Check whether the current pos with offset is a a square
    /// returns `false` on first invalid square
    /// returns `true` if the whole square if valid
    /// returns `None` on first out of bounds (no more squares exist for this position after this
    /// point)
    pub fn is_square(&self, row: usize, col: usize, offset: usize) -> Option<bool> {
        let points = [
            (row, col),
            (row, col + offset),
            (row + offset, col),
            (row + offset, col + offset),
        ];

        for (row, col) in points {
            if self.get(row, col)? != '#' {
                return Some(false);
            }
        }

        Some(true)
    }
}


impl Solution for DaySolution {
    type Output = u32;

    fn solve_part1(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let grid = Grid::new(input);
        let mut cnt = 0;

        for y in 0..grid.height {
            for x in 0..grid.width {
                for offset in 1..grid.width {
                    match grid.is_square(y, x, offset) {
                        Some(valid) if valid => cnt += 1,
                        None => break,
                        _ => continue,
                    }
                }
            }
        }

        Ok(cnt)
    }

    fn solve_part2(&self, input: Vec<String>) -> Result<Self::Output, String> {
        Ok(0)
    }
}
