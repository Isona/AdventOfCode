const INPUT: &str = include_str!("input.txt");

fn main() {
    let input = parse_input(INPUT);

    let start = std::time::Instant::now();
    let (part_1_answer, part_2_answer) = part_1_and_2(&input);

    let time_taken = start.elapsed().as_secs_f32() * 1000.0;
    println!("Part 1: {part_1_answer} in {time_taken:.3} ms");
    println!("Part 2: {part_2_answer} in {time_taken:.3} ms");
}

fn part_1_and_2(input: &[usize]) -> (usize, usize) {
    let mut id_counts = [(0, 0); 1000];

    for id in input {
        id_counts[*id].0 = *id;
        id_counts[*id].1 += 1;
    }
    id_counts.sort_by_key(|x| x.1);

    let part_1 = id_counts.iter().rev().take(3).map(|x| x.0).product();
    let part_2 = id_counts
        .iter()
        .filter(|x| x.1 > 0)
        .take(3)
        .map(|x| x.0)
        .product();
    (part_1, part_2)
}

fn parse_input(input: &str) -> Vec<usize> {
    input.lines().map(|x| x.parse::<usize>().unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTINPUT: &str = include_str!("testinput.txt");

    #[test]
    fn part_1_test() {
        let input = parse_input(TESTINPUT);
        assert_eq!(part_1_and_2(&input).0, 186276);
    }

    #[test]
    fn part_2_test() {
        let input = parse_input(TESTINPUT);
        assert_eq!(part_1_and_2(&input).1, 193050);
    }
}
