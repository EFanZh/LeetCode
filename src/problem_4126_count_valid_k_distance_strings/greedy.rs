pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    const MODULUS: u64 = 1_000_000_007;

    fn exp_mod(mut base: u64, mut exponent: u32) -> u64 {
        let mut result = 1;

        if exponent != 0 {
            loop {
                if exponent & 1 != 0 {
                    result = result * base % Self::MODULUS;

                    if exponent == 1 {
                        break;
                    }
                }

                exponent >>= 1;
                base = base * base % Self::MODULUS;
            }
        }

        result
    }

    fn count(n: u32) -> u64 {
        26 * Self::exp_mod(25, n - 1) % Self::MODULUS
    }

    pub fn count_valid_strings(n: i32, k: i32) -> i32 {
        let n = n.cast_unsigned();
        let k = k.cast_unsigned();
        let base = n / k;
        let extra = n % k;
        let count_1 = Self::exp_mod(Self::count(base), k - extra);
        let count_2 = Self::exp_mod(Self::count(base + 1), extra);

        ((count_1 * count_2) % Self::MODULUS) as _
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn count_valid_strings(n: i32, k: i32) -> i32 {
        Self::count_valid_strings(n, k)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
