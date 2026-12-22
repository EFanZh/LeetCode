pub mod sweep_line;

pub trait Solution {
    fn number_of_good_partitions(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [(&[1, 2, 3, 4] as &[_], 8), (&[1, 1, 1, 1], 1), (&[1, 2, 1, 3], 2)];

        for (nums, expected) in test_cases {
            assert_eq!(S::number_of_good_partitions(nums.to_vec()), expected);
        }
    }
}
