// port of: Arc-160.8/arc-core/src/arc/util/CommandHandler.java

//! Parses command syntax.
//!
//! Port notes: the Java handler passes an untyped `Object params` to `CommandRunner<T>`, each handler being used with a
//! single parameter type (`Player` for client commands, nothing for server commands); here the handler is generic over that
//! type `P` and runners receive `Option<&P>` (`null` → `None`). Commands are shared (`Rc<Command>`) between the lookup map
//! and the ordered list, as in Java; removal from the ordered list is by identity.

use std::rc::Rc;

use crate::struct_::object_map::ObjectMap;
use crate::struct_::seq::Seq;

/// `CommandRunner<T>`: `void accept(String[] args, T parameter)`.
pub type CommandRunner<P> = Rc<dyn Fn(&[String], Option<&P>)>;

pub struct CommandHandler<P: 'static = ()> {
    pub prefix: String,
    commands: ObjectMap<String, Rc<Command<P>>>,
    ordered_commands: Seq<Rc<Command<P>>>,
}

/// Java `String.split(" ")` on a literal single-character separator: trailing empty strings are removed.
fn java_split_space(s: &str) -> Vec<&str> {
    if s.is_empty() {
        return vec![""];
    }
    let mut parts: Vec<&str> = s.split(' ').collect();
    while parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts
}

impl<P: 'static> CommandHandler<P> {
    /// Creates a command handler with a specific command prefix.
    pub fn new(prefix: &str) -> Self {
        CommandHandler { prefix: prefix.to_string(), commands: ObjectMap::new(), ordered_commands: Seq::new() }
    }

    pub fn set_prefix(&mut self, prefix: &str) {
        self.prefix = prefix.to_string();
    }

    pub fn get_prefix(&self) -> &str {
        &self.prefix
    }

    /// `handleMessage(String message)`: handles a message with no additional parameters.
    pub fn handle_message(&self, message: Option<&str>) -> CommandResponse<P> {
        self.handle_message_params(message, None)
    }

    /// `handleMessage(String message, Object params)`: handles a message with optional extra parameters. Runs the command if
    /// successful.
    /// Returns a response detailing whether or not the command was handled, and what went wrong, if applicable.
    pub fn handle_message_params(&self, message: Option<&str>, params: Option<&P>) -> CommandResponse<P> {
        let message = match message {
            Some(m) if m.starts_with(self.prefix.as_str()) => m,
            _ => return CommandResponse::new(ResponseType::noCommand, None, None),
        };

        let message = &message[self.prefix.len()..];

        let commandstr: &str = match message.find(' ') {
            Some(i) => &message[..i],
            None => message,
        };
        let mut argstr: &str = if message.contains(' ') { &message[commandstr.len() + 1..] } else { "" };

        let mut result: Vec<String> = Vec::new();

        let command = self.commands.get(&commandstr.to_string()).cloned();

        if let Some(command) = command {
            let mut index = 0usize;
            let mut satisfied = false;
            let params_len = command.params.len();

            loop {
                if index >= params_len && !argstr.is_empty() {
                    return CommandResponse::new(ResponseType::manyArguments, Some(command), Some(commandstr.to_string()));
                } else if argstr.is_empty() {
                    break;
                }

                if command.params[index].optional || index >= params_len - 1 || command.params[index + 1].optional {
                    satisfied = true;
                }

                if command.params[index].variadic {
                    result.push(argstr.to_string());
                    break;
                }

                match argstr.find(' ') {
                    None => {
                        if !satisfied {
                            return CommandResponse::new(ResponseType::fewArguments, Some(command), Some(commandstr.to_string()));
                        }
                        result.push(argstr.to_string());
                        break;
                    }
                    Some(next) => {
                        let arg = &argstr[..next];
                        argstr = &argstr[arg.len() + 1..];
                        result.push(arg.to_string());
                    }
                }

                index += 1;
            }

            if !satisfied && params_len > 0 && !command.params[0].optional {
                return CommandResponse::new(ResponseType::fewArguments, Some(command), Some(commandstr.to_string()));
            }

            (command.runner)(&result, params);

            CommandResponse::new(ResponseType::valid, Some(command), Some(commandstr.to_string()))
        } else {
            CommandResponse::new(ResponseType::unknownCommand, None, Some(commandstr.to_string()))
        }
    }

    pub fn remove_command(&mut self, text: &str) {
        let key = text.to_string();
        let Some(c) = self.commands.get(&key).cloned() else { return };
        self.commands.remove(&key);
        self.ordered_commands.remove_by(|x| Rc::ptr_eq(x, &c));
    }

    /// `register(String text, String description, CommandRunner<T> runner)`: a command which handles a zero-sized list of
    /// arguments and one parameter.
    pub fn register(&mut self, text: &str, description: &str, runner: impl Fn(&[String], Option<&P>) + 'static) -> Rc<Command<P>> {
        self.register_params(text, "", description, runner)
    }

    /// `register(String text, String params, String description, CommandRunner<T> runner)`: registers a command which handles
    /// a list of arguments and one handler-specific parameter.
    ///
    /// Parameter syntax is as follows:
    /// `<mandatory-arg-1> <mandatory-arg-2> ... <mandatory-arg-n> [optional-arg-1] [optional-arg-2]`
    /// Angle brackets indicate mandatory arguments. Square brackets to indicate optional arguments.
    /// All mandatory arguments must come before optional arguments. Arg names must not have spaces in them.
    /// You may also use the `...` syntax after the arg name to designate that everything after it will not be split into extra
    /// arguments. There may only be one such argument, and it must be at the end. For example, the syntax
    /// `<arg1> [arg2...]` will require a first argument, and then take any text after that and put it in the second argument,
    /// optionally.
    pub fn register_params(
        &mut self,
        text: &str,
        params: &str,
        description: &str,
        runner: impl Fn(&[String], Option<&P>) + 'static,
    ) -> Rc<Command<P>> {
        //remove previously registered commands
        self.ordered_commands.remove_by(|c| c.text == text);

        let cmd = Rc::new(Command::new(text, params, description, Rc::new(runner)));
        self.commands.put(text.to_string(), cmd.clone());
        self.ordered_commands.add(cmd.clone());
        cmd
    }

    /// `register(String text, String description, Cons<String[]> runner)`
    pub fn register_args(&mut self, text: &str, description: &str, runner: impl Fn(&[String]) + 'static) -> Rc<Command<P>> {
        self.register(text, description, move |args, _p| runner(args))
    }

    /// `register(String text, String params, String description, Cons<String[]> runner)`
    pub fn register_params_args(
        &mut self,
        text: &str,
        params: &str,
        description: &str,
        runner: impl Fn(&[String]) + 'static,
    ) -> Rc<Command<P>> {
        self.register_params(text, params, description, move |args, _p| runner(args))
    }

    pub fn get_command_list(&self) -> &Seq<Rc<Command<P>>> {
        &self.ordered_commands
    }
}

