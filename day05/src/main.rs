use std::collections::HashSet;

trait InstructionTrait {
    fn perform(&self, value: i32) -> i32;
}

struct Append {
    value: i32,
}

impl Append {
    fn new(value: i32) -> Self {
        Append { value }
    }
}

impl InstructionTrait for Append {
    fn perform(&self, value: i32) -> i32 {
        value * 10 + self.value
    }
}

struct Multiply {
    value: i32,
}

impl Multiply {
    fn new(value: i32) -> Self {
        Multiply { value }
    }
}

impl InstructionTrait for Multiply {
    fn perform(&self, value: i32) -> i32 {
        value * self.value
    }
}

struct Divide {
    value: i32,
}

impl Divide {
    fn new(value: i32) -> Self {
        Divide { value }
    }
}

impl InstructionTrait for Divide {
    fn perform(&self, value: i32) -> i32 {
        value.checked_div(self.value).unwrap_or(0)
    }
}

struct Replace {
    key: char,
    value: char,
}

impl Replace {
    fn new(key: char, value: char) -> Self {
        Replace { key, value }
    }
}

impl InstructionTrait for Replace {
    fn perform(&self, value: i32) -> i32 {
        value
            .to_string()
            .chars()
            .map(|c| if c == self.key { self.value } else { c })
            .collect::<String>()
            .parse()
            .unwrap()
    }
}

struct Octal {}

impl Octal {
    fn new() -> Self {
        Octal {}
    }
}

impl InstructionTrait for Octal {
    fn perform(&self, value: i32) -> i32 {
        let mut n = value;
        let mut result = 0;
        let mut multiplier = 1;
        while n > 0 {
            result += (n % 8) * multiplier;
            n /= 8;
            multiplier *= 10;
        }

        result
    }
}

struct Backspace {}

impl Backspace {
    fn new() -> Self {
        Backspace {}
    }
}

impl InstructionTrait for Backspace {
    fn perform(&self, value: i32) -> i32 {
        value / 10
    }
}

enum Instruction {
    Append(Append),
    Multiply(Multiply),
    Divide(Divide),
    Replace(Replace),
    Octal(Octal),
    Backspace(Backspace),
}

impl Instruction {
    fn parse_number(input: &str) -> i32 {
        input
            .chars()
            .filter_map(|c| c.to_digit(10))
            .fold(0, |acc, digit| acc * 10 + digit as i32)
    }

    fn new(input: &str) -> Self {
        match input {
            "[bksp]" => Instruction::Backspace(Backspace::new()),
            "[oct]" => Instruction::Octal(Octal::new()),
            s if s.starts_with("[*") => {
                Instruction::Multiply(Multiply::new(Instruction::parse_number(input)))
            }
            s if s.starts_with("[/") => {
                Instruction::Divide(Divide::new(Instruction::parse_number(input)))
            }
            s if s.contains("->") => {
                let mut split = input.splitn(2, "->");
                Instruction::Replace(Replace::new(
                    split.nth(0).unwrap().chars().nth(1).unwrap(),
                    split.nth(0).unwrap().chars().nth(0).unwrap(),
                ))
            }
            _ => Instruction::Append(Append::new(Instruction::parse_number(input))),
        }
    }
}

impl InstructionTrait for Instruction {
    fn perform(&self, value: i32) -> i32 {
        match self {
            Instruction::Append(append) => append.perform(value),
            Instruction::Multiply(multiply) => multiply.perform(value),
            Instruction::Divide(divide) => divide.perform(value),
            Instruction::Replace(replace) => replace.perform(value),
            Instruction::Octal(octal) => octal.perform(value),
            Instruction::Backspace(backspace) => backspace.perform(value),
        }
    }
}

fn push_buttons(
    set: &HashSet<i32>,
    instructions: &[Instruction],
    limit: Option<i32>,
) -> HashSet<i32> {
    instructions
        .iter()
        .flat_map(|inst| set.iter().map(move |&it| inst.perform(it)))
        .filter(|&res| limit.is_none_or(|l| res <= l))
        .collect()
}

#[cfg(test)]
mod tests;

fn main() {
    let input = "[0->9] [bksp] [1->9] [/2] [oct] [3] [2] [*9] [*5]";
    let mut instructions: Vec<Instruction> = Vec::new();
    for i in input.split_whitespace() {
        instructions.push(Instruction::new(i));
    }

    {
        let mut final_set = HashSet::from([0]);
        let mut curr_set = HashSet::from([0]);

        for _ in 0..3 {
            curr_set = push_buttons(&curr_set, &instructions, None)
                .into_iter()
                .filter(|&val| final_set.insert(val))
                .collect();
        }

        let result: i32 = final_set.iter().sum();
        println!("{}", result);
    }
    {
        let mut final_set = HashSet::from([0]);
        let mut curr_set = HashSet::from([0]);

        while !curr_set.is_empty() {
            curr_set = push_buttons(&curr_set, &instructions, Some(9999))
                .into_iter()
                .filter(|&val| final_set.insert(val))
                .collect();
        }

        let result: i32 = final_set.iter().sum();
        println!("{}", result);
    }
}
