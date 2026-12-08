pub mod dynamic_programming;

pub trait Solution {
    fn max_revenue(positions: Vec<i32>, revenue: Vec<i32>, gap: i32, boost: i32) -> i64;
}

#[cfg(test)]
mod tests {
    use super::Solution;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[1, 5, 9] as &[_], &[2, 3, 4] as &[_], 4, 2), 10),
            ((&[1, 3, 5], &[2, 6, 3], 2, 2), 12),
            ((&[1, 3, 5], &[2, 3, 2], 2, 2), 7),
            ((&[46730, 46791], &[18, 13], 1, 3), 67),
            ((&[70510, 70520, 70521], &[2809, 207, 548], 1, 2), 6373),
        ];

        for ((positions, revenue, gap, boost), expected) in test_cases {
            assert_eq!(
                S::max_revenue(positions.to_vec(), revenue.to_vec(), gap, boost),
                expected,
            );
        }
    }
}
