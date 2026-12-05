pub mod greedy;

pub trait Solution {
    fn count_valid_strings(n: i32, k: i32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [((3, 1), 16250), ((3, 2), 16900)];

        for ((n, k), expected) in test_cases {
            assert_eq!(S::count_valid_strings(n, k), expected);
        }
    }
}
