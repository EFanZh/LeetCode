pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::collections::VecDeque;

impl Solution {
    pub fn max_revenue(positions: Vec<i32>, revenue: Vec<i32>, gap: i32, boost: i32) -> i64 {
        let positions = positions.into_iter().map(i32::cast_unsigned);
        let revenue = revenue.into_iter().map(i32::cast_unsigned);
        let gap = gap.cast_unsigned();
        let boost = u64::from(boost.cast_unsigned());
        let mut window = VecDeque::<(u32, u64, u64, u64)>::new();
        let mut best_normal_1 = 0;
        let mut best_digital_1 = 0;
        let mut best_normal_2 = 0;
        let mut best_mixed_2 = 0;
        let mut best_normal = 0;
        let mut best_digital = 0;
        let mut best_mixed = 0;
        let mut head = 0;

        positions.into_iter().zip(revenue).for_each(|(position, revenue)| {
            let revenue = u64::from(revenue);
            let gap_boundary = position.wrapping_sub(gap);
            let two_gap_boundary = gap_boundary.wrapping_sub(gap);

            while let Some(&(left_position, left_normal, _, left_mixed)) = window.get(head) {
                if left_position.cast_signed() <= gap_boundary.cast_signed() {
                    best_normal_2 = left_normal;
                    best_mixed_2 = left_mixed;
                    head += 1;
                } else {
                    break;
                }
            }

            while let Some((_, left_normal, left_digital, _)) = window
                .pop_front_if(|&mut (left_position, ..)| left_position.cast_signed() <= two_gap_boundary.cast_signed())
            {
                best_normal_1 = left_normal;
                best_digital_1 = left_digital;
                head -= 1;
            }

            best_normal = best_normal.max(best_normal_2 + revenue);
            best_digital = best_digital.max(best_normal_1 + revenue * boost);
            best_mixed = best_mixed.max(best_mixed_2.max(best_digital_1) + revenue);
            window.push_back((position, best_normal, best_digital, best_mixed));
        });

        best_normal.max(best_mixed).max(best_digital).cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn max_revenue(positions: Vec<i32>, revenue: Vec<i32>, gap: i32, boost: i32) -> i64 {
        Self::max_revenue(positions, revenue, gap, boost)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
