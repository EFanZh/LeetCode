pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::collections::VecDeque;

impl Solution {
    pub fn min_steps_to_target(grid: Vec<Vec<i32>>, target: Vec<i32>) -> i32 {
        const VISITED: i32 = 1 << 31;

        let mut grid = grid;

        let start = <(_, _)>::from(<[_; 2]>::map(target.try_into().ok().unwrap(), |x| x as u16));

        grid[usize::from(start.0)][usize::from(start.1)] |= VISITED;

        let mut queue = VecDeque::from([start]);
        let mut result = 1;

        loop {
            for _ in 0..queue.len() {
                let (y, x) = queue.pop_front().unwrap();
                let cell = grid[usize::from(y)][usize::from(x)];

                for (bit, neighbor) in [
                    (1, (y.wrapping_sub(1), x)),
                    (2, (y, x + 1)),
                    (4, (y + 1, x)),
                    (8, (y, x.wrapping_sub(1))),
                ] {
                    if cell & bit != 0 {
                        if let Some(neighbor_cell) = grid
                            .get_mut(usize::from(neighbor.0))
                            .and_then(|row| row.get_mut(usize::from(neighbor.1)))
                        {
                            if *neighbor_cell & VISITED == 0 {
                                *neighbor_cell |= VISITED;

                                queue.push_back(neighbor);
                            }
                        } else {
                            return result;
                        }
                    }
                }
            }

            if queue.is_empty() {
                return -1;
            }

            result += 1;
        }
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn min_steps_to_target(grid: Vec<Vec<i32>>, target: Vec<i32>) -> i32 {
        Self::min_steps_to_target(grid, target)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
