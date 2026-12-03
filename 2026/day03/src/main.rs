use aoc_lib::Grid;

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

fn part_1(grid: &Grid<char>) -> u64 {
    let mut found_squares = 0;
    for tree_coordinate in grid.find_all(&'#') {
        for east_neighbour in grid
            .view_from(&tree_coordinate, aoc_lib::Direction::East)
            .filter(|x| x.value == &'#')
        {
            let east_location = east_neighbour.location;
            let distance = tree_coordinate.get_manhattan_distance(east_location) as i128;
            let south_location = tree_coordinate
                .add_vec(&aoc_lib::Vector { x: 0, y: distance })
                .unwrap();

            if let Some(south_value) = grid.try_get(south_location) {
                if south_value != &'#' {
                    continue;
                }
            } else {
                continue;
            }

            let south_east_location = tree_coordinate
                .add_vec(&aoc_lib::Vector {
                    x: distance,
                    y: distance,
                })
                .unwrap();
            if let Some(south_east_value) = grid.try_get(south_east_location)
                && south_east_value == &'#'
            {
                found_squares += 1;
            }
        }
    }

    found_squares
}

fn part_2(grid: &Grid<char>) -> u64 {
    let mut found_squares = 0;
    let tree_coordinates: Vec<_> = grid.find_all(&'#').collect();
    for (current_tree_index, tree_coordinate) in tree_coordinates.iter().enumerate() {
        for east_location in tree_coordinates[current_tree_index + 1..]
            .iter()
            .filter(|coord| coord.x > tree_coordinate.x && coord.y >= tree_coordinate.y)
        {
            let east_vector = aoc_lib::Vector::get_difference(east_location, tree_coordinate);
            let Some(south_location) = tree_coordinate.add_vec(&aoc_lib::Vector {
                x: -east_vector.y,
                y: east_vector.x,
            }) else {
                continue;
            };

            if let Some(south_value) = grid.try_get(south_location) {
                if south_value != &'#' {
                    continue;
                }
            } else {
                continue;
            }

            let Some(south_east_location) = south_location.add_vec(&aoc_lib::Vector {
                x: -east_vector.x,
                y: -east_vector.y,
            }) else {
                continue;
            };
            if let Some(south_east_value) = grid.try_get(south_east_location)
                && south_east_value == &'#'
            {
                found_squares += 1;
            }
        }
    }

    found_squares
}

fn parse_input(input: &str) -> Grid<char> {
    let mut grid = Grid::new();
    for line in input.lines() {
        grid.push_row(line.chars().collect());
    }

    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTINPUT: &str = include_str!("testinput.txt");
    const TESTINPUT2: &str = include_str!("testinput2.txt");

    #[test]
    fn part_1_test() {
        let input = parse_input(TESTINPUT);
        assert_eq!(part_1(&input), 30);
    }

    #[test]
    fn part_2_test() {
        let input = parse_input(TESTINPUT2);
        assert_eq!(part_2(&input), 196);
    }
}
