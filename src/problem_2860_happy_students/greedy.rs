pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn count_ways(nums: Vec<i32>) -> i32 {
        let mut nums = nums.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();

        nums.sort_unstable();

        let mut result = 0;
        let mut prev = u32::MAX;
        let mut selected = 0_u32;

        for num in nums {
            result += i32::from(selected.cast_signed() > prev.cast_signed() && selected < num);
            prev = num;
            selected += 1;
        }

        result + i32::from(selected > prev)
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn count_ways(nums: Vec<i32>) -> i32 {
        Self::count_ways(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
