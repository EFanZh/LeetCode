pub mod dynamic_programming;

pub trait Solution {
    fn count_good_arrays(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (&[1, 100, 3] as &[_], 5),
            (&[100, 1, 2], 4),
            (&[2, 100, 2], 9),
            (&[15, 23, 17, 12, 4, 5, 13, 7, 23, 5, 8, 14, 18], 1_019_401),
        ];

        for (nums, expected) in test_cases {
            assert_eq!(S::count_good_arrays(nums.to_vec()), expected);
        }
    }
}
