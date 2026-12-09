pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn minimize_sum(nums: Vec<i32>) -> i32 {
        let mut nums = nums.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();
        let window_size = nums.len().min(6);

        nums[..window_size].sort_unstable();

        if let Some((first_chunk, rest)) = nums.split_first_chunk_mut::<6>() {
            let [min_1, min_2, min_3, max_1, max_2, max_3] = first_chunk;

            for &mut num in rest {
                if num > *max_1 {
                    if num > *max_2 {
                        *max_1 = *max_2;

                        if num > *max_3 {
                            *max_2 = *max_3;
                            *max_3 = num;
                        } else {
                            *max_2 = num;
                        }
                    } else {
                        *max_1 = num;
                    }
                } else if num < *min_2 {
                    *min_3 = *min_2;

                    if num < *min_1 {
                        *min_2 = *min_1;
                        *min_1 = num;
                    } else {
                        *min_2 = num;
                    }
                } else if num < *min_3 {
                    *min_3 = num;
                }
            }
        }

        let window = &nums[..window_size];
        let [min_1, min_2, min_3] = *window.first_chunk().unwrap();
        let [max_1, max_2, max_3] = *window.last_chunk().unwrap();

        (max_1 - min_1).min(max_2 - min_2).min(max_3 - min_3).cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn minimize_sum(nums: Vec<i32>) -> i32 {
        Self::minimize_sum(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
