pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn split_array(nums: Vec<i32>) -> i64 {
        let mut nums = nums;
        let mut diff = i64::from(nums[..nums.len().min(2)].iter().sum::<i32>());

        if let Some(&third) = nums.get(2) {
            diff -= i64::from(third);

            for factor in 2..=(nums.len() - 1).isqrt() {
                nums[factor * factor..].iter_mut().step_by(factor).for_each(|num| {
                    if *num != i32::MIN {
                        diff += i64::from(*num);
                        *num = i32::MIN;
                    }
                });
            }

            nums[3..].iter().step_by(2).for_each(|&num| {
                if num != i32::MIN {
                    diff -= i64::from(num);
                }
            });
        } else {
            diff = i64::from(nums.iter().sum::<i32>());
        }

        diff.wrapping_abs()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn split_array(nums: Vec<i32>) -> i64 {
        Self::split_array(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
