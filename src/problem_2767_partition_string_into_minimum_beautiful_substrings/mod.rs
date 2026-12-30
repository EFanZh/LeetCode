pub mod iterative;

pub trait Solution {
    fn minimum_beautiful_substrings(s: String) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [("1011", 2), ("111", 3), ("0", -1)];

        for (s, expected) in test_cases {
            assert_eq!(S::minimum_beautiful_substrings(s.to_string()), expected);
        }
    }
}
