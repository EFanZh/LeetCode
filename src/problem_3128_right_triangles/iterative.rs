pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn number_of_right_triangles(grid: Vec<Vec<i32>>) -> i64 {
        let column_counts = (0..grid.first().map_or(0, Vec::len))
            .map(|i| grid.iter().map(|row| row[i].cast_unsigned()).sum::<u32>())
            .collect::<Box<_>>();

        let mut result = 0;

        for row in grid {
            let mut column_factor = 0;
            let mut row_ones = 0;

            column_counts.iter().zip(row).for_each(|(&column_ones, cell)| {
                let cell = cell.cast_unsigned();

                column_factor += column_ones & cell.wrapping_neg();
                row_ones += cell;
            });

            result += u64::from(column_factor - row_ones) * u64::from(row_ones.wrapping_sub(1));
        }

        result.cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn number_of_right_triangles(grid: Vec<Vec<i32>>) -> i64 {
        Self::number_of_right_triangles(grid)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
