pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn mice_and_cheese(reward1: Vec<i32>, reward2: Vec<i32>, k: i32) -> i32 {
        let mut reward1 = reward1;
        let k = k.cast_unsigned() as usize;
        let mut result = 0;

        reward1.iter_mut().zip(reward2).for_each(|(x, y)| {
            result += y;
            *x -= y;
        });

        let n = reward1.len();

        if k > 0 && k < n {
            reward1.select_nth_unstable(n - k);
        }

        for &diff in &reward1[n - k..] {
            result += diff;
        }

        result
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn mice_and_cheese(reward1: Vec<i32>, reward2: Vec<i32>, k: i32) -> i32 {
        Self::mice_and_cheese(reward1, reward2, k)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
