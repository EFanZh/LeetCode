pub mod iterative;

pub trait Solution {
    fn aggregate_time_series(nums1: Vec<Vec<i32>>, nums2: Vec<Vec<i32>>) -> Vec<Vec<i32>>;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (
                (&[[1, 3], [4, 1]] as &[_], &[[2, 2], [5, 2]] as &[_]),
                &[[1, 5], [2, 3], [4, 3], [5, 2]] as &[_],
            ),
            ((&[[1, 5], [3, 1]], &[[2, 2]]), &[[1, 7], [2, 3], [3, 1]]),
            ((&[[1, 5]], &[[1_000_000_000, 2]]), &[[1, 7], [1_000_000_000, 2]]),
        ];

        for ((nums1, nums2), expected) in test_cases {
            assert_eq!(
                S::aggregate_time_series(
                    nums1.iter().map(Vec::from).collect(),
                    nums2.iter().map(Vec::from).collect(),
                ),
                expected,
            );
        }
    }
}
