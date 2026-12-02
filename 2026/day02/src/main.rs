const INPUT: &str = include_str!("input.txt");

fn main() {
    let input = parse_input(INPUT);

    let start = std::time::Instant::now();
    let part_1_answer = part_1(&input);

    let time_taken = start.elapsed().as_secs_f32() * 1000.0;
    println!("Part 1: {part_1_answer} in {time_taken:.3} ms");

    let start = std::time::Instant::now();
    let part_2_answer = part_2(&input);

    let time_taken = start.elapsed().as_secs_f32() * 1000.0;
    println!("Part 2: {part_2_answer} in {time_taken:.3} ms");
}

fn part_1(input: &str) -> usize {
    let mut distance_travelled = 0;
    let mut current_position = 0;

    for next_char in input.chars() {
        let next_position = get_next_position(next_char);
        if next_position == current_position {
            distance_travelled += 6;
        } else if next_position > current_position {
            distance_travelled += next_position - current_position;
            current_position = next_position;
        } else {
            distance_travelled += 6 + next_position - current_position;
            current_position = next_position;
        }
    }

    distance_travelled
}

fn part_2(input: &str) -> usize {
    let mut counts = [0; 6];
    for next_char in input.chars() {
        let next_position = get_next_position(next_char);
        counts[next_position] += 1;
    }

    let mut lowest_index = 255;
    let mut second_lowest_index = 255;
    let mut letter_variants = 0;
    let mut max_distance = 0;

    // The formula is:
    // 6 * r_count + 6*(o_count - 1) + 6*(y_count - 1)...
    // + 6 * (diff_letters - 2)  + second_lowest_letter_value - lowest_letter_value
    // You add 6 for each repeated letter, and we start from r
    // Then factor in moving from letter to letter
    // This becomes for example in the case rvbg:
    // v - r + 6 + b - v + 6 + g - b
    // This simplifies to: 12 + g - r
    for (index, count) in counts.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        letter_variants += 1;
        if lowest_index == 255 {
            lowest_index = index;
        } else if second_lowest_index == 255 {
            second_lowest_index = index;
        }
        if index == 0 {
            max_distance += 6 * count
        } else {
            max_distance += 6 * (count - 1)
        }
    }

    max_distance += 6 * (letter_variants - 2) + second_lowest_index - lowest_index;
    max_distance
}

fn get_next_position(input: char) -> usize {
    match input {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

fn parse_input(input: &str) -> String {
    input.lines().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    //const TESTINPUT: &str = include_str!("testinput.txt");

    #[test]
    fn part_1_test() {
        assert_eq!(part_1("obbvb"), 16);
    }

    #[test]
    fn part_1_test_2() {
        assert_eq!(part_1("roygbv"), 11);
    }

    #[test]
    fn part_1_test_3() {
        assert_eq!(part_1("vbgyor"), 30);
    }

    #[test]
    fn part_1_test_4() {
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn part_2_test() {
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }
}
