pub mod sliding_window_dynamic_programming;

pub trait Solution {
    fn ways_to_reach_target(target: i32, types: Vec<Vec<i32>>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((6, &[[6, 1], [3, 2], [2, 3]] as &[_]), 7),
            ((5, &[[50, 1], [50, 2], [50, 5]]), 4),
            ((18, &[[6, 1], [3, 2], [2, 3]]), 1),
        ];

        for ((target, types), expected) in test_cases {
            assert_eq!(
                S::ways_to_reach_target(target, types.iter().map(Vec::from).collect()),
                expected,
            );
        }
    }
}
