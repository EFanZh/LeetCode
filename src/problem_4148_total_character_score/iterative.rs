pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn calculate_score(word: String, chars: String, limits: Vec<i32>) -> i32 {
        let mut counts = [0_u32; 26];

        for c in word.into_bytes() {
            counts[usize::from(c) - usize::from(b'a')] += 1;
        }

        let mut result = 0;

        chars
            .into_bytes()
            .into_iter()
            .zip(limits)
            .for_each(|(c, limit)| result += counts[usize::from(c) - usize::from(b'a')].min(limit.cast_unsigned()));

        result.cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn calculate_score(word: String, chars: String, limits: Vec<i32>) -> i32 {
        Self::calculate_score(word, chars, limits)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
