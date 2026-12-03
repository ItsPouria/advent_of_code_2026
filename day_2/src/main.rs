use std::fs::{self};

fn main() {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    // Read the entire puzzle input and trim trailing newlines/whitespace
    let input = fs::read_to_string("./puzzle_input.txt").expect("Failed to read puzzle_input.txt");

    let total_steps = calculate_distance(input.trim(), &waypoints);
    println!("Total distance: {}", total_steps);
}

fn calculate_distance(program: &str, waypoints: &[char; 6]) -> usize {
    let mut current_pos: usize = 0; // Starts at 'r' (index 0)
    let mut total_steps: usize = 0;

    for instruction in program.trim().chars() {
        // Find the index (0..6) of the target color
        let target_pos = waypoints
            .iter()
            .position(|&c| c == instruction)
            .expect("Invalid waypoint character in input");

        // Calculate forward distance in a 6-element cycle
        let diff = (target_pos + 6 - current_pos) % 6;
        let step = if diff == 0 { 6 } else { diff };

        total_steps += step;
        current_pos = target_pos;
    }

    total_steps
}
