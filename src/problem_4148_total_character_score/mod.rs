pub mod iterative;

pub trait Solution {
    fn calculate_score(word: String, chars: String, limits: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            (("aabbc", "abc", &[2, 1, 3]), 4),
            (("aba", "abc", &[1, 2, 5]), 2),
            (("leetcode", "etc", &[2, 1, 2]), 4),
        ];

        for ((word, chars, limits), expected) in test_cases {
            assert_eq!(
                S::calculate_score(word.to_string(), chars.to_string(), limits.to_vec()),
                expected,
            );
        }
    }
}
