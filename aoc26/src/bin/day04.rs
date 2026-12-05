use std::fmt::Display;
aoc_rust::solution!(2026, 4);

fn part_one(input: &str) -> Option<impl Display> {
    Some(
        input
            .trim()
            .split('\n')
            .map(|x| ineff_min_count(x.trim()))
            .fold(0, |acc, x| acc + x),
    )
}

fn ineff_min_count(barcode: &str) -> usize {
    let code_vec: Vec<char> = barcode.chars().collect();
    let mut smallest_i: usize = code_vec.len();

    'outer: for i in 1..code_vec.len() {
        // println!("Testing Code of length {}", i);
        if i == code_vec.len() {
            smallest_i = i;
            break;
        }
        for j in 0..i {
            let mut h = j;
            let mut guess = '?';
            while h < code_vec.len() {
                //println!(
                //    "Testing: {} against {} with guess {} for a i of {}",
                //    code_vec[j], code_vec[h], guess, i
                //);
                //println!("Guess is: {}", guess);
                if code_vec[h] == code_vec[j]
                    || (code_vec[h] == '?' && code_vec[j] == guess)
                    || (code_vec[j] == '?' && code_vec[h] == guess)
                {
                    h += i;
                    continue;
                }
                if code_vec[h] != code_vec[j] && (code_vec[h] != '?' && code_vec[j] != '?') {
                    continue 'outer;
                }
                if code_vec[h] == '?' && code_vec[j] != code_vec[h] && guess == '?' {
                    guess = code_vec[j];
                    h += i;
                    continue;
                }
                if code_vec[j] == '?' && code_vec[j] != code_vec[h] && guess == '?' {
                    guess = code_vec[h];
                    h += i;
                    continue;
                }
                continue 'outer;
            }
        }
        smallest_i = i;
        break;
    }
    //println!("Smallest is: {} for input: {:?}", smallest_i, code_vec);
    smallest_i
}

fn _min_inst_count(barcode: &str) -> usize {
    let max_size = barcode.len();
    let mut min_instrs: Vec<char> = Vec::with_capacity(max_size);
    let mut max_instrs: Vec<char> = Vec::with_capacity(max_size);

    let mut min_idx = 0;
    let mut max_idx = 0;
    let mut last_idx = 0;

    for color in barcode.chars() {
        println!(
            "Current Min-Instr: {:?} \n Current Max-Instr: {:?} \n Color : {} \n Indecies Min: {} Max: {}",
            min_instrs, max_instrs, color, min_idx, max_idx
        );
        if min_instrs.is_empty() {
            min_instrs.push(color);
            max_instrs.push(color);
            continue;
        }

        if min_idx >= min_instrs.len() {
            last_idx = min_idx;
            min_idx = 0
        };

        let min_instr = min_instrs[min_idx];

        max_idx += 1;

        if min_instr == '?' {
            min_instrs[min_idx] = color;
            max_instrs.push(color);
            last_idx = min_idx;
            min_idx += 1;
            continue;
        }
        if color != min_instr && color != '?' {
            println!("Color {} is not {} at idx {}", color, min_instr, min_idx);
            let set_new_pos = false;

            let mut i = min_idx + 1;
            let mut all_equal = true;
            while i < min_instrs.len() + 1 {
                println!(
                    "Checkin {} and {} at idx {}, last {}",
                    color,
                    max_instrs[i - 1],
                    i - 1,
                    last_idx,
                );
                if max_instrs[i - 1] == '?' && min_instrs[i - 1] != color {
                    all_equal = false;
                }
                i += last_idx + 1;
            }

            let mut all_equal_again = true;
            if !all_equal {
                min_instrs = max_instrs.clone();
                let mut i_i = min_idx + 1;
                while i_i < min_instrs.len() + 1 {
                    if min_instrs[i_i - 1] == '?' {
                        println!(
                            "Replace {} with {} at idx {}",
                            min_instrs[i_i - 1],
                            color,
                            i_i - 1
                        );

                        min_instrs[i_i - 1] = color;
                    }
                    if min_instrs[i_i - 1] != color {
                        println!(
                            "Color {} is not {} at idx {} in {:?}",
                            color,
                            min_instrs[i_i - 1],
                            i_i - 1,
                            min_instrs
                        );
                        all_equal_again = false;
                        break;
                    }
                    i_i += last_idx + 1;
                }
            } else {
                min_instrs.push(color);
                max_instrs.push(color);
                last_idx = min_idx;
                min_idx = if set_new_pos { max_idx } else { 0 };
                continue;
            }
            if !all_equal_again {
                min_instrs = max_instrs.clone();
                min_instrs.push(color);
                max_instrs.push(color);
                continue;
            }
            max_instrs.push(color);
            last_idx = min_idx;
            min_idx = if set_new_pos { max_idx } else { 0 };
            continue;
        }

        max_instrs.push(color);
        last_idx = min_idx;
        min_idx += 1;
    }
    println!("Final Min instructions: {:?}", min_instrs);
    return min_instrs.len();
}

fn part_two(input: &str) -> Option<impl Display> {
    let trimmed = remove_whitespace(input);
    Some(ineff_min_count(trimmed.as_str()))
}

fn remove_whitespace(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}
