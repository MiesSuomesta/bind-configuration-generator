
#[macro_export]
macro_rules! sdbg {
    ($($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        {
            use std::thread;

            eprintln!(
                "[DBG][{}:{}][{}][tid={:?}] {}",
                file!(),
                line!(),
                module_path!(),
                thread::current().id(),
                format_args!($($arg)*),
            );
        }
    }};
}
