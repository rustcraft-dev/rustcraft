//! A crash of native code (a driver, a mod's machine code, ours): the signal, or the exception on
//! Windows, and the stack of its thread, written to a file opened beforehand, as the process dies.
//!
//! Nothing here allocates or takes a lock of ours. Reading the stack may take one of the loader's:
//! the signal is written first, and on Unix an alarm ends a process stuck there. The previous
//! handler then runs (Rust's, which tells a stack overflow), and the process dies as it would have:
//! the system still makes its own report. wasmtime's traps are signals too: it puts its handler
//! over this one, which only gets what it does not know.

use std::fs::File;
use std::path::Path;

/// The most frames of a stack kept.
const MAX_FRAMES: usize = 100;

/// Writes the crashes of this process to `path` from now on. Call it once, before any library
/// puts handlers of its own.
pub fn install(path: &Path) -> std::io::Result<()> {
    let file = File::create(path)?;
    imp::install(file);
    Ok(())
}

/// A line built on the stack.
struct Line {
    bytes: [u8; 512],
    len: usize,
}

impl Line {
    fn new() -> Self {
        Self {
            bytes: [0; 512],
            len: 0,
        }
    }

    fn text(&mut self, text: &[u8]) {
        for byte in text {
            if self.len < self.bytes.len() {
                self.bytes[self.len] = *byte;
                self.len += 1;
            }
        }
    }

    fn hex(&mut self, value: usize) {
        self.text(b"0x");
        let digits = (usize::BITS - value.leading_zeros()).div_ceil(4).max(1);
        for digit in (0..digits).rev() {
            let nibble = (value >> (digit * 4)) & 0xf;
            self.text(&[b"0123456789abcdef"[nibble]]);
        }
    }

    fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

/// Writes the stack of this thread, a line a frame: `module+0x1234`.
fn write_frames(mut write: impl FnMut(&[u8])) {
    let mut frames = 0;
    // SAFETY: the crash handler runs once (`ENTERED`), so nothing else walks a stack through it
    unsafe {
        backtrace::trace_unsynchronized(|frame| {
            let ip = frame.ip() as usize;
            let mut line = Line::new();
            match imp::module(ip) {
                Some((name, base)) => {
                    line.text(name);
                    line.text(b"+");
                    line.hex(ip.wrapping_sub(base));
                }
                None => line.hex(ip),
            }
            line.text(b"\n");
            write(line.bytes());
            frames += 1;
            frames < MAX_FRAMES
        });
    }
}

/// The part of a path after its last separator.
fn file_name(path: &[u8]) -> &[u8] {
    let cut = path.iter().rposition(|b| matches!(b, b'/' | b'\\'));
    cut.map_or(path, |cut| &path[cut + 1..])
}

/// The functions of the frames written by a process of this same binary, found here: `frames` with
/// those of this binary completed by their function.
pub fn name_frames(frames: &[String]) -> Vec<String> {
    let anchor = name_frames as *const () as usize;
    let own = imp::module(anchor).map(|(name, base)| (String::from_utf8_lossy(name), base));
    frames
        .iter()
        .map(|frame| {
            let function = own.as_ref().and_then(|(name, base)| {
                let offset = frame.strip_prefix(name.as_ref())?.strip_prefix("+0x")?;
                let offset = usize::from_str_radix(offset, 16).ok()?;
                function_at(base.wrapping_add(offset))
            });
            match function {
                Some(function) => format!("{frame} {function}"),
                None => frame.clone(),
            }
        })
        .collect()
}

/// The function at `ip`, with its file and line when the build has them.
fn function_at(ip: usize) -> Option<String> {
    let mut found: Option<String> = None;
    // a return address is after its call: the byte before is in it
    backtrace::resolve(ip.wrapping_sub(1) as *mut _, |symbol| {
        // the last one is the function the others were inlined in
        if let Some(name) = symbol.name() {
            let mut text = format!("{name:#}");
            if let (Some(file), Some(line)) = (symbol.filename(), symbol.lineno()) {
                let file = file.to_string_lossy();
                text += &format!(" ({file}:{line})");
            }
            found = Some(match found.take() {
                Some(inner) => format!("{inner} < {text}"),
                None => text,
            });
        }
    });
    found
}

#[cfg(unix)]
mod imp {
    use super::*;
    use std::os::fd::IntoRawFd;
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

