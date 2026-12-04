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
    max_x: i64,
    max_y: i64,
    original: String,
}

impl Forest {
    fn build<'a>(contents: &'a str) -> Forest {
        let mut grid: Vec<Vec<ForestSquare>> = Vec::new();
        for line in contents.lines() {
            grid.push(line.trim().chars().map(|x| ForestSquare::from(x)).collect());
        }
        let max_x = (grid[0].len() - 1) as i64;
        let max_y = (grid.len() - 1) as i64;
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

    fn count_squares(&self, start_x: i64, start_y: i64) -> i32 {
        let mut square_count = 0;
        let max_possible_edge = (self.max_x - start_x).min(self.max_y - start_y);
        println!(
            "count_squares - start_x: {}, start_y: {}, max_edge: {}",
            start_x, start_y, max_possible_edge
        );
        for size in 1..=(max_possible_edge) {
            println!("check i={size}");
            for i in 0..self.max_y {
                let b = (start_x + size, start_y + i);
                let c = (start_x + size - i, start_y + i + size);
                let d = (start_x - i, start_y + size);
                if b.0 >= 0
                    && b.1 >= 0
                    && c.0 >= 0
                    && c.1 >= 0
                    && d.0 >= 0
                    && d.1 >= 0
                    && b.0 <= self.max_x
                    && c.0 <= self.max_x
                    && d.0 <= self.max_x
                    && b.1 <= self.max_y
                    && c.1 <= self.max_y
                    && d.1 <= self.max_y
                    && b.0 - start_x == c.1 - b.1
                {
                    if self.get_square(b.0 as usize, b.1 as usize) == ForestSquare::Tree
                        && self.get_square(c.0 as usize, c.1 as usize) == ForestSquare::Tree
                        && self.get_square(d.0 as usize, d.1 as usize) == ForestSquare::Tree
                    {
                        println!(
                            "Square found! {},{} {},{} {},{} {},{}",
                            start_x, start_y, b.0, b.1, c.0, c.1, d.0, d.1
                        );
                        square_count += 1;
                    }
                }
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
            if forest.get_square(x as usize, y as usize) == ForestSquare::Tree {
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
    fn t1() {
        let contents = "\
#...#
.....
.....
.....
#...#
        ";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn t2() {
        let contents = "\
.#...
....#
.....
#....
...#. ";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn t3() {
        let contents = "\
..#..
.....
#...#
.....
..#..
";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn t4() {
        let contents = "\
....#..
.......
#......
.......
......#
.......
..#.... ";
        assert_eq!(1, calc_result(contents).expect(""));
    }

    #[test]
    fn t5() {
        let contents = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..# ";
        assert_eq!(6, calc_result(contents).expect(""));
    }

    #[test]
    fn t6() {
        let contents = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#.. ";
        assert_eq!(6, calc_result(contents).expect(""));
    }

    #[test]
    fn t7() {
        let contents = "\
#.###
.##.#
##.##
.#.#.
.##.# ";
        assert_eq!(5, calc_result(contents).expect(""));
    }

    #[test]
    fn t8() {
        let contents = "\
#######
#######
#######
#######
#######
#######
####### ";
        assert_eq!(196, calc_result(contents).expect(""));
    }
    //     #[test]
    //     fn test_1_1() {
    //         let contents = "\
    //         #...#
    // .....
    // .....
    // .....
    // #...#";
    //         assert_eq!(1, calc_result(contents).expect(""));
    //     }
    //
    //     #[test]
    //     fn test_1_2() {
    //         let contents = "\
    //         .#..#
    // .....
    // .....
    // .#..#
    // .....";
    //         assert_eq!(1, calc_result(contents).expect(""));
    //     }
    //
    //     #[test]
    //     fn test_1_3() {
    //         let contents = "\
    //         .....
    // .....
    // .##..
    // .##..
    // .....";
    //         assert_eq!(1, calc_result(contents).expect(""));
    //     }
    //
    //     #[test]
    //     fn test_1_4() {
    //         let contents = "\
    //         #.###
    // .##.#
    // ##.##
    // .#.#.
    // .##.#";
    //         assert_eq!(1, calc_result(contents).expect(""));
    //     }
    //
    //     #[test]
    //     fn test_2() {
    //         let contents = "\
    // #...#..
    // .......
    // ..#...#
    // .......
    // #...#..
    // .......
    // ..#...#";
    //         assert_eq!(2, calc_result(contents).expect(""));
    //     }
    //
    //     #[test]
    //     fn test_5() {
    //         let contents = "#.#.#
    // .....
    // #.#.#
    // .....
    // #.#.#";
    //         assert_eq!(5, calc_result(contents).expect(""));
    //     }
    //
    //     #[test]
    //     fn test_30() {
    //         let contents = "#####
    // #####
    // #####
    // #####
    // #####";
    //         assert_eq!(30, calc_result(contents).expect(""));
    //     }
}
