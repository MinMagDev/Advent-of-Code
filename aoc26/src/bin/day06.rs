use std::{collections::HashSet, fmt::Display};

use aoc26::matrix::Matrix;
aoc_rust::solution!(2026, 6);

struct EdgeInst {
    start: u64,
    ends: Vec<u64>,
}

#[derive(Clone, Copy)]
struct Position {
    x: u64,
    y: u64,
}
fn part_one(input: &str) -> Option<impl Display> {
    //Generate Adjacency Matrix nxn
    let adj_mat = generate_adj_matrix(input);

    //Find One Node with exactly two edges
    let corner_id = get_corner(&adj_mat);
    println!("Found one Corner: {}", corner_id);

    //Find all Nodes exactly n Steps away
    let candidate_nodes_1 = half_away(&adj_mat, corner_id);
    println!("All candidate nodes: {:?}", candidate_nodes_1);

    //Find in these nodes one with exactly two edges
    let new_corner_id = get_corner_from_ids(&adj_mat, &candidate_nodes_1);

    //Find all Nodes exactly n Steps away from Node 2
    let candidate_nodes_2 = half_away(&adj_mat, new_corner_id);
    println!("All candidate nodes 2: {:?}", candidate_nodes_1);

    //Single Node in the cut is the wanted one
    let mut answer = 0;
    for node in candidate_nodes_1 {
        if candidate_nodes_2.contains(&node) {
            answer = node;
            break;
        }
    }

    Some(answer)
}

fn part_two(input: &str) -> Option<impl Display> {
    let adj_mat = generate_adj_matrix(input);
    let corner = get_corner(&adj_mat);
    let max_id = find_max_id(&get_edges(input));

    println!("{}", max_id);

    let positions: Vec<Position> = vec![Position { x: 0, y: 0 }; max_id as usize];

    None::<u64>
}

fn generate_adj_matrix(input: &str) -> Matrix<u64> {
    let edges = get_edges(input);
    let max_nodes = find_max_id(&edges);
    println!("mn {}", max_nodes);

    let mut adj_mat = Matrix::<u64>::new(max_nodes + 1, max_nodes + 1, 0);
    for edge in edges {
        for end in &edge.ends {
            adj_mat.set(edge.start, *end, 1);
            adj_mat.set(*end, edge.start, 1);
        }
    }
    adj_mat
}

fn get_edges(input: &str) -> Vec<EdgeInst> {
    input
        .trim()
        .split('\n')
        .map(|x| {
            let connections: Vec<&str> = x.trim().split('-').collect();
            let start: u64 = connections[0].parse().unwrap();
            let ends: Vec<u64> = connections[1]
                .split(',')
                .map(|x| {
                    let num: u64 = x.parse().unwrap();
                    num
                })
                .collect();
            EdgeInst {
                start: start,
                ends: ends,
            }
        })
        .collect()
}

fn find_max_id(edges: &Vec<EdgeInst>) -> u64 {
    let mut max_id = 0;

    for edge in edges {
        if edge.start > max_id && edge.start != 2026 {
            max_id = edge.start;
        }
        for end in &edge.ends {
            if *end > max_id && *end != 2026 {
                max_id = *end
            }
        }
    }

    max_id
}

fn get_corner(adj_mat: &Matrix<u64>) -> u64 {
    let mut corner_id = 0;
    for i in 1..adj_mat.get_width() {
        let mut sum = 0;
        for j in 1..adj_mat.get_height() {
            sum += match adj_mat.get(i, j) {
                Some(n) => *n,
                None => 0,
            };
        }
        if sum == 2 {
            corner_id = i;
            break;
        }
    }
    corner_id
}

fn get_corner_from_ids(adj_mat: &Matrix<u64>, ids: &Vec<u64>) -> u64 {
    let mut corner_id = 0;
    for i in ids {
        let mut sum = 0;
        for j in 1..adj_mat.get_height() {
            sum += match adj_mat.get(*i, j) {
                Some(n) => *n,
                None => 0,
            };
        }
        if sum == 2 {
            corner_id = *i;
            break;
        }
    }
    corner_id
}

fn half_away(adj_mat: &Matrix<u64>, start: u64) -> Vec<u64> {
    let mut visited = HashSet::new();
    visited.insert(start);
    let mut current: Vec<u64> = Vec::from([start]);
    let mut old_amount = 0;
    loop {
        let mut new_ids: Vec<u64> = Vec::new();
        for node in &current {
            for j in 1..adj_mat.get_width() + 1 {
                if adj_mat.get(*node, j) != Some(&1) {
                    continue;
                }
                if visited.contains(&j) {
                    continue;
                }
                visited.insert(j);
                new_ids.push(j);
            }
        }
        if new_ids.len() < old_amount {
            break;
        }
        old_amount = new_ids.len();
        current = new_ids;
    }

    current
}
