use std::fmt::Display;
aoc_rust::solution!(2026, 2);

fn part_one(input: &str) -> Option<impl Display> {
    let program_colors = input.trim().chars();
    let program: Vec<isize> = program_colors.map(|x| to_number(x)).collect();
    let steps = simulate(program);
    Some(steps)
}

fn part_two(input: &str) -> Option<impl Display> {
    let program_colors = input.trim().chars();
    let mut program: Vec<isize> = program_colors.map(|x| to_number(x)).collect();
    program.sort();
    program.reverse();
    let steps = simulate(program);
    Some(steps)
}

fn simulate(program: Vec<isize>) -> isize {
    let mut pos: isize = 0;
    let mut steps: isize = 0;
    for inst in program {
        if pos == inst {
            steps += 6;
        } else if pos > inst {
            steps += (6 - pos) + inst;
        } else if pos < inst {
            steps += inst - pos;
        }
        pos = inst
    }
    steps
}

fn to_number(color: char) -> isize {
    match color {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => -1,
    }
}