    const SIGNALS: [(libc::c_int, &[u8]); 8] = [
        (libc::SIGSEGV, b"SIGSEGV"),
        (libc::SIGBUS, b"SIGBUS"),
        (libc::SIGILL, b"SIGILL"),
        (libc::SIGFPE, b"SIGFPE"),
        // how an assertion of macOS's own libraries ends a process on ARM
        (libc::SIGTRAP, b"SIGTRAP"),
        (libc::SIGABRT, b"SIGABRT"),
        (libc::SIGTERM, b"SIGTERM"),
        // its terminal was closed
        (libc::SIGHUP, b"SIGHUP"),
    ];

    /// Whether `signal` asks the process to end: no fault of its own, with no stack to read.
    fn asks_to_end(signal: libc::c_int) -> bool {
        signal == libc::SIGTERM || signal == libc::SIGHUP
    }

    static FILE: AtomicI32 = AtomicI32::new(-1);
    static ENTERED: AtomicBool = AtomicBool::new(false);
    /// The actions before ours, written by `install` before the handler can run.
    static mut BEFORE: [std::mem::MaybeUninit<libc::sigaction>; SIGNALS.len()] =
        [const { std::mem::MaybeUninit::uninit() }; SIGNALS.len()];

    pub fn install(file: File) {
        FILE.store(file.into_raw_fd(), Ordering::SeqCst);
        for (n, (signal, _)) in SIGNALS.iter().enumerate() {
            // SAFETY: a zeroed sigaction is a valid one, filled below; `BEFORE` is only written
            // here, once, before the handler of this signal is in place
            unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                action.sa_sigaction = handler as *const () as usize;
                action.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
                libc::sigemptyset(&mut action.sa_mask);
                let before = (&raw mut BEFORE[n]).cast::<libc::sigaction>();
                if libc::sigaction(*signal, std::ptr::null(), before) == 0
                    // `nohup`: this one does not end the process
                    && !(*signal == libc::SIGHUP && (*before).sa_sigaction == libc::SIG_IGN)
                {
                    libc::sigaction(*signal, &action, std::ptr::null_mut());
                }
            }
        }
    }

    fn write(bytes: &[u8]) {
        // SAFETY: write(2) may be called from a signal handler; the descriptor stays open
        unsafe {
            libc::write(
                FILE.load(Ordering::Relaxed),
                bytes.as_ptr().cast(),
                bytes.len(),
            );
        }
    }

    /// The code of a signal sent by a process, which the `libc` crate has not for macOS.
    #[cfg(target_vendor = "apple")]
    const SI_USER: libc::c_int = 0x10001;
    #[cfg(not(target_vendor = "apple"))]
    const SI_USER: libc::c_int = libc::SI_USER;

    extern "C" fn handler(signal: libc::c_int, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
        let known = SIGNALS.iter().position(|(s, _)| *s == signal);
        if !ENTERED.swap(true, Ordering::SeqCst) {
            let mut line = Line::new();
            line.text(known.map_or(b"signal", |n| SIGNALS[n].1));
            let faults = signal != libc::SIGABRT && !asks_to_end(signal);
            if faults && !info.is_null() {
                line.text(b" at ");
                // SAFETY: the kernel hands a valid siginfo, whose address is set for a fault
                line.hex(unsafe { (*info).si_addr() } as usize);
            }
            line.text(b"\n");
            write(line.bytes());
            if !asks_to_end(signal) {
                // SAFETY: alarm(2) may be called from a signal handler. Its signal ends the
                // process, unless something handles it
                unsafe { libc::alarm(10) };
                write_frames(write);
                // SAFETY: as above
                unsafe { libc::alarm(0) };
            }
        }
        // the one before runs as if this one had not been there
        // SAFETY: `BEFORE[n]` was written before this handler was put; sigaction and raise may
        // be called from a signal handler
        unsafe {
            match known {
                Some(n) => {
                    let before = (&raw const BEFORE[n]).cast::<libc::sigaction>();
                    libc::sigaction(signal, before, std::ptr::null_mut());
                }
                None => {
                    libc::signal(signal, libc::SIG_DFL);
                }
            }
            // A fault comes again once this returns, with the address the one before wants; a
            // signal that was sent does not, and is sent again: blocked until this returns
            let code = if info.is_null() { 0 } else { (*info).si_code };
            let sent = code <= 0 || code == SI_USER;
            // neither does one that stands for the end of an instruction
            let once = [libc::SIGABRT, libc::SIGTRAP].contains(&signal) || asks_to_end(signal);
            if sent && !once {
                // Rust's handler lets a fault come again, which this one does not
                libc::signal(signal, libc::SIG_DFL);
            }
            if sent || once {
                libc::raise(signal);
            }
        }
    }

