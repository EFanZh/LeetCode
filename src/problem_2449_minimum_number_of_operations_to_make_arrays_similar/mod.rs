pub mod greedy;

pub trait Solution {
    fn make_similar(nums: Vec<i32>, target: Vec<i32>) -> i64;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[8, 12, 6] as &[_], &[2, 14, 10] as &[_]), 2),
            ((&[1, 2, 5], &[4, 1, 3]), 1),
            ((&[1, 1, 1, 1, 1], &[1, 1, 1, 1, 1]), 0),
        ];

        for ((nums, target), expected) in test_cases {
            assert_eq!(S::make_similar(nums.to_vec(), target.to_vec()), expected);
        }
    }
}
