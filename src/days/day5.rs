use std::collections::HashSet;

use crate::days::day5::Button::Multiply;

use super::Solution;

#[derive(Default)]
pub struct DaySolution;

enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Map(u8, u8),
    Octal,
    Remove,
}

impl Button {
    pub fn parse(text: &str) -> Option<Self> {
        let mut chars = text.chars();

        if chars.next() != Some('[') {
            return None;
        }

        fn to_digit(c: char) -> u8 {
            c as u8 - b'0'
        }

        match chars.next()? {
            num @ '0'..='9' => match chars.next()? {
                ']' => Some(Button::Append(to_digit(num))),
                _ => {
                    let val = chars.find(|c| c.is_ascii_digit())?;
                    Some(Button::Map(to_digit(num), to_digit(val)))
                }
            },
            '*' => {
                let num = chars.next()?;
                Some(Button::Multiply(to_digit(num)))
            },
            '/' => {
                let num = chars.next()?;
                Some(Button::Divide(to_digit(num)))
            },
            'o' => Some(Button::Octal),
            'b' => Some(Button::Remove),
            _ => None,
        }
    }

    pub fn apply(&self, num: u32) -> u32 {
        match self {
            Button::Append(val) => match num {
                0 => *val as u32,
                _ => num * 10 + *val as u32,
            },
            Multiply(val) => num * *val as u32,
            Button::Divide(val) => num / *val as u32,
            Button::Map(target, val) => replace_digit(num, *target as u32, *val as u32),
            Button::Octal => to_octal_digits(num),
            Button::Remove => match num {
                0 => 0,
                _ => num / 10,
            },
        }
    }
}

fn replace_digit(mut n: u32, target: u32, replacement: u32) -> u32 {
    if n == 0 {
        return if target == 0 { replacement } else { 0 };
    }

    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        let mut digit = n % 10;
        if digit == target {
            digit = replacement;
        }
        result += digit * place;
        place *= 10;
        n /= 10;
    }

    result
}

fn to_octal_digits(mut n: u32) -> u32 {
    if n == 0 {
        return 0;
    }

    let mut digits = Vec::new();

    while n > 0 {
        digits.push(n % 8);
        n /= 8;
    }

    digits.reverse();
    digits.iter().fold(0, |acc, &d| acc * 10 + d)
}

fn count_digits(n: u32) -> u32 {
    n.checked_ilog10().unwrap_or(0) + 1
}

impl Solution for DaySolution {
    type Output = u32;

    fn solve_part1(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let buttons = input.into_iter()
            .next()
            .unwrap()
            .split_whitespace()
            .map(|b| Button::parse(b).unwrap())
            .collect::<Vec<Button>>();

        let mut nums = HashSet::new();
        nums.insert(0);

        fn press(
            buttons: &Vec<Button>,
            nums: &mut HashSet<u32>, 
            mut num: u32, 
            mut presses: u8,
            button: &Button,
        ) {
            num = button.apply(num);
            presses += 1;
            nums.insert(num);

            if presses >= 3 { return; }

            for button in buttons {
                press(buttons, nums, num, presses, button);
            }
        }

        for button in &buttons {
            press(&buttons, &mut nums, 0, 0, button);
        }

        let sum = nums.into_iter().sum();

        Ok(sum)
    }

    fn solve_part2(&self, input: Vec<String>) -> Result<Self::Output, String> {
        let buttons = input.into_iter()
            .next()
            .unwrap()
            .split_whitespace()
            .map(|b| Button::parse(b).unwrap())
            .collect::<Vec<Button>>();

        let mut nums = HashSet::new();
        nums.insert(0);

        fn press(
            buttons: &Vec<Button>,
            nums: &mut HashSet<u32>, 
            mut num: u32, 
            mut presses: u8,
            button: &Button,
        ) {
            num = button.apply(num);
            presses += 1;

            if count_digits(num) > 4 || nums.contains(&num) { return; }
            
            nums.insert(num);

            for button in buttons {
                press(buttons, nums, num, presses, button);
            }
        }

        for button in &buttons {
            press(&buttons, &mut nums, 0, 0, button);
        }

        let sum = nums.into_iter().sum();

        Ok(sum)
    }
}
