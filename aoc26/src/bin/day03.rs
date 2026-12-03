use std::fmt::Display;
aoc_rust::solution!(2026, 3);

fn part_one(input: &str) -> Option<impl Display> {
    let trees: Vec<Vec<isize>> = input
        .trim()
        .split('\n')
        .map(|x| {
            let tree_row: Vec<isize> = x
                .chars()
                .map(|x| match x {
                    '#' => 1,
                    _ => 0,
                })
                .collect();
            tree_row
        })
        .collect();

    //println!("{:?}", trees);

    let mut square_count = 0;

    let trees_width = trees[0].len();
    let trees_height = trees.len();

    for x in 0..(trees_width - 1) {
        for y in 0..(trees_height - 1) {
            if trees[x][y] == 0 {
                continue;
            }
            for i in (x + 1)..(trees_width - 1) {
                if trees[i][y] == 0 {
                    continue;
                }
                let size = i - x;
                if size + y > trees_height {
                    continue;
                }

                if trees[x][y + size] == 1 && trees[x + size][y + size] == 1 {
                    square_count += 1;
                }
            }
        }
    }

    Some(square_count)
}

fn part_two(input: &str) -> Option<impl Display> {
    let trees: Vec<Vec<isize>> = input
        .trim()
        .split('\n')
        .map(|x| {
            let tree_row: Vec<isize> = x
                .chars()
                .map(|x| match x {
                    '#' => 1,
                    _ => 0,
                })
                .collect();
            tree_row
        })
        .collect();

    //println!("{:?}", trees);

    let mut square_count = 0;

    let trees_width = trees[0].len();
    let trees_height = trees.len();

    for x in 0..(trees_width - 1) {
        for y in 0..(trees_height - 1) {
            if trees[x][y] == 0 {
                continue;
            }
            for i in (x + 1)..(trees_width - 1) {
                for j in y..(trees_height - 1) {
                    if trees[i][j] == 0 {
                        continue;
                    }
                    let dx = i - x;
                    let dy = j - y;

                    if (x - dy) > trees_width || (j + dx) > trees_height {
                        continue;
                    }

                    if trees[x - dy][y + dx] == 1 && trees[i - dy][j + dx] == 1 {
                        square_count += 1;
                    }
                }
            }
        }
    }

    Some(square_count)
}
