pub mod index_map;

pub trait Solution {
    fn count_pairs(nums: Vec<i32>, d: i32) -> i64;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[12, 21, 30, 3] as &[_], 1), 6),
            ((&[13, 23, 5, 31], 2), 1),
            ((&[5], 1), 0),
        ];

        for ((nums, d), expected) in test_cases {
            assert_eq!(S::count_pairs(nums.to_vec(), d), expected);
        }
    }
}
