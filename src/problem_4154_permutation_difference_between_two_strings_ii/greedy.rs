pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn find_permutation_difference(s: String, t: String) -> i64 {
        let mut diffs = [0_i32; 26];
        let mut crossings = 0_u32;
        let mut result = 0_u64;

        s.into_bytes().into_iter().zip(t.into_bytes()).for_each(|(x, y)| {
            for (c, offset) in [(x, 1), (y, -1)] {
                let diff = &mut diffs[usize::from(c) - usize::from(b'a')];

                crossings -= diff.unsigned_abs();
                *diff += offset;
                crossings += diff.unsigned_abs();
            }

            result += u64::from(crossings);
        });

        result.cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn find_permutation_difference(s: String, t: String) -> i64 {
        Self::find_permutation_difference(s, t)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
