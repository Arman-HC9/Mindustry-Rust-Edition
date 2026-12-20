//! Replacement for Java mutable statics (`Core.graphics`, `Vars.state`, ...).
//!
//! Arc and Mindustry are single-threaded around the main loop; worker threads only touch
//! data passed to them explicitly. `Global<T>` therefore gives unchecked shared access,
//! like a Java static field, and asserts (debug builds) that it is only used from the
//! thread that first touched it.

use std::cell::UnsafeCell;
use std::sync::OnceLock;
use std::thread::ThreadId;

pub struct Global<T> {
    value: UnsafeCell<Option<T>>,
    owner: OnceLock<ThreadId>,
    /// Java static initializer, run on first access (class initialization).
    init: Option<fn() -> T>,
}

// SAFETY: access is restricted to a single owner thread (checked in debug builds),
// mirroring how the Java code uses these statics.
unsafe impl<T> Sync for Global<T> {}

impl<T> Global<T> {
    /// A static with no initializer (Java: field starting as `null`).
    pub const fn new() -> Self {
        Self { value: UnsafeCell::new(None), owner: OnceLock::new(), init: None }
    }

    /// A static initialized on first access, like Java class initialization.
    pub const fn lazy(init: fn() -> T) -> Self {
        Self { value: UnsafeCell::new(None), owner: OnceLock::new(), init: Some(init) }
    }

    #[inline]
    fn ensure(&self) {
        unsafe {
            if (*self.value.get()).is_none() {
                if let Some(f) = self.init {
                    let v = f();
                    // the initializer may itself have set the value; first writer wins like Java <clinit>
                    if (*self.value.get()).is_none() {
                        *self.value.get() = Some(v);
                    }
                }
            }
        }
    }

    #[inline]
    fn check(&self) {
        if cfg!(debug_assertions) {
            let me = std::thread::current().id();
            let owner = *self.owner.get_or_init(|| me);
            assert!(owner == me, "Global accessed from a thread other than its owner");
        }
    }

    /// Java: `static X = value;`
    pub fn set(&self, v: T) {
        self.check();
        unsafe { *self.value.get() = Some(v) }
    }

    /// Java: `X = null;`
    pub fn clear(&self) -> Option<T> {
        self.check();
        unsafe { (*self.value.get()).take() }
    }

    pub fn is_set(&self) -> bool {
        self.check();
        self.ensure();
        unsafe { (*self.value.get()).is_some() }
    }

    /// Java: reading the static field. Panics like a NullPointerException when unset.
    #[allow(clippy::mut_from_ref)]
    #[inline]
    pub fn get(&self) -> &mut T {
        self.check();
        self.ensure();
        unsafe { (*self.value.get()).as_mut().expect("Global not initialized (Java null)") }
    }

    #[allow(clippy::mut_from_ref)]
    #[inline]
    pub fn try_get(&self) -> Option<&mut T> {
        self.check();
        self.ensure();
        unsafe { (*self.value.get()).as_mut() }
    }
}

impl<T> Default for Global<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Declares a thread-local scratch object standing for a Java `static final` temporary
/// (`Rect.tmp`, `Tmp.v1`...), reached through an accessor returning `&'static mut`.
/// Like the Java field, the object is shared: re-fetch it after any call that may also use it.
///
/// ```ignore
/// thread_temp!(pub fn tmp() -> Rect = Rect::new(0.0, 0.0, 0.0, 0.0));
/// ```
#[macro_export]
macro_rules! thread_temp {
    ($(#[$m:meta])* $vis:vis fn $name:ident() -> $T:ty = $init:expr) => {
        $(#[$m])*
        $vis fn $name() -> &'static mut $T {
            thread_local! {
                static CELL: std::cell::UnsafeCell<$T> = std::cell::UnsafeCell::new($init);
            }
            // SAFETY: thread-local storage, never shared across threads; the documented discipline
            // (no reference kept across a call that re-enters the accessor) avoids aliasing.
            CELL.with(|c| unsafe { &mut *c.get() })
        }
    };
}

/// Java `static final` fields holding instances of their own class (`public static final StatUnit blocks = new
/// StatUnit("blocks"), ...`): every instance is created at the first access to any of them, in declaration order, like
/// a Java class initializer (constructors that number their instances, `id = all.size`, keep Java's ids). Each
/// constant gets an accessor `Type::name()` returning the leaked `&'static` instance; the expressions return
/// `&'static Type`.
///
/// ```ignore
/// arc_core::java_statics! {
///     StatUnit {
///         blocks = StatUnit::new("blocks"),
///         seconds = StatUnit::new("seconds"),
///     }
/// }
/// ```
#[macro_export]
macro_rules! java_statics {
    ($ty:ident { $($(#[$m:meta])* $name:ident = $init:expr),* $(,)? }) => {
        const _: () = {
            #[allow(non_snake_case)]
            struct __Statics {
                $($name: &'static $ty,)*
            }

            static __STATICS: $crate::rt::global::Global<__Statics> = $crate::rt::global::Global::lazy(|| __Statics {
                $($name: $init,)*
            });

            #[allow(non_snake_case, dead_code)]
            impl $ty {
                $(
                    $(#[$m])*
                    pub fn $name() -> &'static $ty {
                        __STATICS.get().$name
                    }
                )*
            }
        };
    };
}
