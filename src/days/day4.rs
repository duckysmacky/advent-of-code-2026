use super::Solution;

#[derive(Default)]
pub struct DaySolution;

impl Solution for DaySolution {
    type Output = usize;

    fn solve_part1(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let sum = input.into_iter()
            .map(|line| {
                let barcode = line.chars()
                    .into_iter()
                    .collect::<Vec<char>>();
                let mut prev_seq = vec!['?'; line.len()];
                let mut instructions = 1;

                'instructions: while instructions < line.len() {
                    prev_seq.fill('?');

                    for seq in barcode.chunks(instructions) {
                        'colors: for (i, color) in seq.iter().enumerate() {
                            match prev_seq[i] {
                                prev_color if prev_color == '?' || prev_color == *color => {
                                    prev_seq[i] = *color;
                                    continue 'colors;
                                },
                                prev_color if *color == '?' => {
                                    continue 'colors;
                                },
                                _ => {
                                    instructions += 1;
                                    prev_seq.fill('?');
                                    continue 'instructions;
                                },
                            }
                        }
                    }

                    break;
                }
                
                instructions
            })
            .sum();

        Ok(sum)
    }

    fn solve_part2(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let barcode = input.into_iter()
            .flat_map(|line| line.chars().collect::<Vec<char>>())
            .collect::<Vec<char>>();

        let mut prev_seq = vec!['?'; barcode.len()];
        let mut instructions = 1;

        'instructions: while instructions < barcode.len() {
            prev_seq.fill('?');

            for seq in barcode.chunks(instructions) {
                'colors: for (i, color) in seq.iter().enumerate() {
                    match prev_seq[i] {
                        prev_color if prev_color == '?' || prev_color == *color => {
                            prev_seq[i] = *color;
                            continue 'colors;
                        },
                        prev_color if *color == '?' => {
                            continue 'colors;
                        },
                        _ => {
                            instructions += 1;
                            prev_seq.fill('?');
                            continue 'instructions;
                        },
                    }
                }
            }

            break;
        }

        Ok(instructions)
    }
}
