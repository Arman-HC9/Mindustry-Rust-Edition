// port of: Mindustry-160.8/core/src/mindustry/logic/LogicScript.java

use arc_core::util::time::Time;

use crate::logic::l_assembler::LAssembler;
use crate::logic::l_executor::LExecutor;

// TODO: this isn't used in the game yet
/// `LogicScript`
pub struct LogicScript {
    /// Timeout in milliseconds. 0 = default timeout.
    timeout: i32,
    executor: LExecutor,
    reset_vars: bool,
    script: String,
}

impl LogicScript {
    pub const defaultTimeoutMs: i32 = 200;
    pub const maxTimeoutMs: i32 = 2000;

    /// `LogicScript(String script)`
    pub fn new(script: &str) -> LogicScript {
        let mut executor = LExecutor::new();
        let assembler = LAssembler::assemble(script, true);
        executor.load(&assembler);
        LogicScript { timeout: 0, executor, reset_vars: false, script: script.to_string() }
    }

    /// `LogicScript()`
    #[allow(dead_code)]
    fn empty() -> LogicScript {
        LogicScript { timeout: 0, executor: LExecutor::new(), reset_vars: false, script: String::new() }
    }

    /// `script`
    pub fn script(&self) -> &str {
        &self.script
    }

    /// Runs the script once. It does not loop. Execution time is limited.
    /// `run()`
    pub fn run(&mut self) {
        // reset every variable to null at the start of execution.
        if self.reset_vars {
            for v in &self.executor.vars {
                let mut v = v.borrow_mut();
                v.isobj = true;
                v.objval = None;
            }
        }

        let counter = self.executor.counter.clone().expect("counter");
        counter.borrow_mut().setnum(0.0);
        let ms = Time::millis();
        let mut time_check = 0;
        let timeout = if self.timeout <= 0 { Self::defaultTimeoutMs } else { self.timeout };

        loop {
            let n = counter.borrow().numval;
            if !(n >= 0.0 && n < self.executor.instructions.len() as f64 && !self.executor.stop) {
                break;
            }
            let current = {
                let mut c = counter.borrow_mut();
                c.isobj = false;
                let i = c.numval as usize;
                c.numval += 1.0;
                self.executor.instructions[i].clone()
            };
            current.run(&mut self.executor);

            // don't spam millisecond check calls as they can be expensive
            time_check += 1;
            if time_check >= 100 {
                time_check = 0;
                if Time::time_since_millis(ms) > timeout as i64 {
                    // TODO: warn about a timeout in the console, this should not happen.
                    break;
                }
            }
        }
    }
}
