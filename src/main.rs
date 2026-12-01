use std::process;

mod days;
mod util;

const USAGE: &'static str = "aoc <day> <part> [--test]";

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        eprintln!("Error: invalid amount of arguments provided!");
        print_and_exit();
    }

    let day = match args[1].parse::<u8>() {
        Ok(day) if (day >= 1 && day <= 12) => day,
        _ => {
            eprintln!("Error: Invalid day specified");
            print_and_exit();
        }
    };
    
    let part = match args[2].parse::<u8>() {
        Ok(part) if (part == 1 || part == 2) => part,
        _ => {
            eprintln!("Error: Invalid part specified");
            print_and_exit();
        }
    };

    let test = args.len() > 3 && args[3] == "--test";

    if let Err(err) = days::run(day, part, test) {
        eprintln!("Error running day #{}: {}", day, err);
        process::exit(1);
    }
}

fn print_and_exit() -> ! {
    println!("{}", USAGE);
    process::exit(1);
}
