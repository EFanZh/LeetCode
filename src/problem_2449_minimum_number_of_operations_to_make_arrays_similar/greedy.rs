pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::mem;

impl Solution {
    fn partition(nums: &mut [u32]) -> (&mut [u32], &mut [u32]) {
        let mut iter = nums.iter_mut();
        let mut split = 0;

        while let Some(left) = iter.next() {
            if !left.is_multiple_of(2) {
                if let Some(right) = iter.rfind(|right| right.is_multiple_of(2)) {
                    mem::swap(left, right);
                } else {
                    break;
                }
            }

            split += 1;
        }

        nums.split_at_mut(split)
    }

    pub fn make_similar(nums: Vec<i32>, target: Vec<i32>) -> i64 {
        let mut nums = nums.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();
        let mut target = target.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();
        let (nums_left, nums_right) = Self::partition(&mut nums);
        let (target_left, target_right) = Self::partition(&mut target);

        let mut result = 0;

        for (nums, target) in [(nums_left, target_left), (nums_right, target_right)] {
            nums.sort_unstable();
            target.sort_unstable();

            nums.iter()
                .zip(&*target)
                .for_each(|(&num, &target)| result += u64::from(num.abs_diff(target)));
        }

        (result / 4).cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn make_similar(nums: Vec<i32>, target: Vec<i32>) -> i64 {
        Self::make_similar(nums, target)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
