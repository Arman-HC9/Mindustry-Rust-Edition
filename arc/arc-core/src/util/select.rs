// port of: Arc-160.8/arc-core/src/arc/util/Select.java

//! Selects the kth ranked element (1 = lowest) without fully sorting.

use super::quick_select::QuickSelect;

pub struct Select {
    quick_select: Option<QuickSelect>,
}

thread_local! {
    static INSTANCE: std::cell::RefCell<Select> = const { std::cell::RefCell::new(Select { quick_select: None }) };
}

impl Select {
    /// Runs `f` on the shared instance (thread-local).
    pub fn instance<R>(f: impl FnOnce(&mut Select) -> R) -> R {
        INSTANCE.with(|s| f(&mut s.borrow_mut()))
    }

    /// Returns a reference to the kth lowest element.
    pub fn select<'a, T>(&mut self, items: &'a mut [T], comp: &dyn Fn(&T, &T) -> i32, kth_lowest: i32, size: i32) -> &'a T {
        let idx = self.select_index(items, comp, kth_lowest, size);
        &items[idx as usize]
    }

    pub fn select_index<T>(&mut self, items: &mut [T], comp: &dyn Fn(&T, &T) -> i32, kth_lowest: i32, size: i32) -> i32 {
        if size < 1 {
            panic!("ArcRuntimeException: cannot select from empty array (size < 1)");
        } else if kth_lowest > size {
            panic!("ArcRuntimeException: Kth rank is larger than size. k: {kth_lowest}, size: {size}");
        }
        if kth_lowest == 1 {
            Self::fast_min(items, comp, size)
        } else if kth_lowest == size {
            Self::fast_max(items, comp, size)
        } else {
            self.quick_select.get_or_insert_with(QuickSelect::new).select(items, comp, kth_lowest, size)
        }
    }

    fn fast_min<T>(items: &[T], comp: &dyn Fn(&T, &T) -> i32, size: i32) -> i32 {
        let mut lowest_idx = 0;
        for i in 1..size {
            if comp(&items[i as usize], &items[lowest_idx as usize]) < 0 {
                lowest_idx = i;
            }
        }
        lowest_idx
    }

    fn fast_max<T>(items: &[T], comp: &dyn Fn(&T, &T) -> i32, size: i32) -> i32 {
        let mut highest_idx = 0;
        for i in 1..size {
            if comp(&items[i as usize], &items[highest_idx as usize]) > 0 {
                highest_idx = i;
            }
        }
        highest_idx
    }
}