    /// The file name of the module holding `ip`, and where it is loaded.
    pub fn module(ip: usize) -> Option<(&'static [u8], usize)> {
        // SAFETY: dladdr fills `info` when it returns non-zero; the name lives as long as its
        // module, which is never unloaded while one of its functions is on a stack
        unsafe {
            let mut info: libc::Dl_info = std::mem::zeroed();
            if libc::dladdr(ip as *const _, &mut info) == 0 || info.dli_fname.is_null() {
                return None;
            }
            let name = std::ffi::CStr::from_ptr(info.dli_fname).to_bytes();
            Some((file_name(name), info.dli_fbase as usize))
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::os::windows::io::IntoRawHandle;
    use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

    use windows_sys::Win32::Foundation::HMODULE;
    use windows_sys::Win32::Storage::FileSystem::WriteFile;
    use windows_sys::Win32::System::Diagnostics::Debug::{
        SetUnhandledExceptionFilter, EXCEPTION_POINTERS, LPTOP_LEVEL_EXCEPTION_FILTER,
    };
    use windows_sys::Win32::System::LibraryLoader::{
        GetModuleFileNameA, GetModuleHandleExA, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
        GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    };

    static FILE: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
    static ENTERED: AtomicBool = AtomicBool::new(false);
    /// Windows's `EXCEPTION_CONTINUE_SEARCH`: the process ends as it would have.
    const CONTINUE_SEARCH: i32 = 0;
    static BEFORE: std::sync::OnceLock<LPTOP_LEVEL_EXCEPTION_FILTER> = std::sync::OnceLock::new();

    pub fn install(file: File) {
        FILE.store(file.into_raw_handle().cast(), Ordering::SeqCst);
        // SAFETY: the filter is a function of this program, there until its end
        let before = unsafe { SetUnhandledExceptionFilter(Some(filter)) };
        let _ = BEFORE.set(before);
    }

    fn write(bytes: &[u8]) {
        let mut written = 0;
        // SAFETY: the handle stays open, `bytes` is valid for its length
        unsafe {
            WriteFile(
                FILE.load(Ordering::Relaxed),
                bytes.as_ptr(),
                bytes.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            );
        }
    }

    unsafe extern "system" fn filter(pointers: *const EXCEPTION_POINTERS) -> i32 {
        if !ENTERED.swap(true, Ordering::SeqCst) {
            let mut line = Line::new();
            // SAFETY: Windows hands valid pointers to the filter
            unsafe {
                let record = (*pointers).ExceptionRecord;
                line.text(b"exception ");
                line.hex((*record).ExceptionCode as u32 as usize);
                line.text(b" at ");
                let ip = (*record).ExceptionAddress as usize;
                match module(ip) {
                    Some((name, base)) => {
                        line.text(name);
                        line.text(b"+");
                        line.hex(ip.wrapping_sub(base));
                    }
                    None => line.hex(ip),
                }
            }
            line.text(b"\n");
            write(line.bytes());
            write_frames(write);
        }
        match BEFORE.get() {
            // SAFETY: the filter that was there, given what this one was
            Some(Some(before)) => unsafe { before(pointers) },
            _ => CONTINUE_SEARCH,
        }
    }

    /// The file name of the module holding `ip`, and where it is loaded. The name is kept in a
    /// buffer used again by the next call: only the crash handler, which runs once, and the
    /// watcher, on one thread, call this.
    pub fn module(ip: usize) -> Option<(&'static [u8], usize)> {
        static mut NAME: [u8; 512] = [0; 512];
        // SAFETY: one thread calls this, see above; the buffer is valid for the length given
        unsafe {
            let mut module: HMODULE = std::ptr::null_mut();
            let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
            if GetModuleHandleExA(flags, ip as *const u8, &mut module) == 0 {
                return None;
            }
            let buffer = &raw mut NAME;
            let len = GetModuleFileNameA(module, buffer.cast(), 512) as usize;
            let name = std::slice::from_raw_parts(buffer.cast::<u8>(), len.min(512));
            Some((file_name(name), module as usize))
        }
    }
}
