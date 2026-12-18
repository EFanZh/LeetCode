pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn is_zero_array(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> bool {
        let mut diffs = nums;
        let mut prev = 0;

        for num in &mut diffs {
            (prev, *num) = (*num, *num - prev);
        }

        for query in queries {
            let [left, right] = query.try_into().ok().unwrap();

            diffs[left.cast_unsigned() as usize] -= 1;

            if let Some(diff) = diffs.get_mut(right.cast_unsigned() as usize + 1) {
                *diff += 1;
            }
        }

        let mut sum = 0;

        diffs.iter().all(|&num| {
            sum += num;

            sum <= 0
        })
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn is_zero_array(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> bool {
        Self::is_zero_array(nums, queries)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
