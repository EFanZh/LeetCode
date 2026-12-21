pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
        (nums.len() as u32).div_ceil(2).cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
        Self::longest_good_subsequence(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
