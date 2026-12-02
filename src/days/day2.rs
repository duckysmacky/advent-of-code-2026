use super::Solution;

#[derive(Default)]
pub struct DaySolution;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn move_to(pos: &mut usize, waypont: char) {
    let mut moved = 0;
    let mut i = *pos % WAYPOINTS.len();

    while WAYPOINTS[i] != waypont || moved == 0 {
        moved += 1;
        i = (*pos + moved) % WAYPOINTS.len();
    }

    *pos += moved;
}

impl Solution for DaySolution {
    type Output = usize;

    fn solve_part1(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let mut pos = 0;

        input[0].chars()
            .into_iter()
            .for_each(|c| move_to(&mut pos, c));

        Ok(pos)
    }

    fn solve_part2(&self, input: Vec<String>) -> Result<Self::Output, String> {
        Ok(0)
    }
}
