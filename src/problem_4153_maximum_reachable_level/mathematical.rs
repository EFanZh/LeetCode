pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn max_level(x: i32, fast_rate: i32, slow_rate: i32, t: i32) -> i32 {
        let mut x = x.cast_unsigned();
        let fast_rate = fast_rate.cast_unsigned();
        let slow_rate = slow_rate.cast_unsigned();
        let mut t = t.cast_unsigned();

        if x < 70 {
            let time_to_70 = fast_rate * (70 - x);

            if t <= time_to_70 {
                return (x + t / fast_rate).cast_signed();
            }

            x = 70;
            t -= time_to_70;
        }

        (x + t / slow_rate).min(100).cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn max_level(x: i32, fast_rate: i32, slow_rate: i32, t: i32) -> i32 {
        Self::max_level(x, fast_rate, slow_rate, t)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
