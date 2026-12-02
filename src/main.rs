use aoc26::day02::solve2;
use aoc26::file_reader::file_to_string;

fn main() {
    let file_name = "input/day02.txt".to_string();
    let input = file_to_string(file_name);

    solve2(input);
}
