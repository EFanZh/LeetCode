pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    fn is_powers_of_5(x: u16) -> bool {
        matches!(x, 1 | 5 | 25 | 125 | 625 | 3125 | 15625)
    }

    pub fn minimum_beautiful_substrings(s: String) -> i32 {
        let s = s.into_bytes();
        let mut cache = [0; 15];
        let n = s.len();

        for (i, &c) in s.iter().enumerate().rev() {
            if c == b'1' {
                let mut num = 1;
                let mut min_right_count = u32::MAX;

                for j in i + 1..n {
                    if Self::is_powers_of_5(num) {
                        let right_count = cache[j];

                        if right_count != 0 {
                            min_right_count = min_right_count.min(right_count);
                        }
                    }

                    num = (num << 1) | u16::from(s[j] & 1);
                }

                cache[i] = if Self::is_powers_of_5(num) {
                    1
                } else if min_right_count == u32::MAX {
                    continue;
                } else {
                    min_right_count + 1
                };
            }
        }

        let result = cache[0];

        if result == 0 { -1 } else { result.cast_signed() }
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn minimum_beautiful_substrings(s: String) -> i32 {
        Self::minimum_beautiful_substrings(s)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
