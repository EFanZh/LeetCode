pub mod dynamic_programming;

pub trait Solution {
    fn max_selected_elements(nums: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [(&[2, 1, 5, 1, 1] as &[_], 3), (&[1, 4, 7, 10], 1)];

        for (nums, expected) in test_cases {
            assert_eq!(S::max_selected_elements(nums.to_vec()), expected);
        }
    }
}
