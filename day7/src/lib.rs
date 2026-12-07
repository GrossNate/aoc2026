use recursive::recursive;
use std::collections::HashMap;

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub struct Coordinates(isize, isize);

type Label = String;

#[derive(Debug)]
enum Position {
    Absolute(Coordinates),
    Between(Label, Label),
    Relative {
        reference: Label,
        delta: Coordinates,
    },
}

type Location = (Label, Position);

#[derive(Debug)]
struct QuMap {
    qu_map: HashMap<Label, Position>,
}

impl QuMap {
    #[recursive]
    fn get_absolute_position(&self, label: &Label) -> Coordinates {
        match self.qu_map.get(label) {
            Some(Position::Absolute(coords)) => *coords,
            Some(Position::Between(label0, label1)) => {
                let a = self.get_absolute_position(label0);
                let b = self.get_absolute_position(label1);
                Coordinates((a.0 + b.0) / 2, (a.1 + b.1) / 2)
            }
            Some(Position::Relative { reference, delta }) => {
                let ref_coords = self.get_absolute_position(reference);
                Coordinates(ref_coords.0 + delta.0, ref_coords.1 + delta.1)
            }
            None => Coordinates(0, 0),
        }
    }
}

fn parse_coordinates(text: &str) -> Result<Coordinates, String> {
    let (x, y) = text.split_once(',').ok_or("")?;
    Ok(Coordinates(x.parse().expect(""), y.parse().expect("")))
}

fn parse_line(line: &str) -> Result<Location, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let (label, position) = match words.as_slice() {
        &[label, "is", "at", coords] => (label, Position::Absolute(parse_coordinates(coords)?)),
        &[label, "is", "between", label0, "and", label1] => (
            label,
            Position::Between(label0.to_owned(), label1.to_owned()),
        ),
        &[label, "is", delta, "from", label0] => (
            label,
            Position::Relative {
                reference: label0.to_owned(),
                delta: parse_coordinates(delta)?,
            },
        ),
        _ => return Err(format!("")),
    };

    Ok((label.to_owned(), position))
}

pub fn calc_result<'a>(contents: &'a str) -> Result<Coordinates, String> {
    let positions = contents
        .lines()
        .map(parse_line)
        .collect::<Result<HashMap<_, _>, _>>()?;

    let qu_map = QuMap { qu_map: positions };

    Ok(qu_map.get_absolute_position(&"SHOVEL".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t1() {
        let contents = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(Coordinates(10185, 13797), calc_result(contents).expect(""));
    }
}
