// src/pause.rs
// Cross-platform pause functionality for waiting for user input before exit.


#[cfg(windows)]
pub fn pause() {
    use std::io::{self, Write};
    use std::ptr;
    use winapi::um::consoleapi::SetConsoleMode;
    use winapi::um::processenv::GetStdHandle;
    use winapi::um::winbase::STD_INPUT_HANDLE;
    use winapi::um::wincon::ENABLE_ECHO_INPUT;
    use winapi::um::wincon::ENABLE_LINE_INPUT;
    use winapi::um::wincon::ENABLE_PROCESSED_INPUT;
    use winapi::um::winnt::HANDLE;
    print!("Press any key to exit...");
    let _ = io::stdout().flush();
    unsafe {
        let hstdin: HANDLE = GetStdHandle(STD_INPUT_HANDLE);
        SetConsoleMode(hstdin, ENABLE_PROCESSED_INPUT | ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT);
    }
    let _ = io::stdin().read_line(&mut String::new());
}

#[cfg(unix)]
pub fn pause() {
    use std::io::{self, Write};
    print!("Press enter to exit...");
    let _ = io::stdout().flush();
    let _ = io::stdin().read_line(&mut String::new());
}

#[cfg(not(any(windows, unix)))]
pub fn pause() {
    // Fallback: just print a message
    println!("Press enter to exit...");
    let _ = std::io::stdin().read_line(&mut String::new());
}
