pub mod bfs;

pub trait Solution {
    fn min_steps_to_target(grid: Vec<Vec<i32>>, target: Vec<i32>) -> i32;
}

#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::test_utilities::Matrix;

    pub fn run<S: Solution>() {
        let test_cases = [
            ((&[[3, 12, 0], [0, 3, 8]] as &dyn Matrix<_>, [1, 2]), 4),
            ((&[[6, 12], [3, 9]], [1, 1]), -1),
            ((&[[1]], [0, 0]), 1),
        ];

        for ((grid, target), expected) in test_cases {
            assert_eq!(S::min_steps_to_target(grid.to_vec(), target.to_vec()), expected);
        }
    }
}
