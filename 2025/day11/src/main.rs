use std::collections::{HashMap, HashSet, VecDeque};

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

fn part_1(input: &HashMap<String, Vec<String>>) -> u128 {
    bfs("you".to_string(), "out".to_string(), 1, input)
}

fn part_2(graph: &HashMap<String, Vec<String>>) -> u128 {
    let sorted = sort_graph(graph);

    let paths_from_dac_to_fft = get_path_count(&sorted, graph, "dac", "fft");

    let (first_leg_goal, second_leg_goal, second_leg_total) = if paths_from_dac_to_fft != 0 {
        ("dac".to_string(), "fft".to_string(), paths_from_dac_to_fft)
    } else {
        (
            "fft".to_string(),
            "dac".to_string(),
            get_path_count(&sorted, graph, "fft", "dac"),
        )
    };

    let first_leg_total = get_path_count(&sorted, graph, "svr", &first_leg_goal);
    let final_leg_total = get_path_count(&sorted, graph, &second_leg_goal, "out");
    first_leg_total * second_leg_total * final_leg_total
}

fn get_path_count(
    sorted_nodes: &[String],
    forward_graph: &HashMap<String, Vec<String>>,
    start: &str,
    goal: &str,
) -> u128 {
    let goal_string = goal.to_string();
    let mut path_count = HashMap::from([(&goal_string, 1)]);

    let start_index = sorted_nodes.iter().position(|x| x == start).unwrap();
    let goal_index = sorted_nodes.iter().position(|x| x == goal).unwrap();

    // If the start appears after the goal in the sorted list, there are no paths between them
    if goal_index < start_index {
        return 0;
    }

    // Loop from the goal to the start in the sorted list
    // The number of paths to the goal is the sum of the outbound edges from that node
    for current_node in sorted_nodes[start_index..goal_index].iter().rev() {
        let paths_to_current = forward_graph
            .get(current_node)
            .unwrap()
            .iter()
            .map(|next_node| path_count.get(&next_node).unwrap_or(&0))
            .sum();
        path_count.insert(current_node, paths_to_current);
    }

    // The final number of paths from start to goal is the value of the start node
    *path_count.get(&start.to_string()).unwrap()
}

// Works for part 1 but fails on pathological cases for part 2
fn bfs(
    start_node: String,
    end_node: String,
    paths_to_start: u128,
    graph: &HashMap<String, Vec<String>>,
) -> u128 {
    let mut visited = HashSet::new();
    visited.insert(start_node.to_string());
    let mut paths_to = HashMap::new();
    paths_to.insert(start_node.to_string(), paths_to_start);
    let mut queue = VecDeque::new();
    queue.push_back(start_node.to_string());

    while let Some(current_node) = queue.pop_front() {
        let Some(neighbours) = graph.get(&current_node) else {
            continue;
        };
        let paths_to_current = *paths_to.get(&current_node).unwrap();

        for neighbour in neighbours {
            if !visited.contains(neighbour) {
                queue.push_back(neighbour.to_string());
                visited.insert(neighbour.clone());
            }

            paths_to
                .entry(neighbour.clone())
                .and_modify(|x| *x += paths_to_current)
                .or_insert(paths_to_current);
        }
    }

    *paths_to.get(&end_node).unwrap_or(&0)
}

fn sort_graph(graph: &HashMap<String, Vec<String>>) -> Vec<String> {
    // Generate inverted graph
    let mut incoming_edges = HashMap::new();
    for (outbound, connections) in graph {
        // Insert the outbound if it's not in the graph already
        incoming_edges.entry(outbound).or_insert(Vec::default());
        for connection in connections {
            let current_edge_entry = incoming_edges.entry(connection).or_insert(Vec::default());
            current_edge_entry.push(outbound);
        }
    }

    // Sort the graph
    let mut sorted_nodes: Vec<String> = Vec::new();
    let mut next_disconnected_nodes = Vec::new();
    let mut found_disconnected_nodes = true;

    // Kahn's algorithm
    // Find nodes with no incoming edges outside of the ones in the sorted elements list
    // Add them to the list of sorted elements
    // Loop again if we found nodes with incoming edges not from nodes in the sorted list
    while found_disconnected_nodes {
        for (node, inbound_connections) in incoming_edges.iter() {
            if sorted_nodes.contains(node) {
                continue;
            }

            let mut all_inbound_in_sorted = true;

            for inbound in inbound_connections {
                if !sorted_nodes.contains(inbound) {
                    all_inbound_in_sorted = false;
                    break;
                }
            }
            if !all_inbound_in_sorted {
                continue;
            }

            next_disconnected_nodes.push(node.to_string());
        }

        if !next_disconnected_nodes.is_empty() {
            found_disconnected_nodes = true;
            sorted_nodes.append(&mut next_disconnected_nodes);
        } else {
            found_disconnected_nodes = false;
        }
    }

    sorted_nodes
}

fn parse_input(input: &str) -> HashMap<String, Vec<String>> {
    let mut nodes = HashMap::new();
    for line in input.lines() {
        let mut split = line.split_whitespace();
        let mut main_node = split.next().unwrap().to_string();
        main_node.pop();

        let connections = split.map(|x| x.to_string()).collect();

        nodes.insert(main_node, connections);
    }

    nodes
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTINPUT: &str = include_str!("testinput.txt");
    const TESTINPUT2: &str = include_str!("testinput2.txt");

    #[test]
    fn part_1_test() {
        let input = parse_input(TESTINPUT);
        assert_eq!(part_1(&input), 5);
    }

    #[test]
    fn part_2_test() {
        let input = parse_input(TESTINPUT2);
        assert_eq!(part_2(&input), 216);
    }

    // from https://www.reddit.com/r/adventofcode/comments/1poub2o/2025_day_11_part_2_stuck_on_part_2/
    #[test]
    fn bfs_test() {
        let input = "a: b c
c: d
d: e
e: b
b: f";
        let graph = parse_input(input);
        let sorted = sort_graph(&graph);
        println!("Sorted: {:?}", sorted);

        assert_eq!(get_path_count(&sorted, &graph, "a", "f"), 2)
    }
}
