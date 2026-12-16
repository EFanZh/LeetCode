pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::cmp::Ordering;

impl Solution {
    pub fn survived_robots_healths(positions: Vec<i32>, healths: Vec<i32>, directions: String) -> Vec<i32> {
        let mut healths = healths;
        let n = healths.len();

        let mut robots = positions
            .into_iter()
            .zip(directions.into_bytes())
            .zip(&mut healths)
            .map(|((position, direction), health)| (position.cast_unsigned(), direction, health))
            .collect::<Vec<_>>();

        robots.sort_unstable_by_key(|&(position, ..)| position);

        let mut stack = Vec::<&mut i32>::with_capacity(n);

        'outer: for (_, direction, health) in robots {
            if direction == b'L' {
                while let Some(last) = stack.last_mut() {
                    match last.cast_unsigned().cmp(&health.cast_unsigned()) {
                        Ordering::Less => {
                            **last = 0;
                            *health -= 1;
                            stack.pop();

                            continue;
                        }
                        Ordering::Equal => {
                            **last = 0;
                            *health = 0;
                            stack.pop();
                        }
                        Ordering::Greater => {
                            **last -= 1;
                            *health = 0;
                        }
                    }

                    continue 'outer;
                }
            } else {
                stack.push(health);
            }
        }

        healths.retain(|&health| health != 0);

        healths
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn survived_robots_healths(positions: Vec<i32>, healths: Vec<i32>, directions: String) -> Vec<i32> {
        Self::survived_robots_healths(positions, healths, directions)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
