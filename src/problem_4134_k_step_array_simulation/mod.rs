pub mod mathematical;

pub trait Solution {
    fn simulate_array(nums: Vec<i32>, k: i32) -> Vec<i32>;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[3, 1, 2, 4, 2] as &[_], 1), &[3, 0, 2, 5, 2] as &[_]),
            ((&[1, 1, 2, 2], 2), &[-1, -1, 2, 2]),
        ];

        for ((nums, k), expected) in test_cases {
            assert_eq!(S::simulate_array(nums.to_vec(), k), expected);
        }
    }
}
