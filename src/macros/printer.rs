#[macro_export]
macro_rules! print_error {
    () => {
        use $crate::style::ERROR;
        anstream::eprintln!("{}", *ERROR);
    };
    ($($arg:tt)*) => {
        use $crate::style::ERROR;
        anstream::eprintln!("{}{}", *ERROR, format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! print_warn {
    () => {
        use $crate::style::WARN;
        anstream::eprintln!("{}", *WARN);
    };
    ($($arg:tt)*) => {
        use $crate::style::WARN;
        anstream::eprintln!("{}{}", *WARN, format_args!($($arg)*));
    };
}
