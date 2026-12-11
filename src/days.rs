use std::{
    collections::HashMap,
    sync::LazyLock,
    fmt::{Display, Debug},
    time::Instant,
};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;

trait Solution : Default {
    type Output: Display + Debug;

    fn solve_part1(&self, input: Vec<String>) -> Result<Self::Output, String>;
    fn solve_part2(&self, input: Vec<String>) -> Result<Self::Output, String>;
}

type SolutionRunner = fn(Vec<String>, u8) -> Result<(), String>;

static SOLUTION_REGISTRY: LazyLock<HashMap<u8, SolutionRunner>> = LazyLock::new(|| HashMap::from([
    (1, run_solution::<day1::DaySolution> as SolutionRunner),
    (2, run_solution::<day2::DaySolution> as SolutionRunner),
    (3, run_solution::<day3::DaySolution> as SolutionRunner),
    (4, run_solution::<day4::DaySolution> as SolutionRunner),
    (5, run_solution::<day5::DaySolution> as SolutionRunner),
]));

fn run_solution<S: Solution>(input: Vec<String>, part: u8) -> Result<(), String> {
    let solution = S::default();

    let start = Instant::now();
    let result = match part {
        1 => solution.solve_part1(input),
        2 => solution.solve_part2(input),
        _ => Err("Invalid part number".to_string()),
    }?;

    let duration = start.elapsed();
    let total_ms = duration.as_secs_f64() * 1000f64;

    println!("Part #{} answer: {}", part, result);
    println!("Took {:.3}ms to run", total_ms);
    Ok(())
}

pub fn run(day: u8, part: u8, test: bool) -> Result<(), String> {
    let input = crate::util::read_input(day, part, test)?;

    match SOLUTION_REGISTRY.get(&day) {
        Some(solution) => solution(input, part),
        None => Err("Day not found".to_string()),
    }
}
