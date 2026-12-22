pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::collections::HashMap;
use std::collections::hash_map::Entry;

impl Solution {
    fn exp_mod(mut base: u64, mut exponent: u32) -> u64 {
        const MODULUS: u64 = 1_000_000_007;

        if exponent == 0 {
            return 1;
        }

        let mut result = 1;

        while exponent > 1 {
            if exponent & 1 != 0 {
                result = result * base % MODULUS;
            }

            base = base * base % MODULUS;
            exponent >>= 1;
        }

        result * base % MODULUS
    }

    pub fn number_of_good_partitions(nums: Vec<i32>) -> i32 {
        let mut counts = HashMap::<i32, (u32, u32)>::new();

        for &num in &nums {
            match counts.entry(num) {
                Entry::Occupied(occupied_entry) => occupied_entry.into_mut().1 += 1,
                Entry::Vacant(vacant_entry) => {
                    vacant_entry.insert((0, 1));
                }
            }
        }

        let mut splits = -1;
        let mut overlapped = 0;

        for num in nums {
            splits += i32::from(overlapped == 0);

            let state = counts.get_mut(&num).unwrap();

            overlapped += u32::from(state.0 == 0);
            state.0 += 1;
            overlapped -= u32::from(state.0 == state.1);
        }

        Self::exp_mod(2, splits.cast_unsigned()) as _
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn number_of_good_partitions(nums: Vec<i32>) -> i32 {
        Self::number_of_good_partitions(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
