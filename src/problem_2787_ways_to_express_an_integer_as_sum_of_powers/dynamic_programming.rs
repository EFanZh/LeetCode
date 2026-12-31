pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    fn assign_add(lhs: &mut u32, rhs: u32) {
        const MODULUS: u32 = 1_000_000_007;

        *lhs += rhs;

        if *lhs >= MODULUS {
            *lhs -= MODULUS;
        }
    }

    pub fn number_of_ways(n: i32, x: i32) -> i32 {
        let n = n.cast_unsigned();
        let x = x.cast_unsigned();
        let mut cache = [0_u32; 300];
        let mut base = 1_u32;

        loop {
            let power = base.pow(x);

            if power <= n {
                // Invariant: power <= n;

                for total in (power + 1..=n).rev() {
                    let prev = cache[(total - power) as usize - 1];

                    Self::assign_add(&mut cache[total.cast_signed() as usize - 1], prev);
                }

                Self::assign_add(&mut cache[power as usize - 1], 1);

                base += 1;
            } else {
                break;
            }
        }

        cache[n as usize - 1].cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn number_of_ways(n: i32, x: i32) -> i32 {
        Self::number_of_ways(n, x)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
