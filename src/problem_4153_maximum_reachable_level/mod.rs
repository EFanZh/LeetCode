pub mod mathematical;

pub trait Solution {
    fn max_level(x: i32, fast_rate: i32, slow_rate: i32, t: i32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [((68, 2, 5, 9), 71), ((70, 2, 5, 12), 72)];

        for ((x, fast_rate, slow_rate, t), expected) in test_cases {
            assert_eq!(S::max_level(x, fast_rate, slow_rate, t), expected);
        }
    }
}
