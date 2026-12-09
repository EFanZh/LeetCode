pub mod greedy;

pub trait Solution {
    fn minimize_sum(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (&[1, 4, 7, 8, 5] as &[_], 3),
            (&[1, 4, 3], 0),
            (&[21, 13, 21, 72, 35, 52, 74], 39),
            (&[46, 4, 17, 2, 95, 6, 62, 69, 10], 60),
        ];

        for (nums, expected) in test_cases {
            assert_eq!(S::minimize_sum(nums.to_vec()), expected);
        }
    }
}
