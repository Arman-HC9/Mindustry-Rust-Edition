// port of: Arc-160.8/arc-core/src/arc/util/Timer.java

//! Executes tasks in the future on the main loop thread.
//! @author Nathan Sweet
//!
//! Port notes:
//! - As in Java, a single "Timer" thread tracks the schedules of every [`Timer`] and posts due tasks to the application, which
//!   runs them on the main thread. Java's monitors become mutexes: the thread lock (`threadLock`) guards the timer thread's
//!   state, each timer guards its task list, each task its schedule (always locked in that order).
//! - A task's body is a main-thread closure (`Fn()`, not `Send`): it is only called by the main loop, through the posted
//!   runnable. If the last reference to a task is dropped on the timer thread, its closure is leaked rather than dropped off
//!   the main thread.
//! - The timer's task list is an unordered `Seq` in Java: removals swap the last task in, reproduced here.
//!
//! - `Core.app` is a main-thread slot: the timer thread posts through its thread-safe side (`Core::app_post`, captured by each
//!   task as an [`AppPoster`]) and reads `Core.app.isDesktop()` through `Core::app_type`. The timer thread's application
//!   listener (`Core.app.addListener(this)`, `removeListener`) is added/removed on the main loop through a post.
//! - As in Java, the timer thread is replaced when `Core.files` changes (a new application in the same process).

use std::rc::Rc;
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard};
use std::thread::ThreadId;
use std::time::Duration;

use std::cell::RefCell;

use crate::application::{AppPoster, ApplicationType};
use crate::application_listener::{ApplicationListener, ListenerRef};
use crate::core::{Core, APP_POSTER};
use crate::util::time::Time;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn now_millis() -> i64 {
    Time::fixed_millis().unwrap_or_else(|| Time::nanos() / 1000000)
}

/// `Core.app.isDesktop()`
fn app_is_desktop() -> bool {
    Core::app_type().is_none_or(|t| t == ApplicationType::desktop)
}

/// A main-thread closure that may be referenced (not called) from other threads.
struct MainThreadFn {
    owner: ThreadId,
    f: Option<Rc<dyn Fn()>>,
}

// SAFETY: the closure is only called (`call`) and dropped on its owner thread; elsewhere it is leaked (see Drop).
unsafe impl Send for MainThreadFn {}
unsafe impl Sync for MainThreadFn {}

impl MainThreadFn {
    fn call(&self) {
        assert!(std::thread::current().id() == self.owner, "Timer.Task run off the main thread");
        if let Some(f) = &self.f {
            f();
        }
    }
}

impl Drop for MainThreadFn {
    fn drop(&mut self) {
        if std::thread::current().id() != self.owner {
            std::mem::forget(self.f.take());
        }
    }
}

struct TaskState {
    execute_time_millis: i64,
    interval_millis: i64,
    repeat_count: i32,
    timer: Option<Timer>,
}

struct TaskInner {
    app: AppPoster,
    state: Mutex<TaskState>,
    run: MainThreadFn,
}

/// Runnable that can be scheduled on a [`Timer`]. Cloning shares the task (Java reference).
#[derive(Clone)]
pub struct Task(Arc<TaskInner>);

impl Task {
    /// A task running `run` on the main thread. Captures the application (`Core.app`) like the Java constructor.
    /// If this is the last time the task will be ran or the task is first cancelled, it may be scheduled again in `run`.
    pub fn new(run: impl Fn() + 'static) -> Task {
        let app = match APP_POSTER.read().unwrap().as_ref() {
            Some((p, _)) => p.clone(),
            None => panic!("IllegalStateException: Core.app not available."),
        };
        Task(Arc::new(TaskInner {
            app,
            state: Mutex::new(TaskState { execute_time_millis: 0, interval_millis: 0, repeat_count: 0, timer: None }),
            run: MainThreadFn { owner: std::thread::current().id(), f: Some(Rc::new(run)) },
        }))
    }

    /// `run()`: runs the task body now (main thread).
    pub fn run(&self) {
        self.0.run.call();
    }

