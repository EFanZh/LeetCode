pub mod iterative;

pub trait Solution {
    fn decrypt_message(s: String) -> String;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [("abc#1", "zab"), ("az#2 bcd#27", "yx abc")];

        for (s, expected) in test_cases {
            assert_eq!(S::decrypt_message(s.to_string()), expected);
        }
    }
}
