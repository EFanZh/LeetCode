pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::cell::Cell;
use std::mem;

impl Solution {
    fn add(mut lhs: u32, rhs: u32) -> u32 {
        const MODULUS: u32 = 1_000_000_007;

        lhs += rhs;

        if lhs > MODULUS {
            lhs -= MODULUS;
        }

        lhs
    }

    pub fn count_good_arrays(nums: Vec<i32>) -> i32 {
        let mut counts = [0_u32; 100];
        let mut iter = nums.iter().copied().map(i32::cast_unsigned);
        let mut prev = iter.next().unwrap();

        counts[..prev as usize].fill(1);

        for mut num in iter {
            num = num.min(prev + 1);

            if prev < 2 {
                if num > 1 {
                    counts[1] = counts[0];
                }
            } else {
                let mut left = counts[0];

                counts[0] = Self::add(counts[0], counts[1]);

                Cell::from_mut(&mut counts[1..prev.min(num + 1) as usize])
                    .as_slice_of_cells()
                    .array_windows::<2>()
                    .for_each(|[target, right]| {
                        left = target.replace(Self::add(Self::add(left, target.get()), right.get()));
                    });

                if num >= prev {
                    let count = Self::add(left, counts[prev as usize - 1]);

                    left = mem::replace(&mut counts[prev as usize - 1], count);

                    if num > prev {
                        counts[num as usize - 1] = left;
                    }
                }
            }

            prev = num;
        }

        counts[0..prev as usize]
            .iter()
            .copied()
            .fold(0, Self::add)
            .cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn count_good_arrays(nums: Vec<i32>) -> i32 {
        Self::count_good_arrays(nums)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
