#![cfg(test)]
use crate::utils::get_input_string;
use ndarray::Array2;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

type LightId = usize;

#[derive(Debug)]
struct Light {
    id: LightId,
    outgoing: Vec<Weak<RefCell<Light>>>,
}

impl Light {
    pub fn new(id: LightId) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            id,
            outgoing: Vec::new(),
        }))
    }
}

fn parse_connections(input: &str) -> Vec<Rc<RefCell<Light>>> {
    let mut light_map: HashMap<usize, Rc<RefCell<Light>>> = HashMap::new();
    let lights = input.split('\n');
    for light in lights {
        let mut parsed = light.split('-');
        let current_light_id: LightId = parsed.next().unwrap().parse().unwrap();
        let current_light = match light_map.get(&current_light_id) {
            Some(light) => light.clone(),
            None => {
                let light = Light::new(current_light_id);
                light_map.insert(current_light_id, light.clone());
                light
            }
        };

        let connections = parsed.next().unwrap().split(',');
        for connection in connections {
            let connection_id: LightId = connection.parse().unwrap();
            let connection = match light_map.get(&connection_id) {
                Some(light) => light.clone(),
                None => {
                    let light = Light::new(connection_id);
                    light_map.insert(connection_id, light.clone());
                    light
                }
            };
            let current_connections = current_light.borrow().outgoing.clone();
            let weak_connection = Rc::downgrade(&connection);
            if !current_connections
                .iter()
                .any(|this| weak_connection.ptr_eq(this))
            {
                current_light.borrow_mut().outgoing.push(weak_connection);
            }

            let current_connections = connection.borrow().outgoing.clone();
            let weak_self = Rc::downgrade(&current_light);
            if !current_connections
                .iter()
                .any(|this| weak_self.ptr_eq(this))
            {
                connection.borrow_mut().outgoing.push(weak_self);
            }
        }
    }
    light_map.into_values().collect()
}

fn follow_edge(
    start_corner: Rc<RefCell<Light>>,
    mut edge_current: Rc<RefCell<Light>>,
    corners: &[Rc<RefCell<Light>>],
) -> Vec<Rc<RefCell<Light>>> {
    let mut output = vec![start_corner];
    while !corners.iter().any(|this| Rc::ptr_eq(this, &edge_current)) {
        let next = edge_current
            .borrow()
            .outgoing
            .iter()
            .find(|this| {
                let this = this.upgrade().unwrap();
                Rc::weak_count(&this) < 4 && !output.iter().any(|other| Rc::ptr_eq(&this, other))
            })
            .unwrap()
            .upgrade()
            .unwrap();
        output.push(edge_current);
        edge_current = next;
    }
    output.push(edge_current);

    output
}

fn create_full_map(mut connections: Vec<Rc<RefCell<Light>>>) -> Array2<usize> {
    let corners: Vec<Rc<RefCell<Light>>> = connections
        .iter()
        .filter(|x| Rc::weak_count(x) == 2)
        .cloned()
        .collect();
    let lower_left = corners.first().unwrap();

    let x_start = lower_left.borrow().outgoing[0].upgrade().unwrap();
    let x_edge = follow_edge(lower_left.clone(), x_start, &corners);

    let y_start = lower_left.borrow().outgoing[1].upgrade().unwrap();
    let y_edge = follow_edge(lower_left.clone(), y_start, &corners);
    assert_eq!(x_edge.len(), y_edge.len());

    let mut output_map = Array2::zeros((x_edge.len(), y_edge.len()));

    let mut current_edge = x_edge;
    let mut y_index = 0;
    while !connections.is_empty() {
        connections.retain(|this| !current_edge.iter().any(|other| Rc::ptr_eq(this, other)));
        let mut next_edge = Vec::new();
        for (x_index, light) in current_edge.iter().enumerate() {
            // println!("current_edge: {:?}", current_edge);
            // println!("next_edge: {:?}", next_edge);
            output_map[[x_index, y_index]] = light.borrow().id;
            let y_options = &light.borrow().outgoing;
            if let Some(next) = y_options.iter().find(|this| {
                connections
                    .iter()
                    .any(|other| this.ptr_eq(&Rc::downgrade(other)))
            }) {
                next_edge.push(next.upgrade().unwrap());
            }
        }
        current_edge = next_edge;
        y_index += 1;
    }

    output_map
}

fn elementwise_subtraction(vec_a: &[isize], vec_b: &[isize]) -> Vec<isize> {
    vec_a.iter().zip(vec_b).map(|(a, b)| a - b).collect()
}