    pub fn ptr_eq(&self, other: &Task) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Cancels the task. It will not be executed until it is scheduled again. This method can be called at any time.
    pub fn cancel(&self) {
        let timer = lock(&self.0.state).timer.clone();
        match timer {
            Some(timer) => {
                let mut tasks = lock(&timer.0.tasks);
                let mut st = lock(&self.0.state);
                st.execute_time_millis = 0;
                st.timer = None;
                if let Some(i) = tasks.iter().position(|t| t.ptr_eq(self)) {
                    tasks.swap_remove(i);
                }
            }
            None => {
                let mut st = lock(&self.0.state);
                st.execute_time_millis = 0;
                st.timer = None;
            }
        }
    }

    /// Returns true if this task is scheduled to be executed in the future by a timer. The execution time may be reached at any
    /// time after calling this method, which may change the scheduled state.
    pub fn is_scheduled(&self) -> bool {
        lock(&self.0.state).timer.is_some()
    }

    /// Returns the time in milliseconds when this task will be executed next.
    pub fn get_execute_time_millis(&self) -> i64 {
        lock(&self.0.state).execute_time_millis
    }
}

struct TimerInner {
    tasks: Mutex<Vec<Task>>,
}

/// Executes tasks in the future on the main loop thread. Cloning shares the timer (Java reference).
#[derive(Clone)]
pub struct Timer(Arc<TimerInner>);

/// The timer thread (`TimerThread`), guarded by `threadLock`.
struct TimerThreadState {
    id: u64,
    /// `Core.files` when the thread was created (identity).
    files: Option<usize>,
    instances: Vec<Timer>,
    instance: Option<Timer>,
    pause_millis: i64,
}

struct ThreadSlot {
    thread: Option<TimerThreadState>,
    next_id: u64,
}

/// `threadLock` and its monitor.
static THREAD_LOCK: LazyLock<(Mutex<ThreadSlot>, Condvar)> =
    LazyLock::new(|| (Mutex::new(ThreadSlot { thread: None, next_id: 1 }), Condvar::new()));

/// `thread()`: the current timer thread, started if needed.
fn thread(slot: &mut ThreadSlot) -> &mut TimerThreadState {
    let files = Core::files_id();
    if slot.thread.as_ref().is_none_or(|t| t.files != files) {
        if let Some(old) = slot.thread.as_ref().map(|t| t.id) {
            dispose_locked(slot, old);
        }
        let id = slot.next_id;
        slot.next_id += 1;
        let mut state = TimerThreadState { id, files, instances: Vec::with_capacity(1), instance: None, pause_millis: 0 };
        // Core.app.addListener(this)
        Core::app_post(Box::new(move || {
            let listener: ListenerRef = Rc::new(RefCell::new(TimerThreadListener { id }));
            if Core::has_app() {
                LISTENERS.with(|l| l.borrow_mut().push((id, listener.clone())));
                Core::app().add_listener(listener);
            }
        }));
        resume_locked(&mut state);
        slot.thread = Some(state);
        std::thread::Builder::new()
            .name("Timer".into())
            .spawn(move || timer_thread_run(id))
            .expect("OutOfMemoryError: unable to create native thread");
    }
    slot.thread.as_mut().unwrap()
}

fn resume_locked(state: &mut TimerThreadState) {
    if app_is_desktop() {
        return;
    }
    let delay_millis = now_millis() - state.pause_millis;
    for t in &state.instances {
        t.delay(delay_millis);
    }
    state.pause_millis = 0;
}

