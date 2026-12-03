use std::{collections::HashMap, num::ParseIntError};

struct StepCounter {
    color_to_numbers: HashMap<char, i32>,
    current: char,
    step_count: i32,
}

impl StepCounter {
    fn new() -> StepCounter {
        let mut color_to_numbers = HashMap::new();
        color_to_numbers.insert('r', 0);
        color_to_numbers.insert('o', 1);
        color_to_numbers.insert('y', 2);
        color_to_numbers.insert('g', 3);
        color_to_numbers.insert('b', 4);
        color_to_numbers.insert('v', 5);
        StepCounter {
            color_to_numbers,
            current: 'r',
            step_count: 0,
        }
    }

    fn move_robot(&mut self, next_color: char) {
        let current_index = self.color_to_numbers.get(&self.current).unwrap();
        let next_index = self.color_to_numbers.get(&next_color).unwrap();
        let steps = if next_index > current_index {
            next_index - current_index
        } else {
            6 - current_index + next_index
        };
        println!(
            "cumm steps: {} current_color: {} next_color: {} num_steps: {}",
            self.step_count, self.current, next_color, steps
        );
        self.step_count += steps;
        self.current = next_color;
    }
}

pub fn calc_result<'a>(contents: &'a str) -> Result<i32, ParseIntError> {
    let mut step_counter = StepCounter::new();
    // Part 2
    let mut colors: Vec<char> = contents.trim().chars().collect();
    colors.sort_by(|a, b| {
        let ap = match a {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => 0,
        };
        let bp = match b {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => 0,
        };
        ap.cmp(&bp)
    });

    for color in colors {
        step_counter.move_robot(color);
    }
    Ok(step_counter.step_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rybryb_works() {
        let contents = "\
        rybryb";
        assert_eq!(32, calc_result(contents).expect(""));
    }
    #[test]
    fn vrvbvg_works() {
        let contents = "\
        vrvbvg";
        assert_eq!(33, calc_result(contents).expect(""));
    }
    #[test]
    fn groovyyoyo_works() {
        let contents = "\
        groovyyoyo";
        assert_eq!(55, calc_result(contents).expect(""));
    }
    #[test]
    fn roygbvroygbvroygbv_works() {
        let contents = "\
        roygbvroygbvroygbv";
        assert_eq!(103, calc_result(contents).expect(""));
    }
}
