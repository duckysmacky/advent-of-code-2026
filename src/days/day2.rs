use std::collections::HashMap;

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

fn get_furthest(instructions: &HashMap<char, u32>, current: char) -> (char, usize) {
    let mut furthest = current;
    let mut i = WAYPOINTS.iter().position(|c| *c == current).unwrap();
    let mut distance = WAYPOINTS.len();

    while instructions.get(&furthest).unwrap_or(&0) == &0 {
        i = if i == 0 { WAYPOINTS.len() - 1 } else { i - 1 };
        furthest = WAYPOINTS[i];
        distance -= 1;
    }

    (furthest, distance)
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
        let mut instructions: HashMap<char, u32> = HashMap::new();

        input[0].chars()
            .into_iter()
            .for_each(|c| *instructions.entry(c).or_insert(0) += 1);

        let mut current = 'r';

        let mut total = 0;
        while !instructions.is_empty() {
            let (furthest, distance) = get_furthest(&instructions, current);

            let entry = instructions.entry(furthest).or_insert(1);
            *entry -= 1;
            if *entry == 0 {
                instructions.remove(&furthest);
            }

            current = furthest;
            total += distance;
        }

        Ok(total)
    }
}