fn timer_thread_run(id: u64) {
    let (m, cv) = &*THREAD_LOCK;
    let mut slot = lock(m);
    loop {
        if slot.thread.as_ref().is_none_or(|t| t.id != id || t.files != Core::files_id()) {
            break;
        }

        let mut wait_millis: i64 = 5000;
        let state = slot.thread.as_ref().unwrap();
        if state.pause_millis == 0 && Time::fixed_millis().is_none() {
            let time_millis = now_millis();
            for t in &state.instances {
                wait_millis = t.update(time_millis, wait_millis);
            }
        }

        if slot.thread.as_ref().is_none_or(|t| t.id != id || t.files != Core::files_id()) {
            break;
        }

        if wait_millis > 0 {
            slot = cv.wait_timeout(slot, Duration::from_millis(wait_millis as u64)).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
    dispose_locked(&mut slot, id);
    cv.notify_all();
}

/// `TimerThread.dispose()` (OK to call multiple times).
fn dispose_locked(slot: &mut ThreadSlot, id: u64) {
    if slot.thread.as_ref().is_some_and(|t| t.id == id) {
        slot.thread = None;
    }
    // Core.app.removeListener(this)
    Core::app_post(Box::new(move || {
        let removed = LISTENERS.with(|l| {
            let mut l = l.borrow_mut();
            l.iter().position(|(i, _)| *i == id).map(|p| l.remove(p).1)
        });
        if let (Some(listener), true) = (removed, Core::has_app()) {
            Core::app().remove_listener(listener);
        }
    }));
}

thread_local! {
    /// The application listeners of timer threads (main thread), by thread id.
    static LISTENERS: RefCell<Vec<(u64, ListenerRef)>> = const { RefCell::new(Vec::new()) };
}

/// The `ApplicationListener` side of `TimerThread`.
struct TimerThreadListener {
    id: u64,
}

impl ApplicationListener for TimerThreadListener {
    fn pause(&mut self) {
        Timer::thread_pause(self.id);
    }

    fn resume(&mut self) {
        Timer::thread_resume(self.id);
    }

    /// OK to call multiple times.
    fn dispose(&mut self) {
        let (m, cv) = &*THREAD_LOCK;
        let mut slot = lock(m);
        if let Some(th) = slot.thread.as_mut().filter(|t| t.id == self.id) {
            th.instances.clear();
        }
        dispose_locked(&mut slot, self.id);
        cv.notify_all();
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

impl Timer {
    /// `new Timer()`: a started timer.
    pub fn new() -> Timer {
        let t = Timer(Arc::new(TimerInner { tasks: Mutex::new(Vec::with_capacity(8)) }));
        t.start();
        t
    }

    pub fn ptr_eq(&self, other: &Timer) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Timer instance singleton for general application wide usage. Static methods on `Timer` make convenient use of this
    /// instance.
    pub fn instance() -> Timer {
        let (m, cv) = &*THREAD_LOCK;
        let mut slot = lock(m);
        let th = thread(&mut slot);
        if let Some(i) = &th.instance {
            return i.clone();
        }
        let t = Timer(Arc::new(TimerInner { tasks: Mutex::new(Vec::with_capacity(8)) }));
        Self::start_locked(&t, &mut slot);
        cv.notify_all();
        thread(&mut slot).instance = Some(t.clone());
        t
    }

    /// `post(Task task)`: schedules a task on `instance`.
    pub fn post(task: &Task) -> Task {
        Self::instance().post_task(task)
    }

    /// `schedule(Task task, float delaySeconds)`
    pub fn schedule(task: &Task, delay_seconds: f32) -> Task {
        Self::instance().schedule_task(task, delay_seconds)
    }

    /// `schedule(Task task, float delaySeconds, float intervalSeconds)`
    pub fn schedule_interval(task: &Task, delay_seconds: f32, interval_seconds: f32) -> Task {
        Self::instance().schedule_task_interval(task, delay_seconds, interval_seconds)
    }

    /// `schedule(Task task, float delaySeconds, float intervalSeconds, int repeatCount)`
    pub fn schedule_repeat(task: &Task, delay_seconds: f32, interval_seconds: f32, repeat_count: i32) -> Task {
        Self::instance().schedule_task_repeat(task, delay_seconds, interval_seconds, repeat_count)
    }

    /// `schedule(Runnable task, float delaySeconds)`
    pub fn schedule_runnable(task: impl Fn() + 'static, delay_seconds: f32) -> Task {
        Self::instance().schedule_task(&Task::new(task), delay_seconds)
    }

    /// `schedule(Runnable task, float delaySeconds, float intervalSeconds)`
    pub fn schedule_runnable_interval(task: impl Fn() + 'static, delay_seconds: f32, interval_seconds: f32) -> Task {
        Self::instance().schedule_task_interval(&Task::new(task), delay_seconds, interval_seconds)
    }

    /// `schedule(Runnable task, float delaySeconds, float intervalSeconds, int repeatCount)`
    pub fn schedule_runnable_repeat(task: impl Fn() + 'static, delay_seconds: f32, interval_seconds: f32, repeat_count: i32) -> Task {
        Self::instance().schedule_task_repeat(&Task::new(task), delay_seconds, interval_seconds, repeat_count)
    }

    /// Schedules a task to occur once as soon as possible, but not sooner than the start of the next frame.
    pub fn post_task(&self, task: &Task) -> Task {
        self.schedule_task_repeat(task, 0.0, 0.0, 0)
    }

    /// Schedules a task to occur once after the specified delay.
    pub fn schedule_task(&self, task: &Task, delay_seconds: f32) -> Task {
        self.schedule_task_repeat(task, delay_seconds, 0.0, 0)
    }

    /// Schedules a task to occur once after the specified delay and then repeatedly at the specified interval until cancelled.
    pub fn schedule_task_interval(&self, task: &Task, delay_seconds: f32, interval_seconds: f32) -> Task {
        self.schedule_task_repeat(task, delay_seconds, interval_seconds, -1)
    }

    /// Schedules a task to occur once after the specified delay and then a number of additional times at the specified interval.
    /// `repeat_count`: if negative, the task will repeat forever.
    pub fn schedule_task_repeat(&self, task: &Task, delay_seconds: f32, interval_seconds: f32, repeat_count: i32) -> Task {
        {
            let mut tasks = lock(&self.0.tasks);
            let mut st = lock(&task.0.state);
            if st.timer.is_some() {
                panic!("IllegalArgumentException: The same task may not be scheduled twice.");
            }
            st.timer = Some(self.clone());
            st.execute_time_millis = now_millis().wrapping_add((delay_seconds * 1000.0) as i64);
            st.interval_millis = (interval_seconds * 1000.0) as i64;
            st.repeat_count = repeat_count;
            tasks.push(task.clone());
        }
        let (m, cv) = &*THREAD_LOCK;
        let _g = lock(m);
        cv.notify_all();
        task.clone()
    }

    /// Stops the timer, tasks will not be executed and time that passes will not be applied to the task delays.
    pub fn stop(&self) {
        let (m, _) = &*THREAD_LOCK;
        let mut slot = lock(m);
        let th = thread(&mut slot);
        if let Some(i) = th.instances.iter().position(|t| t.ptr_eq(self)) {
            th.instances.remove(i);
        }
    }

    /// Starts the timer if it was stopped.
    pub fn start(&self) {
        let (m, cv) = &*THREAD_LOCK;
        let mut slot = lock(m);
        Self::start_locked(self, &mut slot);
        cv.notify_all();
    }

    fn start_locked(this: &Timer, slot: &mut ThreadSlot) {
        let th = thread(slot);
        if th.instances.iter().any(|t| t.ptr_eq(this)) {
            return;
        }
        th.instances.push(this.clone());
    }

    /// Cancels all tasks.
    pub fn clear(&self) {
        let mut tasks = lock(&self.0.tasks);
        for task in tasks.iter() {
            let mut st = lock(&task.0.state);
            st.execute_time_millis = 0;
            st.timer = None;
        }
        tasks.clear();
    }

    /// Returns true if the timer has no tasks in the queue. Note that this can change at any time.
    pub fn is_empty(&self) -> bool {
        lock(&self.0.tasks).is_empty()
    }

    /// Posts the due tasks to the application and returns the time to wait before the next one is due.
    fn update(&self, time_millis: i64, mut wait_millis: i64) -> i64 {
        let mut tasks = lock(&self.0.tasks);
        let mut i = 0usize;
        let mut n = tasks.len();
        while i < n {
            let task = tasks[i].clone();
            let mut st = lock(&task.0.state);
            if st.execute_time_millis > time_millis {
                wait_millis = wait_millis.min(st.execute_time_millis - time_millis);
                i += 1;
                continue;
            }
            if st.repeat_count == 0 {
                st.timer = None;
                tasks.swap_remove(i);
                n -= 1;
            } else {
                st.execute_time_millis = time_millis.wrapping_add(st.interval_millis);
                wait_millis = wait_millis.min(st.interval_millis);
                if st.repeat_count > 0 {
                    st.repeat_count -= 1;
                }
                i += 1;
            }
            drop(st);
            let app = task.0.app.clone();
            app(Box::new(move || task.run()));
        }
        wait_millis
    }

    /// With the clock of [`Time::set_fixed_millis`] the thread does nothing: this posts the due tasks, once for each frame (scripted runs, no Java equivalent).
    pub fn step() {
        let slot = lock(&THREAD_LOCK.0);
        for t in slot.thread.iter().flat_map(|t| &t.instances) {
            t.update(now_millis(), 5000);
        }
    }

    /// Adds the specified delay to all tasks.
    pub fn delay(&self, delay_millis: i64) {
        let tasks = lock(&self.0.tasks);
        for task in tasks.iter() {
            let mut st = lock(&task.0.state);
            st.execute_time_millis = st.execute_time_millis.wrapping_add(delay_millis);
        }
    }

    /// `TimerThread.pause()` (application listener): tasks stop running while the application is paused (not on desktop).
    fn thread_pause(id: u64) {
        //allow tasks to run in the background on desktop
        if app_is_desktop() {
            return;
        }
        let (m, cv) = &*THREAD_LOCK;
        let mut slot = lock(m);
        if let Some(th) = slot.thread.as_mut().filter(|t| t.id == id) {
            th.pause_millis = now_millis();
        }
        cv.notify_all();
    }

    /// `TimerThread.resume()` (application listener): the paused time is added to every task delay.
    fn thread_resume(id: u64) {
        if app_is_desktop() {
            return;
        }
        let (m, cv) = &*THREAD_LOCK;
        let mut slot = lock(m);
        if let Some(th) = slot.thread.as_mut().filter(|t| t.id == id) {
            resume_locked(th);
        }
        cv.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::mpsc;

    #[test]
    fn schedules_on_main_loop() {
        let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        let tx = Mutex::new(tx);
        Core::set_app_poster(Some((Arc::new(move |r| lock(&tx).send(r).unwrap()), ApplicationType::desktop)));
        let count = Rc::new(Cell::new(0));
        let c = count.clone();
        let once = Timer::schedule_runnable(move || c.set(c.get() + 1), 0.01);
        let c2 = count.clone();
        let rep = Timer::schedule_runnable_repeat(move || c2.set(c2.get() + 10), 0.0, 0.01, 2);
        let cancelled = Timer::schedule_runnable(|| panic!("cancelled task ran"), 0.05);
        cancelled.cancel();
        assert!(!cancelled.is_scheduled());
        // 1 + 3 task runs (plus the timer thread's listener registration when it starts here)
        while count.get() < 31 {
            let r = rx.recv_timeout(Duration::from_secs(5)).expect("timer did not post");
            r();
        }
        assert_eq!(count.get(), 31);
        assert!(!once.is_scheduled() && !rep.is_scheduled());
        let t = Task::new(|| {});
        let timer = Timer::new();
        timer.schedule_task(&t, 100.0);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| timer.schedule_task(&t, 1.0)));
        assert!(r.is_err());
        assert!(!timer.is_empty());
        timer.clear();
        assert!(timer.is_empty() && !t.is_scheduled());
        timer.stop();
        std::thread::sleep(Duration::from_millis(100));
        assert!(rx.try_recv().is_err());
    }
}
