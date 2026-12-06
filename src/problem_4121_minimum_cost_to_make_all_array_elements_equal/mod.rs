pub mod greedy;

pub trait Solution {
    fn min_cost(nums: Vec<i32>) -> i64;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (&[1, 2, 3] as &[_], 4),
            (&[3, 3, 3, 6, 3, 3], 9),
            (&[3, 4, 4, 5, 4, 4, 3], 20),
        ];

        for (nums, expected) in test_cases {
            assert_eq!(S::min_cost(nums.to_vec()), expected);
        }
    }
}
