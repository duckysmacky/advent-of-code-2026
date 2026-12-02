use std::collections::HashMap;

use super::Solution;

#[derive(Default)]
pub struct DaySolution;

impl Solution for DaySolution {
    type Output = u32;

    fn solve_part1(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let mut counts: HashMap<u32, u32> = HashMap::new();

        for line in input {
            let num = line.parse::<u32>().unwrap();

            *counts.entry(num).or_insert(0) += 1;
        }

        let mut counts = counts.into_iter()
            .collect::<Vec<_>>();

        counts.sort_by(|(_, a_cnt), (_, b_cnt)| b_cnt.cmp(a_cnt));

        let answer = counts.iter()
            .take(3)
            .fold(1, |acc, (num, _)| acc * num);

        Ok(answer)
    }

    fn solve_part2(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let mut counts: HashMap<u32, u32> = HashMap::new();

        for line in input {
            let num = line.parse::<u32>().unwrap();

            *counts.entry(num).or_insert(0) += 1;
        }

        let mut counts = counts.into_iter()
            .collect::<Vec<_>>();

        counts.sort_by(|(_, a_cnt), (_, b_cnt)| a_cnt.cmp(b_cnt));

        let answer = counts.iter()
            .take(3)
            .fold(1, |acc, (num, _)| acc * num);

        Ok(answer)
    }
}
