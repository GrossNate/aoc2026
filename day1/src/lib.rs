use std::{collections::HashMap, num::ParseIntError};

pub fn calc_result<'a>(contents: &'a str) -> Result<i64, ParseIntError> {
    let counter = IdCounter::new(contents);
    let mut counter_vec: Vec<_> = counter.ids.into_iter().collect();
    counter_vec.sort_by_key(|k| -(k.1));
    for (key, value) in &counter_vec {
        println!("{key}: {value}");
    }
    Ok(counter_vec[0].0.parse::<i64>()?
        * counter_vec[1].0.parse::<i64>()?
        * counter_vec[2].0.parse::<i64>()?)
}

struct IdCounter {
    ids: HashMap<String, i64>,
}

impl IdCounter {
    fn new<'a>(contents: &'a str) -> IdCounter {
        let mut ids = HashMap::new();
        for line in contents.lines() {
            ids.entry(String::from(line.trim()))
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
        IdCounter { ids }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_counter_works() {
        let contents = "\
        69
        42
        69
        69";
        let funny_counter = IdCounter::new(contents);
        assert_eq!(&3, funny_counter.ids.get("69").expect(""));
    }
}
