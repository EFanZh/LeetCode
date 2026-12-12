pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl Solution {
    pub fn simulate_array(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut nums = nums;

        for k in [1, k - 1] {
            let mut iter = nums.iter_mut();
            let mut x = iter.next().unwrap();

            'outer: while let Some(mut y) = iter.next() {
                if x.cast_unsigned() <= y.cast_unsigned() {
                    let less_than = x.cast_unsigned() < y.cast_unsigned();

                    *x -= k;

                    if less_than {
                        for z in iter.by_ref() {
                            x = z;

                            if y.cast_unsigned() < x.cast_unsigned() {
                                y = x;
                            } else {
                                if y.cast_unsigned() > x.cast_unsigned() {
                                    *y += k;
                                }

                                continue 'outer;
                            }
                        }

                        *y += k;

                        break;
                    }
                }

                x = y;
            }
        }

        nums
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn simulate_array(nums: Vec<i32>, k: i32) -> Vec<i32> {
        Self::simulate_array(nums, k)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
