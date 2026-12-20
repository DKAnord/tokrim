//! Subprocess discovery and `stdout` capture for upstream `gh`, `curl`, and `wget` binaries.
//!
//! `stdin` and `stderr` are inherited directly so interactive prompts and error messages
//! stream immediately. `stdout` is buffered in memory up to `MAX_CAPTURE_BYTES` (32 MB);
//! larger streams flush the buffered prefix and switch to direct streaming passthrough.

use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::{env, fs};

/// Hard ceiling (32 MB) for in-memory `stdout` buffering. Above this limit,
/// `tkr` flushes what it buffered and streams the remainder directly to `stdout`
/// so huge accidental binary downloads stay bounded in memory.
pub const MAX_CAPTURE_BYTES: usize = 32 * 1024 * 1024;

/// Result of running an upstream binary with `stdout` (and optionally `stderr`) capture.
pub struct ExecutionOutput {
    /// Captured `stdout` bytes (empty when `streamed_passthrough` is true).
    pub stdout: Vec<u8>,
    /// Exit status of the child process.
    pub status: ExitStatus,
    /// True if `stdout` exceeded `MAX_CAPTURE_BYTES` and was streamed directly.
    pub streamed_passthrough: bool,
}

/// Result of running an upstream binary with both `stdout` and `stderr` captured.
pub struct DualExecutionOutput {
    /// Captured `stdout` bytes (empty when `stdout_streamed` is true).
    pub stdout: Vec<u8>,
    /// Captured `stderr` bytes (empty when `stderr_streamed` is true).
    pub stderr: Vec<u8>,
    /// Exit status of the child process.
    pub status: ExitStatus,
    /// True if `stdout` exceeded `MAX_CAPTURE_BYTES` and streamed directly.
    pub stdout_streamed: bool,
    /// True if `stderr` exceeded `MAX_CAPTURE_BYTES` and streamed directly.
    pub stderr_streamed: bool,
}

/// Returns true if standard output is redirected to a regular file (`> out.txt`).
/// When writing to a file, `tkr` bypasses compaction to avoid altering saved data.
#[cfg(unix)]
pub fn stdout_is_regular_file() -> bool {
    let fd = io::stdout().as_raw_fd();
    let mut stat: libc::stat = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::fstat(fd, &mut stat) };
    if rc != 0 {
        return false;
    }
    (stat.st_mode & libc::S_IFMT) == libc::S_IFREG
}

#[cfg(not(unix))]
pub fn stdout_is_regular_file() -> bool {
    false
}

/// Locates the real target binary (e.g. `gh`, `curl`, `wget`) in `$PATH`
/// while avoiding resolving to `tkr` itself.
pub fn find_upstream_binary(target_name: &str) -> Option<PathBuf> {
    let current_exe = env::current_exe()
        .ok()
        .and_then(|path| fs::canonicalize(path).ok());
    let path_var = env::var_os("PATH")?;

    for dir in env::split_paths(&path_var) {
        let candidate = resolve_candidate(&dir, target_name);
        if let Some(cand) = candidate
            && is_executable(&cand)
            && let Ok(canonical_candidate) = fs::canonicalize(&cand)
            && Some(&canonical_candidate) != current_exe.as_ref()
        {
            return Some(cand);
        }
    }
    None
}

