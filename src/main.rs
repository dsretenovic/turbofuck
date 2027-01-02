#![cfg_attr(all(apple_silicon, not(test)), no_main)]

use std::borrow::Cow;
use std::ffi::OsString;
use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};
use std::mem::ManuallyDrop;
use std::path::Path;

use turbofuck::cli::{self, CliCommand};
use turbofuck::console;
use turbofuck::machine::{self, Settings, Stop};
use turbofuck::program::{Location, Program, Unmatched};
use turbofuck::update;

/// How many unmatched brackets are worth listing one by one.
const LISTED_BRACKETS: usize = 10;

#[cfg(any(apple_silicon, static_linux))]
mod bytes;
#[cfg(any(apple_silicon, static_linux))]
mod memory;
#[cfg(any(all(apple_silicon, not(test)), static_linux))]
#[cfg_attr(apple_silicon, path = "start/mac.rs")]
#[cfg_attr(static_linux, path = "start/linux.rs")]
mod start;

#[cfg(not(all(apple_silicon, not(test))))]
fn main() -> std::process::ExitCode {
    #[cfg(static_linux)]
    if let Some(failure) = start::FAILURE.get() {
        return complain(failure).into();
    }
    start(std::env::args_os().skip(1).collect()).into()
}

/// Why turbofuck couldn't do what it was asked for.
struct Failure {
    message: String,
    /// What the system calls an error is only looked up for the message, because
    /// that needs the C library, and `start` may be faster.
    error: Option<io::Error>,
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        let error = None;
        Self { message, error }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        match &self.error {
            Some(error) => write!(f, ": {error}"),
            None => Ok(()),
        }
    }
}

/// Does what the arguments ask for and returns the exit code.
fn start(arguments: Vec<OsString>) -> u8 {
    let no_color = cli::no_color_requested(&arguments);
    let result = if arguments.is_empty() {
        print_help_without_program()
    } else {
        match cli::parse_args(arguments) {
            Ok(CliCommand::Run(file, settings)) => run_file(&file, &settings),
            Ok(CliCommand::Update) => update::run().map_err(Failure::from),
            Ok(CliCommand::Version) => print_version(),
            Err(stop) => return cli::report(&stop, no_color),
        }
    };
    match result {
        Ok(()) => 0,
        Err(failure) => complain(&failure),
    }
}

// What a program rarely needs is in functions that are cold. The compiler keeps
// them away from the others, so nothing has to load them.

/// A bare `turbofuck` has no program to run, so it shows how to name one. WinGet's
/// validation starts every new version this way and expects it to succeed.
#[cold]
fn print_help_without_program() -> Result<(), Failure> {
    cli::write_styled(io::stdout(), &cli::help(), false).map_err(|error| error.to_string())?;
    print("\nTo run a program, name its file: turbofuck program.bf\n")
}

#[cold]
fn print_version() -> Result<(), Failure> {
    print(&format!("{}\n", cli::version_text()))
}

fn print(text: &str) -> Result<(), Failure> {
    match io::stdout().write_all(text.as_bytes()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error.to_string().into()),
        _ => Ok(()),
    }
}

/// Prints an error message and returns the exit code for it.
#[cold]
fn complain(failure: &Failure) -> u8 {
    for line in failure.to_string().lines() {
        eprintln!("turbofuck: {line}");
    }
    1
}

#[cfg(not(unix))]
fn open(file: &Path) -> io::Result<File> {
    File::open(file)
}

