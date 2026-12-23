pub mod iterative;

pub trait Solution {
    fn distance(nums: Vec<i32>) -> Vec<i64>;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (&[1, 3, 1, 1, 2] as &[_], &[5_i64, 0, 3, 4, 0] as &[_]),
            (&[0, 5, 3], &[0, 0, 0]),
        ];

        for (nums, expected) in test_cases {
            assert_eq!(S::distance(nums.to_vec()), expected);
        }
    }
}
