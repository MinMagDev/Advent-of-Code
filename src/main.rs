use aoc26::day1::solve;
use aoc26::file_reader::file_to_string;

fn main() {
    let file_name = "day1.in".to_string();
    let input = file_to_string(file_name);

    solve(input);
}