fn get_basis(map: &Array2<usize>) -> [Vec<isize>; 2] {
    let [x, y] = find_id(map, 1);
    let coord_1_measured = [x, y];

    let [x, y] = find_id(map, 2);
    let coord_2_measured = [x, y];

    let [x, y] = find_id(map, 3);
    let coord_3_measured = [x, y];

    let measured_1_to_2 = elementwise_subtraction(&coord_2_measured, &coord_1_measured);
    let measured_1_to_3 = elementwise_subtraction(&coord_3_measured, &coord_1_measured);
    [measured_1_to_2, measured_1_to_3]
}

fn find_id(map: &Array2<usize>, id: usize) -> [isize; 2] {
    map.indexed_iter()
        .find_map(|((x, y), this)| {
            if *this == id {
                Some([x as isize, y as isize])
            } else {
                None
            }
        })
        .unwrap()
}

fn find_absolute_location(
    coord_1: [isize; 2],
    coord_2: [isize; 2],
    coord_3: [isize; 2],
    map: Array2<usize>,
    id: usize,
) -> [isize; 2] {
    let vec_1_to_2 = elementwise_subtraction(&coord_2, &coord_1);
    let vec_1_to_3 = elementwise_subtraction(&coord_3, &coord_1);

    let [m_1_to_2, m_1_to_3] = get_basis(&map);
    let mut transformation = None;

    for b in [-1, 0, 1] {
        for d in [-1, 0, 1] {
            if b == 0 && d == 0 {
                continue;
            }
            let a_1 = (vec_1_to_2[0] - m_1_to_2[1] * b).checked_div(m_1_to_2[0]);
            let a_2 = (vec_1_to_3[0] - m_1_to_3[1] * b).checked_div(m_1_to_3[0]);

            let c_1 = (vec_1_to_2[1] - m_1_to_2[1] * d).checked_div(m_1_to_2[0]);
            let c_2 = (vec_1_to_3[1] - m_1_to_3[1] * d).checked_div(m_1_to_3[0]);
            let system = [a_1, a_2, c_1, c_2];
            if system.iter().all(|x| x.is_some()) && a_1 == a_2 && c_1 == c_2 {
                let temp = [a_1.unwrap(), b, c_1.unwrap(), d];
                transformation = Some(temp);
            }
        }
    }
    println!("{:?}", transformation);
    let transformation = transformation.unwrap_or_else(|| {
        let mut transformation = None;
        for a in [-1, 0, 1] {
            for c in [-1, 0, 1] {
                if a == 0 && c == 0 {
                    continue;
                }
                let b_1 = (vec_1_to_2[0] - m_1_to_2[0] * a).checked_div(m_1_to_2[1]);
                let b_2 = (vec_1_to_3[0] - m_1_to_3[0] * a).checked_div(m_1_to_3[1]);

                let d_1 = (vec_1_to_2[1] - m_1_to_2[0] * c).checked_div(m_1_to_2[1]);
                let d_2 = (vec_1_to_3[1] - m_1_to_3[0] * c).checked_div(m_1_to_3[1]);
                let system = [b_1, b_2, d_1, d_2];
                if system.iter().all(|x| x.is_some()) && b_1 == b_2 && d_1 == d_2 {
                    let temp = [a, b_1.unwrap(), c, d_1.unwrap()];
                    transformation = Some(temp);
                }
            }
        }
        transformation.unwrap()
    });
    let m_1 = find_id(&map, 1);
    let m_7 = find_id(&map, id);
    let m_1_to_7 = elementwise_subtraction(&m_1, &m_7);
    let mut x = transformation[0] * m_1_to_7[0] + transformation[1] * m_1_to_7[1];
    let mut y = transformation[2] * m_1_to_7[0] + transformation[3] * m_1_to_7[1];
    x = -x;
    y = -y;

    x += coord_1[0];
    y += coord_1[1];

    [x, y]
}

#[test]
fn test_example() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let connections = parse_connections(input);
    let map = create_full_map(connections);
    println!("{:?}", map);
    let center_index = map.shape()[0] / 2;
    assert_eq!(map[[center_index, center_index]], 6);

    let coord_1 = [11, 20];
    let coord_2 = [10, 22];
    let coord_3 = [12, 20];
    let [x, y] = find_absolute_location(coord_1, coord_2, coord_3, map, 7);

    assert_eq!(x, 12);
    assert_eq!(y, 22);
}

#[test]
fn task() {
    let input = get_input_string("obscured_airfield.txt");
    let connections = parse_connections(&input);
    let map = create_full_map(connections);
    println!("{:?}", map);
    let center_index = map.shape()[0] / 2;
    assert_eq!(map[[center_index, center_index]], 499);

    let coord_1 = [47, 30];
    let coord_2 = [29, 59];
    let coord_3 = [56, 35];
    let [x, y] = find_absolute_location(coord_1, coord_2, coord_3, map, 2026);

    assert_eq!(x, 45);
    assert_eq!(y, 55);
}
