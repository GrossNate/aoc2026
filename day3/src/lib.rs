use std::num::ParseIntError;

#[derive(Clone, Debug, PartialEq)]
enum ForestSquare {
    Tree,
    Empty,
}

impl From<char> for ForestSquare {
    fn from(square_char: char) -> Self {
        match square_char {
            '#' => ForestSquare::Tree,
            '.' => ForestSquare::Empty,
            _ => ForestSquare::Empty,
        }
    }
}

#[derive(Clone, Debug)]
struct Forest {
    grid: Vec<Vec<ForestSquare>>,
    max_x: usize,
    max_y: usize,
    original: String,
}

impl Forest {
    fn build<'a>(contents: &'a str) -> Forest {
        let mut grid: Vec<Vec<ForestSquare>> = Vec::new();
        for line in contents.lines() {
            grid.push(line.trim().chars().map(|x| ForestSquare::from(x)).collect());
        }
        let max_x = grid[0].len() - 1;
        let max_y = grid.len() - 1;
        Forest {
            grid,
            max_x,
            max_y,
            original: contents.into(),
        }
    }

    fn get_square(&self, x: usize, y: usize) -> ForestSquare {
        if x >= self.grid.len() {
            println!("GOING TO OVERSHOOT AT x={x} and y={y}")
        };
        if y >= self.grid[x].len() {
            println!("GOING TO OVERSHOOT AT y={y}")
        };
        self.grid[x][y].clone()
    }

    fn count_squares(&self, start_x: usize, start_y: usize) -> i32 {
        let mut square_count = 0;
        let max_possible_edge = (self.max_x - start_x).min(self.max_y - start_y);
        println!(
            "count_squares - start_x: {}, start_y: {}, max_edge: {}",
            start_x, start_y, max_possible_edge
        );
        for i in 1..=(max_possible_edge) {
            println!("check i={i}");
            if self.get_square(start_x + i, start_y) == ForestSquare::Tree
                && self.get_square(start_x, start_y + i) == ForestSquare::Tree
                && self.get_square(start_x + i, start_y + i) == ForestSquare::Tree
            {
                square_count += 1;
            }
        }
        square_count
    }
}

pub fn calc_result<'a>(contents: &'a str) -> Result<i32, ParseIntError> {
    let forest = Forest::build(contents);
    let mut total_squares = 0;
    println!("========================================");
    println!(
        "Original:\n{}\nmax_x: {}, max_y: {}",
        forest.original, forest.max_x, forest.max_y
    );
    for x in 0..forest.max_x {
        for y in 0..forest.max_y {
            println!("=====Round x={}, y={}=====", x, y);
            if forest.get_square(x, y) == ForestSquare::Tree {
                total_squares += forest.count_squares(x, y);
            }
        }
    }

    Ok(total_squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1_1() {
        let contents = "\
        #...#
.....
.....
.....
#...#";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn test_1_2() {
        let contents = "\
        .#..#
.....
.....
.#..#
.....";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn test_1_3() {
        let contents = "\
        .....
.....
.##..
.##..
.....";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn test_1_4() {
        let contents = "\
        #.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn test_2() {
        let contents = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(2, calc_result(contents).expect(""));
    }

    #[test]
    fn test_5() {
        let contents = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(5, calc_result(contents).expect(""));
    }

    #[test]
    fn test_30() {
        let contents = "#####
#####
#####
#####
#####";
        assert_eq!(30, calc_result(contents).expect(""));
    }
}
