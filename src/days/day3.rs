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

    /// returns `false` on first invalid square
    /// returns `true` if the whole square if valid
    /// returns `None` on first out of bounds (no more squares exist for this position after this
    /// point)
    fn check_square(&self, points: SquarePoints) -> Option<bool> {
        for (row, col) in points {
            if self.get(row, col)? != '#' {
                return Some(false);
            }
        }

        Some(true)
    }

    /// Check whether the current pos with offset is a a square
    pub fn is_square(&self, row: usize, col: usize, offset: usize) -> Option<bool> {
        let points = generate_square_points(row, col, offset);
        self.check_square(points)   
    }
    
    /// Check whether the current pos with offset is a rotated square
    pub fn is_rotated_square(&self, row: usize, col: usize, offset: usize, rotation: usize) -> Option<bool> {
        let mut points = generate_square_points(row, col, offset);

        if rotation > 0 {
            rotate_points(&mut points, offset, rotation);
        }

        self.check_square(points)
    }
}

type SquarePoints = [(usize, usize); 4];

fn generate_square_points(row: usize, col: usize, offset: usize) -> SquarePoints {
    assert!(offset != 0, "offset of 0 is not allowed");
    [
        (row, col),                     // top left
        (row, col + offset),            // top right
        (row + offset, col),            // bottom left
        (row + offset, col + offset),   // bottom right
    ]
}

fn rotate_points(points: &mut SquarePoints, offset: usize, rotation: usize) {
    if rotation == 0 { return; }

    // normalize
    let rotation = rotation % (offset + 1);

    // 0 - y, 1 - x
    points[0].1 += rotation;
    points[1].0 += rotation;
    points[2].0 -= rotation;
    points[3].1 -= rotation;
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
        let grid = Grid::new(input);
        let mut cnt = 0;

        for y in 0..grid.height {
            for x in 0..grid.width {
                'offsets: for offset in 1..grid.width {
                    if grid.is_square(y, x, offset).is_none() {
                        break;
                    }

                    for rotation in 0..offset {
                        match grid.is_rotated_square(y, x, offset, rotation) {
                            Some(valid) if valid => cnt += 1,
                            None => break 'offsets,
                            _ => continue,
                        }
                    }
                }
            }
        }

        Ok(cnt)
    }
}
