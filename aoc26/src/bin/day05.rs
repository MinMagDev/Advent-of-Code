use std::fmt::Display;
aoc_rust::solution!(2026, 5);

#[derive(Debug, Copy, Clone)]
enum Operation {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn part_one(input: &str) -> Option<impl Display> {
    let ops = get_operations(input);
    println!("These are the ops: {:?}", ops);

    let steps = 3;
    let mut nums: Vec<u64> = Vec::from([0]);

    for i in 0..steps {
        let mut new_nums: Vec<u64> = Vec::new();
        for op in &ops {
            for &num in &nums {
                //println!("Doing {:?} on {}", op, num);
                let new_num = do_op(*op, num);
                if nums.contains(&new_num) || new_nums.contains(&new_num) {
                    continue;
                }

                new_nums.push(new_num);
            }
        }
        println!("After {} Operation(s): {:?} ", i, &new_nums);
        nums.append(&mut new_nums);
    }
    nums.sort();
    println!("Possible numbers: {:?}", nums);
    let sum: u64 = nums.iter().sum();
    Some(sum)
}

fn get_operations(input: &str) -> Vec<Operation> {
    let ops_chars: Vec<Vec<char>> = input
        .split(" ")
        .map(|x| x.trim().chars().collect())
        .collect();
    let mut ops: Vec<Operation> = Vec::new();

    for op in ops_chars {
        //Case 1 [A] (exactly 3 chars)
        if op.len() == 3 {
            ops.push(Operation::Number(to_num(op[1])));
            continue;
        }

        //Case 2 [*A]
        if op[1] == '*' {
            ops.push(Operation::Multiply(to_num(op[2])));
            continue;
        }

        //Case 3 [/A]
        if op[1] == '/' {
            ops.push(Operation::Divide(to_num(op[2])));
            continue;
        }

        //Case 4 [A->B]
        if op.len() == 6 && op[2] == '-' {
            ops.push(Operation::Replace(to_num(op[1]), to_num(op[4])));
            continue;
        }

        if op[1] == 'o' {
            ops.push(Operation::Octal);
            continue;
        }

        ops.push(Operation::Backspace);
    }
    ops
}

fn to_num(c: char) -> u64 {
    match c.to_digit(10) {
        Some(n) => n as u64,
        None => 0,
    }
}

fn do_op(op: Operation, num: u64) -> u64 {
    match op {
        Operation::Number(n) => {
            if num == 0 {
                n
            } else {
                let mut str_n = num.to_string();
                str_n.push_str(n.to_string().as_str());
                let final_n = str_n.parse().unwrap();
                if final_n < 10000 { final_n } else { num }
            }
        }
        Operation::Multiply(n) => {
            let final_n = num * n;
            if final_n < 10000 { final_n } else { num }
        }
        Operation::Divide(n) => {
            let final_n = num / n;
            if final_n < 10000 { final_n } else { num }
        }
        Operation::Replace(n, m) => num
            .to_string()
            .replace(n.to_string().as_str(), m.to_string().as_str())
            .parse()
            .unwrap(),
        Operation::Octal => {
            let final_n: u64 = format!("{:o}", num).parse().unwrap();
            if final_n < 10000 { final_n } else { num }
        }
        Operation::Backspace => {
            if num < 10 {
                0
            } else {
                let mut str_n = num.to_string();
                str_n.pop();
                str_n.parse().unwrap()
            }
        }
    }
}

//18 seconds (so a bit more than it should be)
fn part_two(input: &str) -> Option<impl Display> {
    let ops = get_operations(input);
    println!("These are the ops: {:?}", ops);

    let mut nums: Vec<u64> = Vec::from([0]);

    'ops: loop {
        let mut new_nums: Vec<u64> = Vec::new();
        for op in &ops {
            for &num in &nums {
                //println!("Doing {:?} on {}", op, num);
                let new_num = do_op(*op, num);
                if nums.contains(&new_num) || new_nums.contains(&new_num) {
                    continue;
                }

                new_nums.push(new_num);
            }
        }
        //println!("This rotation new Operation(s): {:?} ", &new_nums);
        if new_nums.len() == 0 {
            break 'ops;
        }
        nums.append(&mut new_nums);
    }
    nums.sort();
    //println!("Possible numbers: {:?}", nums);
    let sum: u64 = nums.iter().sum();
    Some(sum)
}
