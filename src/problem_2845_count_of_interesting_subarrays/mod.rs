pub mod prefix_sums;

pub trait Solution {
    fn count_interesting_subarrays(nums: Vec<i32>, modulo: i32, k: i32) -> i64;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [((&[3, 2, 4] as &[_], 2, 1), 3), ((&[3, 1, 9, 6], 3, 0), 2)];

        for ((nums, modulo, k), expected) in test_cases {
            assert_eq!(S::count_interesting_subarrays(nums.to_vec(), modulo, k), expected);
        }
    }
}
