//! Native Windows suspend used by the batch "sleep when done" option.
//!
//! No extra crate is needed: `SetSuspendState` lives in `powrprof.dll`. The
//! process token first gets `SeShutdownPrivilege` enabled, which Windows requires
//! before a normal user process may suspend the machine.

#[cfg(windows)]
type Handle = *mut std::ffi::c_void;

use crate::i18n;

#[cfg(windows)]
#[repr(C)]
struct Luid {
    low: u32,
    high: i32,
}

#[cfg(windows)]
#[repr(C)]
struct TokenPrivileges {
    count: u32,
    luid: Luid,
    attributes: u32,
}

#[cfg(windows)]
#[link(name = "advapi32")]
extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn OpenProcessToken(process: Handle, access: u32, token: *mut Handle) -> i32;
    fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: *mut Luid) -> i32;
    fn AdjustTokenPrivileges(
        token: Handle,
        disable_all: i32,
        new_state: *const TokenPrivileges,
        len: u32,
        previous: *mut TokenPrivileges,
        returned_len: *mut u32,
    ) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetLastError() -> u32;
}

#[cfg(windows)]
#[link(name = "powrprof")]
extern "system" {
    fn SetSuspendState(hibernate: u8, force: u8, disable_wake: u8) -> u8;
}

#[cfg(windows)]
fn enable_shutdown_privilege() -> Result<(), String> {
    const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
    const TOKEN_QUERY: u32 = 0x0008;
    const SE_PRIVILEGE_ENABLED: u32 = 0x0000_0002;
    const ERROR_NOT_ALL_ASSIGNED: u32 = 1300;

    let privilege: Vec<u16> = "SeShutdownPrivilege\0".encode_utf16().collect();
    let mut token: Handle = std::ptr::null_mut();
    unsafe {
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return Err(i18n::trf(
                || {
                    format!(
                        "Nie można otworzyć tokenu procesu (kod {}).",
                        GetLastError()
                    )
                },
                || format!("Cannot open the process token (code {}).", GetLastError()),
            ));
        }

        let mut luid = Luid { low: 0, high: 0 };
        if LookupPrivilegeValueW(std::ptr::null(), privilege.as_ptr(), &mut luid) == 0 {
            let code = GetLastError();
            CloseHandle(token);
            return Err(i18n::trf(
                || format!("Nie można odnaleźć uprawnienia do usypiania (kod {code})."),
                || format!("Cannot find the sleep privilege (code {code})."),
            ));
        }

        let state = TokenPrivileges {
            count: 1,
            luid,
            attributes: SE_PRIVILEGE_ENABLED,
        };
        let mut previous = TokenPrivileges {
            count: 0,
            luid: Luid { low: 0, high: 0 },
            attributes: 0,
        };
        let mut returned_len = 0u32;
        let adjusted = AdjustTokenPrivileges(
            token,
            0,
            &state,
            std::mem::size_of::<TokenPrivileges>() as u32,
            &mut previous,
            &mut returned_len,
        );
        let code = GetLastError();
        CloseHandle(token);

        if adjusted == 0 {
            return Err(i18n::trf(
                || format!("Nie można włączyć uprawnienia do usypiania (kod {code})."),
                || format!("Cannot enable the sleep privilege (code {code})."),
            ));
        }
        if code == ERROR_NOT_ALL_ASSIGNED {
            return Err(i18n::tr(
                "Brak uprawnienia do usypiania komputera.",
                "No permission to put the computer to sleep.",
            )
            .to_string());
        }
    }
    Ok(())
}

#[cfg(windows)]
pub(crate) fn sleep_machine() -> Result<(), String> {
    enable_shutdown_privilege()?;
    // hibernate = 0 (sleep), force = 0 (let apps finish/decline), wake events
    // stay enabled so the user can wake the machine normally.
    if unsafe { SetSuspendState(0, 0, 0) } == 0 {
        return Err(i18n::trf(
            || {
                format!("System odmówił uśpienia (kod {}).", unsafe {
                    GetLastError()
                })
            },
            || {
                format!("The system refused to sleep (code {}).", unsafe {
                    GetLastError()
                })
            },
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn sleep_machine() -> Result<(), String> {
    Err(i18n::tr(
        "Usypianie komputera jest obsługiwane tylko w systemie Windows.",
        "Computer sleep is only supported on Windows.",
    )
    .to_string())
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn shutdown_privilege_can_be_enabled() {
        super::enable_shutdown_privilege().expect("SeShutdownPrivilege");
    }
}
