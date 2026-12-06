pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn min_cost(nums: Vec<i32>) -> i64 {
        let nums = nums.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();
        let (&[first, second], rest) = nums.split_first_chunk::<2>().unwrap();
        let mut prev = second;
        let mut length = 1 + u64::from(first == second);
        let mut result = u64::MAX;
        let n = nums.len() as u64;

        for &num in rest {
            if num == prev {
                length += 1;
            } else {
                result = result.min(u64::from(prev) * (n - length));

                prev = num;
                length = 1;
            }
        }

        if length != 1 {
            result = result.min(u64::from(prev) * (n - length));
        }

        result.cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn min_cost(nums: Vec<i32>) -> i64 {
        Self::min_cost(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
