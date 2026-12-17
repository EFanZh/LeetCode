pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::mem;

impl Solution {
    const MODULUS: u32 = 1_000_000_007;

    fn add(mut lhs: u32, rhs: u32) -> u32 {
        lhs += rhs;

        if lhs < Self::MODULUS { lhs } else { lhs - Self::MODULUS }
    }

    fn sub(lhs: u32, rhs: u32) -> u32 {
        (if lhs < rhs { lhs + Self::MODULUS } else { lhs }) - rhs
    }

    pub fn ways_to_reach_target(target: i32, types: Vec<Vec<i32>>) -> i32 {
        let target = target.cast_unsigned() as usize;
        let mut cache = vec![0_u32; target + 1].into_boxed_slice();

        cache[0] = 1;

        for question in types {
            let [count, marks] = question.try_into().ok().unwrap();
            let count = count.cast_unsigned() as usize;
            let marks = marks.cast_unsigned() as usize;

            if target < marks {
                continue;
            }

            let offset = marks * count;
            let groups = marks.min(target + 1 - marks);

            (target + 1 - groups..=target).rev().for_each(|last_target| {
                let mut window = cache[..=last_target]
                    .iter()
                    .rev()
                    .step_by(marks)
                    .take(count)
                    .copied()
                    .fold(0, Self::add);

                (marks..=last_target).rev().step_by(marks).for_each(|target| {
                    if let Some(&new_value) = cache.get(target.wrapping_sub(offset)) {
                        window = Self::add(window, new_value);
                    }

                    let old_value = mem::replace(&mut cache[target], window);

                    window = Self::sub(window, old_value);
                });
            });
        }

        cache.last().unwrap().cast_signed()
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn ways_to_reach_target(target: i32, types: Vec<Vec<i32>>) -> i32 {
        Self::ways_to_reach_target(target, types)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
