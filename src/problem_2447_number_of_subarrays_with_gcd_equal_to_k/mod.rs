pub mod dynamic_programming;

pub trait Solution {
    fn subarray_gcd(nums: Vec<i32>, k: i32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[9, 3, 1, 2, 6, 3] as &[_], 3), 4),
            ((&[4], 7), 0),
            ((&[3, 12, 9, 6], 3), 7),
        ];

        for ((nums, k), expected) in test_cases {
            assert_eq!(S::subarray_gcd(nums.to_vec(), k), expected);
        }
    }
}
