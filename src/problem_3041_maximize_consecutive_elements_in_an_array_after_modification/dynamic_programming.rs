pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn max_selected_elements(nums: Vec<i32>) -> i32 {
        let mut nums = nums.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();

        nums.sort_unstable();

        let mut cache = (0_u32, 0_u32);
        let mut prev = 0;
        let mut result = 0;

        for num in nums {
            cache = match num - prev {
                0 => (cache.0, cache.0 + 1),
                1 => (cache.0 + 1, cache.1 + 1),
                2 => (cache.1 + 1, 1),
                _ => (1, 1),
            };

            result = result.max(cache.0).max(cache.1);
            prev = num;
        }

        result.cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn max_selected_elements(nums: Vec<i32>) -> i32 {
        Self::max_selected_elements(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
