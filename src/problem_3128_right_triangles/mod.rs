pub mod iterative;

pub trait Solution {
    fn number_of_right_triangles(grid: Vec<Vec<i32>>) -> i64;
}

#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::test_utilities::Matrix;

    pub fn run<S: Solution>() {
        let test_cases = [
            (&[[0, 1, 0], [0, 1, 1], [0, 1, 0]] as &dyn Matrix<_>, 2),
            (&[[1, 0, 0, 0], [0, 1, 0, 1], [1, 0, 0, 0]], 0),
        ];

        for (grid, expected) in test_cases {
            assert_eq!(S::number_of_right_triangles(grid.to_vec()), expected);
        }
    }
}
