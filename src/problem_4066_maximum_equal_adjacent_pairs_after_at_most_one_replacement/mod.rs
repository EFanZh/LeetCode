pub mod greedy;

pub trait Solution {
    fn max_equal_adjacent_pairs(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (&[1, 2, 3, 2] as &[_], 2),
            (&[1, 2, 1, 2, 1], 4),
            (&[1, 1, 1], 2),
            (&[7, 7, 3, 3], 3),
            (&[2, 8, 2, 5, 5, 6], 3),
        ];

        for (nums, expected) in test_cases {
            assert_eq!(S::max_equal_adjacent_pairs(nums.to_vec()), expected);
        }
    }
}
