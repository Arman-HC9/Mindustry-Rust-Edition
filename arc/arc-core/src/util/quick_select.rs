// port of: Arc-160.8/arc-core/src/arc/util/QuickSelect.java

//! Implementation of Tony Hoare's quickselect algorithm. Running time is generally O(n), but worst case is O(n^2).
//! Pivot choice is median of three. Same partitioning as Java, so the same element order results.

#[derive(Default)]
pub struct QuickSelect;

impl QuickSelect {
    pub fn new() -> Self {
        QuickSelect
    }

    /// Returns the index of the n-th lowest element (1-based) among the first `size` items.
    pub fn select<T>(&mut self, items: &mut [T], comp: &dyn Fn(&T, &T) -> i32, n: i32, size: i32) -> i32 {
        recursive_select(items, comp, 0, size - 1, n)
    }
}

fn partition<T>(array: &mut [T], comp: &dyn Fn(&T, &T) -> i32, left: i32, right: i32, pivot: i32) -> i32 {
    array.swap(right as usize, pivot as usize);
    // pivot value now lives at `right` and stays there during the loop
    let mut storage = left;
    for i in left..right {
        if comp(&array[i as usize], &array[right as usize]) < 0 {
            array.swap(storage as usize, i as usize);
            storage += 1;
        }
    }
    array.swap(right as usize, storage as usize);
    storage
}

fn recursive_select<T>(array: &mut [T], comp: &dyn Fn(&T, &T) -> i32, left: i32, right: i32, k: i32) -> i32 {
    if left == right {
        return left;
    }
    let pivot_index = median_of_three_pivot(array, comp, left, right);
    let pivot_new_index = partition(array, comp, left, right, pivot_index);
    let pivot_dist = (pivot_new_index - left) + 1;
    if pivot_dist == k {
        pivot_new_index
    } else if k < pivot_dist {
        recursive_select(array, comp, left, pivot_new_index - 1, k)
    } else {
        recursive_select(array, comp, pivot_new_index + 1, right, k - pivot_dist)
    }
}

fn median_of_three_pivot<T>(array: &[T], comp: &dyn Fn(&T, &T) -> i32, left_idx: i32, right_idx: i32) -> i32 {
    let left = &array[left_idx as usize];
    let mid_idx = (left_idx + right_idx) / 2;
    let mid = &array[mid_idx as usize];
    let right = &array[right_idx as usize];
    if comp(left, mid) > 0 {
        if comp(mid, right) > 0 {
            mid_idx
        } else if comp(left, right) > 0 {
            right_idx
        } else {
            left_idx
        }
    } else if comp(left, right) > 0 {
        left_idx
    } else if comp(mid, right) > 0 {
        right_idx
    } else {
        mid_idx
    }
}
