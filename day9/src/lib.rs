use crate::circuit_builder::*;

pub mod circuit_builder;

fn map_trace_time(square: &Square) -> usize {
    match square {
        Square::VT => 2,
        Square::HT => 3,
        Square::ULC => 5,
        Square::URC => 7,
        Square::LLC => 11,
        Square::LRC => 13,
        _ => 0,
    }
}

fn get_print_time(board: Mainboard) -> usize {
    board
        .layout
        .iter()
        .enumerate()
        .fold(0, |acc, (row_i, column)| {
            acc + column.iter().enumerate().fold(0, |acc, (col_i, square)| {
                acc + map_trace_time(square) * (1 + row_i + col_i * 1000)
            })
        })
}

pub fn calc_result<'a>(contents: &'a str) -> Result<usize, String> {
    let mut board = circuit_builder::Mainboard::build(contents);
    board.fill_in();
    Ok(get_print_time(board))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_example() {
        let input = "\
        F-7
|#|
L-J";
        assert_eq!(50104, calc_result(input).expect(""));
    }

    #[test]
    fn larger_example() {
        let input = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!(1853455, calc_result(input).expect(""));
    }
}
