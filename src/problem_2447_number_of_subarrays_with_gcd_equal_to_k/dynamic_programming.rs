pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::mem;
use std::num::NonZero;

impl Solution {
    fn gcd(mut lhs: u32, mut rhs: u32) -> u32 {
        while rhs != 0 {
            (lhs, rhs) = (rhs, lhs % rhs);
        }

        lhs
    }

    pub fn subarray_gcd(nums: Vec<i32>, k: i32) -> i32 {
        let k = NonZero::new(k.cast_unsigned()).unwrap();
        let mut gcds = HashMap::<u32, i32>::new();
        let mut temp = HashMap::<u32, i32>::new();
        let mut result = 0;

        for num in nums {
            let num = num.cast_unsigned();

            (if num % k == 0 {
                for (&gcd, &count) in &gcds {
                    match temp.entry(Self::gcd(gcd, num)) {
                        Entry::Occupied(occupied_entry) => *occupied_entry.into_mut() += count,
                        Entry::Vacant(vacant_entry) => {
                            vacant_entry.insert(count);
                        }
                    }
                }

                match temp.entry(num) {
                    Entry::Occupied(occupied_entry) => *occupied_entry.into_mut() += 1,
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(1);
                    }
                }

                if let Some(count) = temp.get(&k.get()) {
                    result += count;
                }

                mem::swap(&mut gcds, &mut temp);

                &mut temp
            } else {
                &mut gcds
            })
            .clear();
        }

        result
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn subarray_gcd(nums: Vec<i32>, k: i32) -> i32 {
        Self::subarray_gcd(nums, k)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
