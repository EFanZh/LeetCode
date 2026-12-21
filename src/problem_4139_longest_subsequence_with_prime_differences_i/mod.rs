pub mod greedy;

pub trait Solution {
    fn longest_good_subsequence(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [(&[5, 20, 11] as &[_], 2), (&[12, 5, 10, 13, 15, 6], 3)];

        for (nums, expected) in test_cases {
            assert_eq!(S::longest_good_subsequence(nums.to_vec()), expected);
        }
    }
}
