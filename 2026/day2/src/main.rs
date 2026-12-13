use std::io::{self, Read};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waypoint {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET
}

impl Waypoint {
    fn order(&self) -> usize {
        match self {
            Waypoint::RED => 0,
            Waypoint::ORANGE => 1,
            Waypoint::YELLOW => 2,
            Waypoint::GREEN => 3,
            Waypoint::BLUE => 4,
            Waypoint::VIOLET => 5,
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            'r' => Ok(Waypoint::RED),
            'o' => Ok(Waypoint::ORANGE),
            'y' => Ok(Waypoint::YELLOW),
            'g' => Ok(Waypoint::GREEN),
            'b' => Ok(Waypoint::BLUE),
            'v' => Ok(Waypoint::VIOLET),
            _ => Err(format!("Unknown waypoint: {ch}")),
        }
    }
}

fn steps_until(current: Waypoint, target: Waypoint) -> usize {
    let n = 6;

    let distance = (target.order() + n - current.order()) % n;

    if distance == 0 {
        n // Wraparound, eg current waypoint r, program says find next r, it takes n steps to do that
    } else {
        distance
    }

}

fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let input: Vec<char> = input.trim().chars().collect();

    println!("{:?}", input);

    let program: Vec<Waypoint> = input
        .iter()
        .map(|ch| Waypoint::try_from(*ch).unwrap())
        .collect();

    println!("program: {:?}", program);

    let mut current_wp = Waypoint::RED;
    let mut total_steps = 0;

    for target in &program {
        let steps = steps_until(current_wp, *target);

        total_steps += steps;
        current_wp = *target;
    }

    println!("part1 total steps: {total_steps}");

    let mut counts = [0; 6];

    for wp in &program {
        counts[wp.order()] += 1;
    }

    let mut current = Waypoint::RED;
    let mut total_steps = 0;

    for _ in 0..program.len() {
        let next = (0..6)
            .filter(|&i| counts[i] > 0)
            .map(|i| {
                let wp = match i {
                    0 => Waypoint::RED,
                    1 => Waypoint::ORANGE,
                    2 => Waypoint::YELLOW,
                    3 => Waypoint::GREEN,
                    4 => Waypoint::BLUE,
                    5 => Waypoint::VIOLET,
                    _ => unreachable!(),
                };

                (wp, steps_until(current, wp))
            })
            .max_by_key(|(_, distance)| *distance)
            .unwrap();

        let (target, distance) = next;

        total_steps += distance;
        counts[target.order()] -= 1;
        current = target;
    }

    println!("Part 2: {total_steps}");

}
