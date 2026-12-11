# Advent of Code 2026

My solutions for the annual Advent of Code event (https://adventofcode.com/)

> NO AI was used during this event!

## Run for yourself

The input goes in the `input/` directory in the format of `input/day_<{day}>/part_<{part}>.<data|test>` (e.g.: `input/day_1/part_1.data`)

Run with Cargo:

```bash
cargo run --release -- <day> <part> [--test]
```

## Solutions

This table contains the speeds for each day's solutions. Simply for show-off

| Day | Part 1 | Part 2 |
| --- | ------ | ------ |
| 1 | 0.253ms | 0.234ms |
| 2 | 0.036ms | 0.132ms |
| 3 | 0.711ms | 99.944ms |
| 4 | 1.244ms | 16.388ms |
| 5 | 0.070ms | 6.504ms |

## Runner engine

This year I decided to over-engineer the whole thing again and improve the solution runner engine from the previous year. This time I decided to create a static registry, in which I can register each day's solution once it is ready.

This means, the **ONLY** two things I need to change to register a new solution, is to the day's module (e.g., `mod day1`) and add it in the registry in form of a day number + runner pair.

This also made the actual trait itself much lighter and the whole pattern more Rust-idomatic!

See the whole setup below:

```rust
trait Solution : Default {
    type Output: Display + Debug;

    fn solve_part1(&self, input: Vec<String>) -> Result<Self::Output, String>;
    fn solve_part2(&self, input: Vec<String>) -> Result<Self::Output, String>;
}

type SolutionRunner = fn(Vec<String>, u8) -> Result<(), String>;

static SOLUTION_REGISTRY: LazyLock<HashMap<u8, SolutionRunner>> = LazyLock::new(|| HashMap::from([
    (1, run_solution::<day1::DaySolution> as SolutionRunner),
    // ... and so on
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
```

