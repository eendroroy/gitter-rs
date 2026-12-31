use crate::program::end_all;
use crate::status_line;
use std::fmt::Arguments;
use std::io::{self, Write};

/// Prints to standard output like the macro of the same name in `anstream`, which takes the color
/// out where it is not wanted. That one panics if the output cannot be written, this one exits with
/// a message.
#[macro_export]
macro_rules! println {
    () => {
        $crate::macros::print_stdout(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::macros::print_stdout(format_args!("{}\n", format_args!($($arg)*)))
    };
}

/// `println!` without a line break at the end.
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::macros::print_stdout(format_args!($($arg)*))
    };
}

/// `println!` for standard error. If that cannot be written, there is no place left to say so.
#[macro_export]
macro_rules! eprintln {
    () => {
        $crate::macros::print_stderr(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::macros::print_stderr(format_args!("{}\n", format_args!($($arg)*)))
    };
}

/// For `println!` and `print!`.
pub fn print_stdout(text: Arguments) {
    status_line::clear();
    let mut stdout = anstream::stdout();
    let result = stdout.write_fmt(text).and_then(|()| stdout.flush());
    result.unwrap_or_else(|e| cannot_print(&e));
}

/// For `eprintln!`.
pub fn print_stderr(text: Arguments) {
    status_line::clear();
    let _ = anstream::stderr().write_fmt(text);
}

/// Exits, for example because the disk is full. The commands that still run are asked to end, as
/// nobody would see what they did.
pub fn cannot_print(error: &io::Error) -> ! {
    end_all();
    crate::print_error!("cannot print the output: {}", crate::style::reason(error));
    std::process::exit(1)
}

#[macro_export]
macro_rules! print_error {
    () => {
        use $crate::style::ERROR;
        $crate::eprintln!("{}", *ERROR);
    };
    ($($arg:tt)*) => {
        use $crate::style::ERROR;
        $crate::eprintln!("{}{}", *ERROR, format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! print_warn {
    () => {
        use $crate::style::WARN;
        $crate::eprintln!("{}", *WARN);
    };
    ($($arg:tt)*) => {
        use $crate::style::WARN;
        $crate::eprintln!("{}{}", *WARN, format_args!($($arg)*));
    };
}
