// port of: Arc-160.8/arc-core/src/arc/audio/AudioSource.java

//! A source of audio (sound, music or bus) backed by a native handle.
//!
//! Port notes: sources are shared between threads (sounds load lazily on `Core.executor`), so the fields are atomics in
//! [`AudioSourceBase`]; the abstract class is that base plus the trait [`AudioSource`].

use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};

use super::audio_filter::AudioFilter;
use super::soloud::Soloud;
use crate::core::Core;
use crate::rt::concurrent::AtomicF32;

#[derive(Debug, Default)]
pub struct AudioSourceBase {
    pub handle: AtomicI64,
    pub max_concurrent: AtomicI32,
    pub concurrent_group: AtomicI32,
    pub min_interrupt_absolute: AtomicF32,
    pub min_interrupt_fraction: AtomicF32,
    pub priority: AtomicF32,
}

impl AudioSourceBase {
    pub fn handle(&self) -> i64 {
        self.handle.load(Ordering::Relaxed)
    }

    pub fn set_handle(&self, handle: i64) {
        self.handle.store(handle, Ordering::Relaxed);
    }
}

pub trait AudioSource: Send + Sync {
    fn source(&self) -> &AudioSourceBase;

    fn get_length(&self) -> f32;

    fn handle(&self) -> i64 {
        self.source().handle()
    }

    fn valid(&self) -> bool {
        self.handle() != 0
    }

    /// `setFilter(int index, @Nullable AudioFilter filter)`
    fn set_filter_index(&self, index: i32, filter: Option<&AudioFilter>) {
        if self.handle() == 0 {
            return;
        }
        Soloud::source_filter(self.handle(), index, filter.map_or(0, |f| f.handle));
    }

    /// `setFilter(@Nullable AudioFilter filter)`
    fn set_filter(&self, filter: Option<&AudioFilter>) {
        self.set_filter_index(0, filter);
    }

    fn set_params_after_load(&self) {
        let s = self.source();
        if s.priority.get() != 0.0 {
            self.set_priority(s.priority.get());
        }
        if s.max_concurrent.load(Ordering::Relaxed) != 0 {
            self.set_max_concurrent(s.max_concurrent.load(Ordering::Relaxed));
        }
        if s.concurrent_group.load(Ordering::Relaxed) != 0 {
            self.set_concurrent_group(s.concurrent_group.load(Ordering::Relaxed));
        }
        if s.min_interrupt_fraction.get() != 0.0 {
            self.set_min_concurrent_interrupt_fraction(s.min_interrupt_absolute.get(), s.min_interrupt_fraction.get());
        } else if s.min_interrupt_absolute.get() != 0.0 {
            self.set_min_concurrent_interrupt(s.min_interrupt_absolute.get());
        }
    }

    fn set_priority(&self, priority: f32) {
        self.source().priority.set(priority);
        if self.handle() == 0 {
            return;
        }
        Soloud::source_priority(self.handle(), priority);
    }

    fn set_max_concurrent(&self, max: i32) {
        self.source().max_concurrent.store(max, Ordering::Relaxed);
        if self.handle() == 0 {
            return;
        }
        Soloud::source_max_concurrent(self.handle(), max);
    }

    fn set_concurrent_group(&self, group: i32) {
        self.source().concurrent_group.store(group, Ordering::Relaxed);
        if self.handle() == 0 {
            return;
        }
        Soloud::source_concurrent_group(self.handle(), group);
    }

    /// Sets the minimum time that a sound needs to be playing before it can be interrupted by another of the same type.
    fn set_min_concurrent_interrupt(&self, seconds: f32) {
        self.source().min_interrupt_absolute.set(seconds);
        self.source().min_interrupt_fraction.set(0.0);
        if self.handle() == 0 {
            return;
        }
        Soloud::source_min_concurrent_interrupt(self.handle(), seconds);
    }

    /// Sets the minimum time that a sound needs to be playing before it can be interrupted by another of the same type, as a
    /// fraction of its length, with an absolute minimum.
    fn set_min_concurrent_interrupt_fraction(&self, min: f32, fraction: f32) {
        self.source().min_interrupt_fraction.set(fraction);
        self.source().min_interrupt_absolute.set(min);
        if self.handle() == 0 {
            return;
        }
        Soloud::source_min_concurrent_interrupt(self.handle(), min.min(self.get_length() * fraction));
    }

    fn count_playing(&self) -> i32
    where
        Self: Sized,
    {
        if self.handle() == 0 {
            return 0;
        }
        Core::audio().count_playing(self)
    }

    fn set_single_instance(&self, single_instance: bool) {
        if self.handle() == 0 || !Core::audio().initialized() {
            return;
        }
        Soloud::source_single_instance(self.handle(), single_instance);
    }

    fn stop(&self) {
        self.stop_base();
    }

    /// `AudioSource.stop` (the `super` implementation).
    fn stop_base(&self) {
        if self.handle() == 0 {
            return;
        }
        Soloud::source_stop(self.handle());
    }

    fn is_lazy(&self) -> bool {
        false
    }

    fn dispose(&self) {
        if self.handle() != 0 {
            Soloud::source_destroy(self.handle());
        }
        self.source().set_handle(0);
    }
}
