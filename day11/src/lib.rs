#[derive(Debug, Copy, Clone)]
enum CompareType {
    Lt,
    Gt,
}

#[derive(Debug, Copy, Clone)]
struct IfGate {
    compare_type: CompareType,
    compare_to: i128,
}

#[derive(Debug)]
enum InstructionType {
    AccPlus,
    MinusAcc,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn new(lo: i128, hi: i128) -> Option<Self> {
        (lo <= hi).then_some(Self { lo, hi })
    }
    fn add_to(self, amount: i128) -> Self {
        Self {
            lo: self.lo - amount,
            hi: self.hi - amount,
        }
    }
    fn subtract_from(self, amount: i128) -> Self {
        Self {
            lo: amount - self.hi,
            hi: amount - self.lo,
        }
    }
    fn clip_lower(self, min: i128) -> Option<Self> {
        (min <= self.hi).then_some(Self {
            lo: self.lo.max(min),
            hi: self.hi,
        })
    }
    fn clip_upper(self, max: i128) -> Option<Self> {
        (max >= self.lo).then_some(Self {
            lo: self.lo,
            hi: self.hi.min(max),
        })
    }
    fn value_count(self) -> u128 {
        (self.hi - self.lo + 1) as u128
    }
}

#[derive(Clone, Debug)]
struct IntervalSet {
    intervals: Vec<Interval>,
}

impl IntervalSet {
    fn new() -> Self {
        let intervals = Vec::new();
        Self { intervals }
    }
    fn push(&mut self, interval: Interval) {
        self.intervals.push(interval);
    }
    fn normalize(&mut self) {
        self.intervals.sort_unstable_by_key(|interval| interval.lo);
        let len = self.intervals.len();
        if len == 0 {
            return;
        }
        let mut write = 0;

        for read in 1..len {
            let next = self.intervals[read];
            let last_hi = self.intervals[write].hi;
            if next.lo <= last_hi + 1 {
                self.intervals[write].hi = last_hi.max(next.hi);
            } else {
                write += 1;
                self.intervals[write] = next;
            }
        }
        self.intervals.truncate(write + 1);
    }
    fn value_count(&mut self) -> u128 {
        self.normalize();
        self.intervals
            .iter()
            .fold(0, |acc, interval| acc + interval.value_count())
    }
}

#[derive(Debug)]
struct Instruction {
    instruction_type: InstructionType,
    operand: i128,
    if_gate: Option<IfGate>,
}

impl Instruction {
    fn build(line: &str) -> Instruction {
        let words = line.split_whitespace().collect::<Vec<&str>>();
        let (instruction_type, operand) = match words.as_slice() {
            &["acc", "=", "acc", "+", operand_str, ..] => (
                InstructionType::AccPlus,
                operand_str.parse::<i128>().expect(""),
            ),
            &["acc", "=", operand_str, "-", "acc", ..] => (
                InstructionType::MinusAcc,
                operand_str.parse::<i128>().expect(""),
            ),
            _ => (InstructionType::MinusAcc, 69),
        };
        let if_gate = match words.as_slice() {
            &[.., "<", compare_to_str] => Some(IfGate {
                compare_type: CompareType::Lt,
                compare_to: compare_to_str.parse::<i128>().expect(""),
            }),
            &[.., ">", compare_to_str] => Some(IfGate {
                compare_type: CompareType::Gt,
                compare_to: compare_to_str.parse::<i128>().expect(""),
            }),
            _ => None,
        };
        Instruction {
            instruction_type,
            operand,
            if_gate,
        }
    }

    // fn execute(&self, acc: isize) -> isize {
    //     // println!("{:?}", self);
    //     if let Some(IfGate {
    //         compare_type,
    //         compare_to,
    //     }) = self.if_gate.clone()
    //     {
    //         match compare_type {
    //             CompareType::Lt => {
    //                 if acc >= compare_to {
    //                     return acc;
    //                 }
    //             }
    //             CompareType::Gt => {
    //                 if acc <= compare_to {
    //                     return acc;
    //                 }
    //             }
    //         }
    //     }
    //     match self.instruction_type {
    //         InstructionType::AccPlus => acc + self.operand,
    //         InstructionType::MinusAcc => self.operand - acc,
    //     }
    // }

    fn execute_reverse(&self, current: IntervalSet) -> IntervalSet {
        let mut return_set = IntervalSet::new();
        for interval in current.intervals {
            let inverse = match self.instruction_type {
                InstructionType::AccPlus => interval.add_to(self.operand),
                InstructionType::MinusAcc => interval.subtract_from(self.operand),
            };
            match self.if_gate {
                Some(IfGate {
                    compare_type: CompareType::Lt,
                    compare_to,
                }) => {
                    if let Some(clipped) = inverse.clip_upper(compare_to - 1) {
                        return_set.push(clipped);
                    };
                    if let Some(clipped) = interval.clip_lower(compare_to) {
                        return_set.push(clipped);
                    }
                }
                Some(IfGate {
                    compare_type: CompareType::Gt,
                    compare_to,
                }) => {
                    if let Some(clipped) = inverse.clip_lower(compare_to + 1) {
                        return_set.push(clipped);
                    };
                    if let Some(clipped) = interval.clip_upper(compare_to) {
                        return_set.push(clipped);
                    }
                }
                None => {
                    return_set.push(inverse);
                }
            }
        }
        return_set.normalize();
        return_set
    }
}

pub fn calc_result<'a>(contents: &'a str) -> Result<u128, String> {
    let mut instructions = contents
        .lines()
        .map(Instruction::build)
        .collect::<Vec<Instruction>>();

    instructions.reverse();
    let mut initial = IntervalSet::new();
    initial.push(Interval::new(2026, 2026).expect(""));

    let mut result = instructions.iter().fold(initial, |acc, instruction| {
        let current_results = instruction.execute_reverse(acc);
        current_results
    });
    println!("Number of intervals = {}", result.intervals.len());
    Ok(result.value_count())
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
        assert_eq!(40, calc_result(contents).expect(""));
    }
}
