pub mod hash_set;

pub trait Solution {
    fn count_subarrays(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [(&[1, 2, 1, 2, 1] as &[_], 3), (&[2, 2, 2], 2), (&[1, 2, 3], 0)];

        for (nums, expected) in test_cases {
            assert_eq!(S::count_subarrays(nums.to_vec()), expected);
        }
    }
}
