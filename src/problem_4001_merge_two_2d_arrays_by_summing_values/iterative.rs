pub struct Solution;

// ------------------------------------------------------ snip ------------------------------------------------------ //

use std::cmp::Ordering;

impl Solution {
    pub fn aggregate_time_series(nums1: Vec<Vec<i32>>, nums2: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut result = Vec::with_capacity(nums1.len() + nums2.len());
        let mut iter_1 = nums1.into_iter();
        let mut iter_2 = nums2.into_iter();

        'outer: while let Some(mut left) = iter_1.next() {
            let mut left_slice: &mut [_; 2] = left.as_mut_slice().try_into().ok().unwrap();

            for mut right in iter_2.by_ref() {
                let right_slice: &mut [_; 2] = right.as_mut_slice().try_into().ok().unwrap();

                loop {
                    match u32::cmp(&left_slice[0].cast_unsigned(), &right_slice[0].cast_unsigned()) {
                        Ordering::Less => {
                            left_slice[1] += right_slice[1];
                            result.push(left);

                            if let Some(new_left) = iter_1.next() {
                                left = new_left;
                                left_slice = left.as_mut_slice().try_into().ok().unwrap();
                            } else {
                                result.push(right);

                                break 'outer;
                            }
                        }
                        Ordering::Equal => {
                            left_slice[1] += right_slice[1];
                            result.push(left);

                            continue 'outer;
                        }
                        Ordering::Greater => {
                            right_slice[1] += left_slice[1];
                            result.push(right);

                            break;
                        }
                    }
                }
            }

            iter_2 = iter_1;
            result.push(left);

            break;
        }

        result.extend(iter_2);

        result
    }
}

// ------------------------------------------------------ snip ------------------------------------------------------ //

impl super::Solution for Solution {
    fn aggregate_time_series(nums1: Vec<Vec<i32>>, nums2: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        Self::aggregate_time_series(nums1, nums2)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_solution() {
        super::super::tests::run::<super::Solution>();
    }
}
