pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::cell::Cell;

impl Solution {
    pub fn decrypt_message(s: String) -> String {
        let mut s = s.into_bytes();
        let mut word_start = 0;
        let mut written = 0;

        loop {
            let word_end = word_start + s[word_start..].iter().position(|&c| c == b'#').unwrap();
            let key_start = word_end + 1;

            let key_end = s[key_start..]
                .iter()
                .position(|&c| c == b' ')
                .map_or(s.len(), |i| key_start + i);

            let mut key = 0;

            for &c in &s[key_start..key_end] {
                key = key * 10 + u32::from(c - b'0');
            }

            let key = (key % 26) as u8;

            if written != 0 {
                s[written] = b' ';
                written += 1;
            }

            let cells = Cell::from_mut(&mut *s).as_slice_of_cells();

            cells[written..]
                .iter()
                .zip(&cells[word_start..word_end])
                .for_each(|(target, source)| {
                    let mut candidate = source.get() - key;

                    if candidate < b'a' {
                        candidate += 26;
                    }

                    target.set(candidate);
                });

            written += word_end - word_start;

            if key_end == s.len() {
                break;
            }

            word_start = key_end + 1;
        }

        s.truncate(written);

        String::from_utf8(s).unwrap()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn decrypt_message(s: String) -> String {
        Self::decrypt_message(s)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
