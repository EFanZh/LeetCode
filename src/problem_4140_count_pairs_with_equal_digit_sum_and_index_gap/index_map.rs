pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn count_pairs(nums: Vec<i32>, d: i32) -> i64 {
        let d = d.cast_unsigned();
        let mut indices = [const { Vec::new() }; 90];

        (0_u32..).zip(nums).for_each(|(i, num)| {
            let mut num = num.cast_unsigned();
            let mut sum = (num % 10) as u8;

            loop {
                num /= 10;

                if num == 0 {
                    break;
                }

                sum += (num % 10) as u8;
            }

            indices[usize::from(sum)].push(i);
        });

        let mut result = 0;

        for indices in indices {
            let mut left = 0;

            for &index in &indices {
                while indices[left] + d <= index {
                    left += 1;
                }

                result += left as u64;
            }
        }

        result.cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn count_pairs(nums: Vec<i32>, d: i32) -> i64 {
        Self::count_pairs(nums, d)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
