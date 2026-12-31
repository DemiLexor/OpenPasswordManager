//! Local named-pipe servers (SSH agent, `opw` CLI).
//!
//! * The pipe only accepts local clients (`PIPE_REJECT_REMOTE_CLIENTS`) and its DACL
//!   grants access only to SYSTEM and the pipe's owner (this user), so other users of
//!   the PC can't connect.
//! * The connecting process is identified by the kernel (`GetNamedPipeClientProcessId`),
//!   never by what the client says, and shown to the user when asking for approval.

use std::fs::File;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Who is on the other end of a pipe connection.
#[derive(Debug, Clone, Default)]
pub struct Client {
    pub pid: u32,
    /// Executable file name, e.g. `ssh.exe`.
    pub exe: String,
    /// Parent process (the terminal / shell) and its start time: approvals are scoped
    /// to it, so a new terminal is asked again.
    pub parent_pid: u32,
    pub parent_exe: String,
    pub parent_started: u64,
}

impl Client {
    pub fn scope(&self) -> String {
        format!("{}:{}", self.parent_pid, self.parent_started)
    }
}

pub struct PipeServer {
    stop: Arc<AtomicBool>,
    name: String,
}

impl PipeServer {
    pub fn stop(&self) {
        if self.stop.swap(true, Ordering::SeqCst) {
            return;
        }
        // Unblock the thread waiting in ConnectNamedPipe.
        let _ = std::fs::OpenOptions::new().read(true).write(true).open(&self.name);
    }
}

impl Drop for PipeServer {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(windows)]
mod imp {
    use std::os::windows::io::FromRawHandle;

    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_PIPE_CONNECTED, FILETIME, GetLastError, HANDLE, INVALID_HANDLE_VALUE, LocalFree};
    use windows_sys::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE,
        PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    };
    use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};

    use super::*;

    pub(super) type Handle = HANDLE;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// SYSTEM + the owner of the pipe (the current user) only.
    const SDDL: &str = "D:P(A;;GA;;;SY)(A;;GA;;;OW)";

    pub(super) fn create(name: &str, first: bool) -> std::io::Result<HANDLE> {
        let sddl = wide(SDDL);
        let mut sd = std::ptr::null_mut();
        // SAFETY: valid null-terminated string; `sd` receives a LocalAlloc'd descriptor freed below.
        if unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut sd, std::ptr::null_mut()) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let sa = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: sd, bInheritHandle: 0 };
        let wname = wide(name);
        let flags = PIPE_ACCESS_DUPLEX | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
        // SAFETY: all pointers are valid for the duration of the call.
        let h = unsafe {
            CreateNamedPipeW(wname.as_ptr(), flags, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES, 64 * 1024, 64 * 1024, 0, &sa)
        };
        let e = std::io::Error::last_os_error();
        // SAFETY: `sd` was allocated by ConvertStringSecurityDescriptorToSecurityDescriptorW.
        unsafe { LocalFree(sd) };
        if h == INVALID_HANDLE_VALUE { Err(e) } else { Ok(h) }
    }

    pub(super) fn connect(h: HANDLE) -> bool {
        // SAFETY: `h` is a pipe handle we own.
        unsafe { ConnectNamedPipe(h, std::ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED }
    }

    pub(super) fn close(h: HANDLE) {
        // SAFETY: `h` is a handle we own and no longer use.
        unsafe { CloseHandle(h) };
    }

    pub(super) fn into_file(h: HANDLE) -> File {
        // SAFETY: ownership of the pipe handle moves into the File, which closes it.
        unsafe { File::from_raw_handle(h as _) }
    }

    fn exe_and_start(pid: u32) -> (String, u64) {
        // SAFETY: plain Win32 calls; the handle is closed before returning.
        unsafe {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if p.is_null() {
                return (String::new(), 0);
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let exe = if QueryFullProcessImageNameW(p, 0, buf.as_mut_ptr(), &mut len) != 0 {
                let full = String::from_utf16_lossy(&buf[..len as usize]);
                full.rsplit(['\\', '/']).next().unwrap_or("").to_string()
            } else {
                String::new()
            };
            let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let (mut c, mut e, mut k, mut u) = (z, z, z, z);
            let started = if GetProcessTimes(p, &mut c, &mut e, &mut k, &mut u) != 0 {
                ((c.dwHighDateTime as u64) << 32) | c.dwLowDateTime as u64
            } else {
                0
            };
            CloseHandle(p);
            (exe, started)
        }
    }

    fn parent_of(pid: u32) -> u32 {
        // SAFETY: snapshot handle is closed before returning; the struct is sized as required.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE {
                return 0;
            }
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = size_of::<PROCESSENTRY32W>() as u32;
            let mut parent = 0;
            if Process32FirstW(snap, &mut e) != 0 {
                loop {
                    if e.th32ProcessID == pid {
                        parent = e.th32ParentProcessID;
                        break;
                    }
                    if Process32NextW(snap, &mut e) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
            parent
        }
    }

    pub(super) fn client(h: HANDLE) -> Client {
        let mut pid = 0u32;
        // SAFETY: `h` is a connected server pipe handle.
        unsafe { GetNamedPipeClientProcessId(h, &mut pid) };
        let (exe, _) = exe_and_start(pid);
        let parent_pid = parent_of(pid);
        let (parent_exe, parent_started) = exe_and_start(parent_pid);
        Client { pid, exe, parent_pid, parent_exe, parent_started }
    }
}

/// Starts serving `name` (e.g. `\\.\pipe\openssh-ssh-agent`). Fails if another
/// process already owns the pipe (for the SSH agent: the Windows "OpenSSH
/// Authentication Agent" service). `handler` runs on its own thread per connection.
#[cfg(windows)]
pub fn serve(name: &str, handler: Arc<dyn Fn(File, Client) + Send + Sync>) -> std::io::Result<PipeServer> {
    // Handles are raw pointers; carry the first one across the thread as an integer.
    let first = imp::create(name, true)? as usize;
    let stop = Arc::new(AtomicBool::new(false));
    let (stop2, name2) = (stop.clone(), name.to_string());
    std::thread::spawn(move || {
        let mut next = Some(first as imp::Handle);
        while !stop2.load(Ordering::SeqCst) {
            let h = match next.take() {
                Some(h) => h,
                None => match imp::create(&name2, false) {
                    Ok(h) => h,
                    Err(_) => {
                        std::thread::sleep(std::time::Duration::from_millis(500));
                        continue;
                    }
                },
            };
            if !imp::connect(h) || stop2.load(Ordering::SeqCst) {
                imp::close(h);
                continue;
            }
            let client = imp::client(h);
            let file = imp::into_file(h);
            let handler = handler.clone();
            std::thread::spawn(move || handler(file, client));
        }
    });
    Ok(PipeServer { stop, name: name.to_string() })
}

#[cfg(not(windows))]
pub fn serve(_name: &str, _handler: Arc<dyn Fn(File, Client) + Send + Sync>) -> std::io::Result<PipeServer> {
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "named pipes are Windows only"))
}

/// Name of this user's CLI pipe.
pub fn cli_pipe_name() -> String {
    let user: String = std::env::var("USERNAME").unwrap_or_default().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    format!(r"\\.\pipe\openpassword-cli-{user}")
}
