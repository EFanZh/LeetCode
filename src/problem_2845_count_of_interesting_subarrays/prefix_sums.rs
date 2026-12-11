pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::num::NonZero;

impl Solution {
    pub fn count_interesting_subarrays(nums: Vec<i32>, modulo: i32, k: i32) -> i64 {
        let nums = nums.into_iter().map(i32::cast_unsigned).collect::<Vec<_>>();
        let modulo = NonZero::new(modulo.cast_unsigned()).unwrap();
        let k = k.cast_unsigned();
        let modulo_sub_k = modulo.get() - k;
        let mut result = 0;
        let mut prefix_count = 0;
        let mut counts = vec![0_u32; (modulo.get() as usize).min(nums.len() + 1)].into_boxed_slice();

        counts[0] = 1;

        for num in nums {
            if num % modulo == k {
                prefix_count += 1;

                if prefix_count == modulo.get() {
                    prefix_count = 0;
                }
            }

            let prev = prefix_count
                .checked_sub(k)
                .unwrap_or_else(|| prefix_count + modulo_sub_k);

            result += u64::from(counts.get(prev as usize).copied().unwrap_or(0));
            counts[prefix_count as usize] += 1;
        }

        result.cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn count_interesting_subarrays(nums: Vec<i32>, modulo: i32, k: i32) -> i64 {
        Self::count_interesting_subarrays(nums, modulo, k)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
