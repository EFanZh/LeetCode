pub mod sieve_of_eratosthenes;

pub trait Solution {
    fn split_array(nums: Vec<i32>) -> i64;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [(&[2, 3, 4] as &[_], 1), (&[-1, 5, 7, 0], 3), (&[-1], 1)];

        for (nums, expected) in test_cases {
            assert_eq!(S::split_array(nums.to_vec()), expected);
        }
    }
}
