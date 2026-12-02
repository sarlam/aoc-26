use std::fs::read_to_string;
use std::path::Path;

mod ids;
mod input;
mod waypoints;

fn main() {
    println!("Hello, world!");

    let d11_file: &Path = Path::new("input/d1-1");
    println!(
        "d1-1: {:?}",
        ids::multiply_n_frequent_ids(3, input::read_ids(d11_file))
    );

    let d21_file: &Path = Path::new("input/d2-1");
    let d2_1_input = read_to_string(d21_file).unwrap();
    println!("d2-1: {:?}", waypoints::travel_waypoints(&d2_1_input));
    println!(
        "d2-2: {:?}",
        waypoints::travel_waypoints(&waypoints::sort_by_waypoints(&d2_1_input))
    );
}
