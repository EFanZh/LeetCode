pub mod sweep_line;

pub trait Solution {
    fn is_zero_array(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> bool;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[1, 0, 1] as &[_], &[[0, 2]] as &[_]), true),
            ((&[4, 3, 2, 1], &[[1, 3], [0, 2]]), false),
            (
                (
                    &[3, 2, 9, 6],
                    &[[3, 3], [3, 3], [0, 1], [0, 3], [1, 1], [1, 1], [2, 2], [0, 3], [1, 2]],
                ),
                false,
            ),
        ];

        for ((nums, queries), expected) in test_cases {
            assert_eq!(
                S::is_zero_array(nums.to_vec(), queries.iter().copied().map(Vec::from).collect()),
                expected,
            );
        }
    }
}
