pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::cmp::Ordering;

impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i32 {
        let mut nums = nums.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();
        let mut stack_length = 0_usize;
        let mut i = 0;
        let mut result = 0;

        while let Some(&num) = nums.get(i) {
            i += 1;

            if num == 0 {
                result += stack_length as u32;
                stack_length = 0;

                continue;
            }

            loop {
                if let Some(&last) = nums.get(stack_length.wrapping_sub(1)) {
                    match last.cmp(&num) {
                        Ordering::Less => {}
                        Ordering::Equal => break,
                        Ordering::Greater => {
                            result += 1;
                            stack_length -= 1;

                            continue;
                        }
                    }
                }

                nums[stack_length] = num;
                stack_length += 1;

                break;
            }
        }

        (result + stack_length as u32).cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn min_operations(nums: Vec<i32>) -> i32 {
        Self::min_operations(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
