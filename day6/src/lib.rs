use std::{
    collections::{HashMap, HashSet},
    num::ParseIntError,
};

#[derive(Debug)]
struct Tangle {
    lights: HashMap<usize, Light>,
}

impl Tangle {
    fn new() -> Tangle {
        Tangle {
            lights: HashMap::new(),
        }
    }

    fn set_light(&mut self, address: usize, connection_addresses: Vec<usize>) {
        self.lights
            .entry(address)
            .and_modify(|light| light.add_connections(connection_addresses.clone()))
            .or_insert({
                let mut new_light = Light::new();
                new_light.add_connections(connection_addresses);
                new_light
            });
    }

    fn remove_light(&mut self, address: &usize) {
        let connections_to_remove = self.lights.get(address).expect("").get_connections();
        for connection_to_remove in connections_to_remove {
            self.lights
                .get_mut(&connection_to_remove)
                .expect("")
                .remove_connection(address);
        }
        self.lights.remove(address);
    }
}

#[derive(Clone, Debug)]
struct Light {
    connections: HashSet<usize>,
    connection_count: usize,
}

impl Light {
    fn new() -> Light {
        Light {
            connections: HashSet::new(),
            connection_count: 0,
        }
    }

    fn get_connections(&self) -> Vec<usize> {
        self.connections.clone().into_iter().collect::<Vec<usize>>()
    }

    fn add_connections(&mut self, new_connections: Vec<usize>) {
        for address in new_connections {
            self.connections.insert(address);
        }
        self.connection_count = self.connections.len();
    }

    fn remove_connection(&mut self, address: &usize) {
        self.connections.remove(address);
        self.connection_count = self.connections.len();
    }
}

pub fn calc_result<'a>(contents: &'a str) -> Result<usize, ParseIntError> {
    let mut tangle = Tangle::new();

    for line in contents.lines() {
        let something: Vec<&str> = line.trim().split('-').collect();
        let root: usize = something[0].parse().expect("");
        let leaves = something[1]
            .split(',')
            .map(|i| -> usize { i.parse().expect("") });
        tangle.set_light(root, leaves.clone().collect());
        for leaf in leaves {
            tangle.set_light(leaf, {
                let mut vec_wrapper = Vec::new();
                vec_wrapper.push(root);
                vec_wrapper
            });
        }
    }
    while tangle.lights.len() > 1 {
        let lights_to_remove: Vec<usize> = tangle
            .lights
            .iter()
            .filter(|(_, light)| light.connection_count == 2 || light.connection_count == 3)
            .map(|(&address, _)| address)
            .collect();
        for address in lights_to_remove {
            tangle.remove_light(&address);
        }
    }
    let center_light: Vec<&usize> = tangle.lights.keys().collect();
    Ok(center_light[0].clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t1() {
        let contents = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(6, calc_result(contents).expect(""));
    }
}
