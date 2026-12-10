#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub enum Square {
    Obs, // #
    DT,  // .
    VT,  // |
    HT,  // -
    ULC, // F
    URC, // 7
    LLC, // L
    LRC, // J
}

#[derive(Clone, Copy)]
enum Edge {
    Yes,
    Maybe,
    No,
}

pub struct Mainboard {
    pub layout: Vec<Vec<Square>>,
    width: usize,
    height: usize,
    pub square_count: usize,
}

impl Mainboard {
    pub fn build(contents: &str) -> Mainboard {
        let mut layout = Vec::new();
        for line in contents.lines() {
            layout.push(
                line.trim()
                    .chars()
                    .map(|x| match x {
                        '#' => Square::Obs,
                        '.' => Square::DT,
                        '|' => Square::VT,
                        '-' => Square::HT,
                        'F' => Square::ULC,
                        '7' => Square::URC,
                        'L' => Square::LLC,
                        'J' => Square::LRC,
                        _ => Square::Obs,
                    })
                    .collect::<Vec<Square>>(),
            )
        }
        let width = layout[0].len();
        let height = layout.len();
        let square_count = width * height;
        Mainboard {
            layout,
            width,
            height,
            square_count,
        }
    }

    pub fn fill_in(&mut self) {
        let mut changed = true;
        while changed {
            changed = false;
            for (row_i, column) in self.layout.clone().iter().enumerate() {
                for (col_i, square) in column.iter().enumerate() {
                    if *square != Square::DT {
                        continue;
                    }
                    let mut udlr = [Edge::Maybe; 4];
                    // Look up
                    if row_i == 0 {
                        udlr[0] = Edge::No;
                    } else {
                        if matches!(
                            self.layout[row_i - 1][col_i],
                            Square::Obs | Square::HT | Square::LLC | Square::LRC
                        ) {
                            udlr[0] = Edge::No;
                        } else if matches!(
                            self.layout[row_i - 1][col_i],
                            Square::VT | Square::ULC | Square::URC
                        ) {
                            udlr[0] = Edge::Yes;
                        }
                    }
                    // Look down
                    if row_i >= self.height - 1 {
                        udlr[1] = Edge::No;
                    } else {
                        if matches!(
                            self.layout[row_i + 1][col_i],
                            Square::Obs | Square::HT | Square::ULC | Square::URC
                        ) {
                            udlr[1] = Edge::No;
                        } else if matches!(
                            self.layout[row_i + 1][col_i],
                            Square::VT | Square::LLC | Square::LRC
                        ) {
                            udlr[1] = Edge::Yes;
                        }
                    }
                    // Look left
                    if col_i == 0 {
                        udlr[2] = Edge::No;
                    } else {
                        if matches!(
                            self.layout[row_i][col_i - 1],
                            Square::Obs | Square::VT | Square::URC | Square::LRC
                        ) {
                            udlr[2] = Edge::No;
                        } else if self.layout[row_i][col_i - 1] == Square::DT {
                            udlr[2] = Edge::Maybe
                        } else {
                            udlr[2] = Edge::Yes
                        }
                    }
                    // Look right
                    if col_i >= self.width - 1 {
                        udlr[3] = Edge::No;
                    } else {
                        udlr[3] = match self.layout[row_i][col_i + 1] {
                            Square::Obs => Edge::No,
                            Square::VT => Edge::No,
                            Square::ULC => Edge::No,
                            Square::LLC => Edge::No,
                            Square::DT => Edge::Maybe,
                            _ => Edge::Yes,
                        }
                    }

                    // Fill in trace
                    self.layout[row_i][col_i] = match udlr {
                        [Edge::Yes, Edge::Yes, _, _] => {
                            changed = true;
                            Square::VT
                        }
                        [_, _, Edge::No, Edge::No] => {
                            changed = true;
                            Square::VT
                        }
                        [_, _, Edge::Yes, Edge::Yes] => {
                            changed = true;
                            Square::HT
                        }
                        [Edge::No, Edge::No, _, _] => {
                            changed = true;
                            Square::HT
                        }
                        [Edge::Yes, _, Edge::Yes, _] => {
                            changed = true;
                            Square::LRC
                        }
                        [_, Edge::No, _, Edge::No] => {
                            changed = true;
                            Square::LRC
                        }
                        [Edge::Yes, _, _, Edge::Yes] => {
                            changed = true;
                            Square::LLC
                        }
                        [_, Edge::No, Edge::No, _] => {
                            changed = true;
                            Square::LLC
                        }
                        [_, Edge::Yes, Edge::Yes, _] => {
                            changed = true;
                            Square::URC
                        }
                        [Edge::No, _, _, Edge::No] => {
                            changed = true;
                            Square::URC
                        }
                        [_, Edge::Yes, _, Edge::Yes] => {
                            changed = true;
                            Square::ULC
                        }
                        [Edge::No, _, Edge::No, _] => {
                            changed = true;
                            Square::ULC
                        }
                        _ => Square::DT,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_parse() {
        let contents = "\
...#..
......
F...F.
L..7..
......
...#..";
        let mut parsed_board = Mainboard::build(contents);
        parsed_board.fill_in();
        let check_contents = "\
        F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
        let parsed_check = Mainboard::build(check_contents);
        assert_eq!(Square::Obs, parsed_board.layout[0][3]);
        assert_eq!(Square::ULC, parsed_board.layout[2][0]);
        assert_eq!(6, parsed_board.width);
        assert_eq!(6, parsed_board.height);
        assert_eq!(parsed_check.layout, parsed_board.layout);
    }
}
