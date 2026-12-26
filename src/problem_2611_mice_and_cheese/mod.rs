pub mod greedy;

pub trait Solution {
    fn mice_and_cheese(reward1: Vec<i32>, reward2: Vec<i32>, k: i32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[1, 1, 3, 4] as &[_], &[4, 4, 1, 1] as &[_], 2), 15),
            ((&[1, 1], &[1, 1], 2), 2),
        ];

        for ((reward1, reward2, k), expected) in test_cases {
            assert_eq!(S::mice_and_cheese(reward1.to_vec(), reward2.to_vec(), k), expected);
        }
    }
}
