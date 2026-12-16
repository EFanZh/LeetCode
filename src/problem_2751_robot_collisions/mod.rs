pub mod stack;

pub trait Solution {
    fn survived_robots_healths(positions: Vec<i32>, healths: Vec<i32>, directions: String) -> Vec<i32>;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (
                (&[5, 4, 3, 2, 1] as &[_], &[2, 17, 9, 15, 10] as &[_], "RRRRR"),
                &[2, 17, 9, 15, 10] as &[_],
            ),
            ((&[3, 5, 2, 6], &[10, 10, 15, 12], "RLRL"), &[14]),
            ((&[1, 2, 5, 6], &[10, 10, 11, 11], "RLRL"), &[]),
        ];

        for ((positions, healths, directions), expected) in test_cases {
            assert_eq!(
                S::survived_robots_healths(positions.to_vec(), healths.to_vec(), directions.to_string()),
                expected,
            );
        }
    }
}