/// Opens a file like [`File::open`], which loads more code for that than a short
/// program needs altogether.
#[cfg(unix)]
fn open(file: &Path) -> io::Result<File> {
    use std::ffi::{c_char, c_int};
    use std::os::fd::FromRawFd;
    use std::os::unix::ffi::OsStrExt;

    unsafe extern "C" {
        fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    }
    const READ_ONLY: c_int = 0;

    let name = file.as_os_str().as_bytes();
    if name.contains(&0) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut path = Vec::with_capacity(name.len() + 1);
    path.extend_from_slice(name);
    path.push(0);
    loop {
        // SAFETY: the path ends with its only 0, and nobody else has the file.
        unsafe {
            let descriptor = open(path.as_ptr().cast(), READ_ONLY);
            if descriptor >= 0 {
                return Ok(File::from_raw_fd(descriptor));
            }
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

/// Reads a file like [`std::fs::read`], but doesn't ask for its length first or
/// close it afterwards. Most programs fit in one read.
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
fn read(file: &Path) -> io::Result<Vec<u8>> {
    let mut file = ManuallyDrop::new(open(file)?);
    let mut source = vec![0; 1 << 16];
    let mut length = 0;
    loop {
        match file.read(&mut source[length..]) {
            Ok(0) => break,
            Ok(count) => length += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
        if length == source.len() {
            source.resize(2 * length, 0);
        }
    }
    source.truncate(length);
    // Then what comes next is on the same page of memory, most often.
    source.shrink_to_fit();
    Ok(source)
}

#[cold]
fn read_standard_input() -> io::Result<Vec<u8>> {
    let mut source = Vec::new();
    io::stdin().read_to_end(&mut source)?;
    Ok(source)
}

/// Runs the program in a file, or says why it couldn't or stopped.
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
fn run_file(file: &Path, settings: &Settings) -> Result<(), Failure> {
    let source = if is_standard_input(file) {
        read_standard_input()
    } else {
        read(file)
    };
    let source = source.map_err(|error| unreadable(file, error))?;
    let program =
        Program::parse(&source).map_err(|brackets| unmatched(&brackets, file, &source))?;
    // The process is about to end, which frees a large program much faster than
    // going through all its parts. Short ones end sooner without the code for that.
    let mut program = ManuallyDrop::new(program);
    machine::run(
        &mut program,
        settings,
        Box::leak(console::input()),
        Box::leak(console::output()),
    )
    .or_else(|stop| stopped(stop, file, &source, settings))
}

fn is_standard_input(file: &Path) -> bool {
    file.as_os_str() == "-"
}

/// A place in the source, for messages.
fn place(file: &Path, source: &[u8], offset: usize) -> String {
    format!("{}:{}", name(file), Location::of(source, offset))
}

/// What messages call the source.
fn name(file: &Path) -> Cow<'_, str> {
    if is_standard_input(file) {
        "<stdin>".into()
    } else {
        file.to_string_lossy()
    }
}

#[cold]
fn unreadable(file: &Path, error: io::Error) -> Failure {
    Failure {
        message: format!("can't read {}", name(file)),
        error: Some(error),
    }
}

/// A line for each unmatched bracket, unless there are too many to be useful.
#[cold]
fn unmatched(brackets: &[Unmatched], file: &Path, source: &[u8]) -> Failure {
    let mut lines: Vec<String> = brackets
        .iter()
        .take(LISTED_BRACKETS)
        .map(|unmatched| {
            let place = place(file, source, unmatched.offset);
            format!("{place}: unmatched {}", unmatched.bracket)
        })
        .collect();
    if brackets.len() > LISTED_BRACKETS {
        lines.push(format!(
            "and {} more unmatched brackets",
            brackets.len() - LISTED_BRACKETS
        ));
    }
    lines.join("\n").into()
}

/// Says why a program stopped before its end, unless nobody wants to know.
#[cold]
fn stopped(stop: Stop, file: &Path, source: &[u8], settings: &Settings) -> Result<(), Failure> {
    let (message, error) = match stop {
        Stop::BeforeTape(offset) => (
            format!(
                "{}: the pointer moved left of the first cell (--wrap joins the ends of the tape)",
                place(file, source, offset)
            ),
            None,
        ),
        Stop::AfterTape(offset) => (
            format!(
                "{}: the pointer moved right of the last cell, number {} (--tape sets how many there are)",
                place(file, source, offset),
                settings.tape
            ),
            None,
        ),
        // Whoever was reading has seen enough, as `head` has after ten lines.
        Stop::Output(error) if error.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
        Stop::Output(error) => ("can't write the program's output".into(), Some(error)),
        Stop::Input(error) => ("can't read the program's input".into(), Some(error)),
    };
    Err(Failure { message, error })
}
