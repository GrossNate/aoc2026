#[derive(Debug, Copy, Clone)]
enum CompareType {
    Lt,
    Gt,
}

#[derive(Debug, Copy, Clone)]
struct IfGate {
    compare_type: CompareType,
    compare_to: isize,
}

#[derive(Debug)]
enum InstructionType {
    AccPlus,
    MinusAcc,
}

#[derive(Debug)]
struct Instruction {
    instruction_type: InstructionType,
    operand: isize,
    if_gate: Option<IfGate>,
}

impl Instruction {
    fn build(line: &str) -> Instruction {
        let words = line.split_whitespace().collect::<Vec<&str>>();
        let (instruction_type, operand) = match words.as_slice() {
            &["acc", "=", "acc", "+", operand_str, ..] => (
                InstructionType::AccPlus,
                operand_str.parse::<isize>().expect(""),
            ),
            &["acc", "=", operand_str, "-", "acc", ..] => (
                InstructionType::MinusAcc,
                operand_str.parse::<isize>().expect(""),
            ),
            _ => (InstructionType::MinusAcc, 69),
        };
        let if_gate = match words.as_slice() {
            &[.., "<", compare_to_str] => Some(IfGate {
                compare_type: CompareType::Lt,
                compare_to: compare_to_str.parse::<isize>().expect(""),
            }),
            &[.., ">", compare_to_str] => Some(IfGate {
                compare_type: CompareType::Gt,
                compare_to: compare_to_str.parse::<isize>().expect(""),
            }),
            _ => None,
        };
        Instruction {
            instruction_type,
            operand,
            if_gate,
        }
    }

    fn execute(&self, acc: isize) -> isize {
        // println!("{:?}", self);
        if let Some(IfGate {
            compare_type,
            compare_to,
        }) = self.if_gate.clone()
        {
            match compare_type {
                CompareType::Lt => {
                    if acc >= compare_to {
                        return acc;
                    }
                }
                CompareType::Gt => {
                    if acc <= compare_to {
                        return acc;
                    }
                }
            }
        }
        match self.instruction_type {
            InstructionType::AccPlus => acc + self.operand,
            InstructionType::MinusAcc => self.operand - acc,
        }
    }
}

pub fn calc_result<'a>(contents: &'a str) -> Result<isize, String> {
    let instructions = contents
        .lines()
        .map(Instruction::build)
        .collect::<Vec<Instruction>>();

    Ok(instructions.iter().fold(2026, |acc, instruction| {
        // println!("start: {acc}");
        let end_val = instruction.execute(acc);
        // println!("end: {end_val}");
        end_val
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t1() {
        let contents = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!(3545, calc_result(contents).expect(""));
    }
}
