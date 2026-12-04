pub mod iterative;

pub trait Solution {
    fn find_mirror_exception(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [(&[19, 18, 18, 18, 91] as &[_], 18), (&[7], -1)];

        for (nums, expected) in test_cases {
            assert_eq!(S::find_mirror_exception(nums.to_vec()), expected);
        }
    }
}
