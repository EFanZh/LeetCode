pub mod dynamic_programming;

pub trait Solution {
    fn number_of_ways(n: i32, x: i32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [((10, 2), 1), ((4, 1), 2), ((217, 3), 2)];

        for ((n, x), expected) in test_cases {
            assert_eq!(S::number_of_ways(n, x), expected);
        }
    }
}