crate::java_enum! {
    pub enum ResponseType {
        noCommand,
        unknownCommand,
        fewArguments,
        manyArguments,
        valid,
    }
}

pub struct Command<P: 'static = ()> {
    pub text: String,
    pub param_text: String,
    pub description: String,
    pub params: Vec<CommandParam>,
    runner: CommandRunner<P>,
}

impl<P: 'static> Command<P> {
    /// Panics with `IllegalArgumentException` on malformed parameter text, like the Java constructor.
    pub fn new(text: &str, param_text: &str, description: &str, runner: CommandRunner<P>) -> Self {
        let psplit = java_split_space(param_text);
        let params = if param_text.is_empty() {
            Vec::new()
        } else {
            let n = psplit.len();
            let mut params = Vec::with_capacity(n);

            let mut had_optional = false;

            for (i, &param) in psplit.iter().enumerate() {
                let chars: Vec<char> = param.chars().collect();
                if crate::rt::java::str_len(param) <= 2 {
                    panic!("IllegalArgumentException: Malformed param '{param}'");
                }

                let l = chars[0];
                let r = chars[chars.len() - 1];
                let optional;
                let mut variadic = false;

                if l == '<' && r == '>' {
                    if had_optional {
                        panic!("IllegalArgumentException: Can't have non-optional param after optional param!");
                    }
                    optional = false;
                } else if l == '[' && r == ']' {
                    optional = true;
                } else {
                    panic!("IllegalArgumentException: Malformed param '{param}'");
                }

                if optional {
                    had_optional = true;
                }

                let mut fname = &param[1..param.len() - 1];
                if fname.ends_with("...") {
                    if i != n - 1 {
                        panic!("IllegalArgumentException: A variadic parameter should be the last parameter!");
                    }

                    fname = &fname[..fname.len() - 3];
                    variadic = true;
                }

                params.push(CommandParam::new(fname, optional, variadic));
            }
            params
        };

        Command {
            text: text.to_string(),
            param_text: param_text.to_string(),
            description: description.to_string(),
            params,
            runner,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandParam {
    pub name: String,
    pub optional: bool,
    pub variadic: bool,
}

impl CommandParam {
    pub fn new(name: &str, optional: bool, variadic: bool) -> Self {
        CommandParam { name: name.to_string(), optional, variadic }
    }
}

pub struct CommandResponse<P: 'static = ()> {
    pub type_: ResponseType,
    pub command: Option<Rc<Command<P>>>,
    pub run_command: Option<String>,
}

impl<P: 'static> CommandResponse<P> {
    pub fn new(type_: ResponseType, command: Option<Rc<Command<P>>>, run_command: Option<String>) -> Self {
        CommandResponse { type_, command, run_command }
    }
}
