pub mod greedy;

pub trait Solution {
    fn count_ways(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [(&[1, 1] as &[_], 2), (&[6, 0, 3, 3, 6, 7, 2, 7], 3)];

        for (nums, expected) in test_cases {
            assert_eq!(S::count_ways(nums.to_vec()), expected);
        }
    }
}