/// Checks whether `dir/target_name` (preferring `.exe`/`.cmd`/`.bat` on Windows) exists as a regular file.
fn resolve_candidate(dir: &std::path::Path, target_name: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let lower = target_name.to_ascii_lowercase();
        if !lower.ends_with(".exe") && !lower.ends_with(".cmd") && !lower.ends_with(".bat") {
            for ext in ["exe", "cmd", "bat"] {
                let candidate = dir.join(format!("{}.{}", target_name, ext));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    let direct = dir.join(target_name);
    if direct.is_file() {
        return Some(direct);
    }
    None
}

/// Checks that `path` has at least one executable bit set on Unix.
#[cfg(unix)]
pub fn is_executable(path: &std::path::Path) -> bool {
    fs::metadata(path)
        .map(|m| m.is_file() && (m.permissions().mode() & 0o111) != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
pub fn is_executable(path: &std::path::Path) -> bool {
    path.is_file()
}

/// Spawns the underlying binary with `stdin` and `stderr` inherited so errors and
/// prompts stream directly without buffering, capturing `stdout` up to `MAX_CAPTURE_BYTES`.
pub fn execute_and_capture(binary_path: &PathBuf, args: &[String]) -> io::Result<ExecutionOutput> {
    let mut child = Command::new(binary_path)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;

    let mut stdout = Vec::new();
    let mut streamed_passthrough = false;

    if let Some(mut out_pipe) = child.stdout.take() {
        let mut buf = [0u8; 65_536];
        loop {
            let n = out_pipe.read(&mut buf)?;
            if n == 0 {
                break;
            }
            if stdout.len() + n > MAX_CAPTURE_BYTES {
                let mut real_out = io::stdout().lock();
                if let Err(e) =
                    write_streaming_fallback(&mut real_out, &stdout, &buf[..n], &mut out_pipe)
                    && e.kind() != io::ErrorKind::BrokenPipe
                {
                    return Err(e);
                }
                stdout.clear();
                streamed_passthrough = true;
                break;
            }
            stdout.extend_from_slice(&buf[..n]);
        }
    }

    let status = child.wait()?;
    Ok(ExecutionOutput {
        stdout,
        status,
        streamed_passthrough,
    })
}

/// Flushes `buffered` and `chunk` to `out`, then copies the rest of `pipe` directly.
fn write_streaming_fallback(
    out: &mut impl Write,
    buffered: &[u8],
    chunk: &[u8],
    pipe: &mut impl Read,
) -> io::Result<()> {
    out.write_all(buffered)?;
    out.write_all(chunk)?;
    io::copy(pipe, out)?;
    Ok(())
}

/// Reads a child pipe up to `MAX_CAPTURE_BYTES`, streaming directly to `fallback` if exceeded.
fn read_pipe_bounded(mut pipe: impl Read, is_stderr: bool) -> io::Result<(Vec<u8>, bool)> {
    let mut captured = Vec::new();
    let mut buf = [0u8; 65_536];
    loop {
        let n = pipe.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if captured.len() + n > MAX_CAPTURE_BYTES {
            let write_res = if is_stderr {
                let mut err = io::stderr().lock();
                write_streaming_fallback(&mut err, &captured, &buf[..n], &mut pipe)
            } else {
                let mut out = io::stdout().lock();
                write_streaming_fallback(&mut out, &captured, &buf[..n], &mut pipe)
            };
            if let Err(e) = write_res
                && e.kind() != io::ErrorKind::BrokenPipe
            {
                return Err(e);
            }
            captured.clear();
            return Ok((captured, true));
        }
        captured.extend_from_slice(&buf[..n]);
    }
    Ok((captured, false))
}

/// Spawns the underlying binary capturing both `stdout` and `stderr` in parallel
/// (preventing pipe deadlocks on compilers like `cargo`).
pub fn execute_and_capture_both(
    binary_path: &PathBuf,
    args: &[String],
) -> io::Result<DualExecutionOutput> {
    let mut child = Command::new(binary_path)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let err_pipe = child.stderr.take();
    let err_handle = std::thread::spawn(move || -> io::Result<(Vec<u8>, bool)> {
        match err_pipe {
            Some(pipe) => read_pipe_bounded(pipe, true),
            None => Ok((Vec::new(), false)),
        }
    });

    let (stdout, stdout_streamed) = match child.stdout.take() {
        Some(pipe) => read_pipe_bounded(pipe, false)?,
        None => (Vec::new(), false),
    };

    let (stderr, stderr_streamed) = err_handle
        .join()
        .map_err(|_| io::Error::other("stderr reader thread panicked"))??;

    let status = child.wait()?;
    Ok(DualExecutionOutput {
        stdout,
        stderr,
        status,
        stdout_streamed,
        stderr_streamed,
    })
}

/// Executes the underlying binary with all streams inherited (full passthrough).
pub fn execute_passthrough(binary_path: &PathBuf, args: &[String]) -> io::Result<ExitStatus> {
    Command::new(binary_path)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
}
