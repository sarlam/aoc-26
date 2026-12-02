use std::cmp::Ordering;
use std::collections::HashMap;

fn create_waypoints_map(sequence: String) -> (HashMap<char, u32>, u32) {
    let waypoints_sequence: Vec<char> = sequence.chars().collect();
    let mut waypoints_map: HashMap<char, u32> = HashMap::new();

    for (index, wp) in waypoints_sequence.iter().enumerate() {
        waypoints_map.insert(*wp, index as u32);
    }

    (waypoints_map, waypoints_sequence.len() as u32)
}

pub fn sort_by_waypoints(input: &String) -> String {
    let (waypoints_pos, _) = create_waypoints_map(String::from("rvbgyo"));
    let mut sorted_input_chars: Vec<char> = input.chars().collect();

    // Inefficient but does the coffee for now
    sorted_input_chars.sort_by(|wp1, wp2| {
        let current_pos_waypoint = waypoints_pos.get(wp1).unwrap();
        let next_pos_waypoint = waypoints_pos.get(wp2).unwrap();

        if next_pos_waypoint.gt(current_pos_waypoint) {
            return Ordering::Less;
        } else if next_pos_waypoint.eq(current_pos_waypoint) {
            return Ordering::Equal;
        }
        Ordering::Greater
    });

    let sorted_input: String = sorted_input_chars.into_iter().collect();
    sorted_input
}

pub fn travel_waypoints(input: &String) -> u32 {
    let (waypoints_pos, len_waypoint) = create_waypoints_map(String::from("roygbv"));
    let robot_sequence: Vec<char> = input.chars().collect();

    robot_sequence
        .iter()
        .fold(('r', 0u32), |acc: (char, u32), val| {
            let current_pos_waypoint = waypoints_pos.get(&(acc.0)).unwrap();
            let next_pos_waypoint = waypoints_pos.get(val).unwrap();
            let mut dist = acc.1;
            let to_travel = current_pos_waypoint.abs_diff(*next_pos_waypoint);

            if next_pos_waypoint.le(current_pos_waypoint) {
                dist += len_waypoint.abs_diff(to_travel);
            } else {
                dist += to_travel;
            }

            (*val, dist)
        })
        .1
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_travel_waypoints() {
        let result1 = travel_waypoints(&String::from("roygbv"));
        assert_eq!(11, result1);

        let result2 = travel_waypoints(&String::from("vbgyor"));
        assert_eq!(30, result2);

        let result3 = travel_waypoints(&String::from("vvvvvv"));
        assert_eq!(35, result3);
    }
}
