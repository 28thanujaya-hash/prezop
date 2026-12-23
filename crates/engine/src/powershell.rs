//! Windows PowerShell, for the two jobs PrezoP asks of Windows itself: listening (Dictate) and
//! taking a picture of the screen (Screenshot).

/// Win32 `CREATE_NO_WINDOW`: a console program starts without a console window.
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Windows PowerShell by its full path, rather than whichever `powershell` the program search finds
/// first, ready to run `script` with no window of its own.
#[cfg(target_os = "windows")]
pub fn command(script: &str) -> std::process::Command {
    let root = std::env::var_os("SystemRoot").filter(|r| !r.is_empty()).unwrap_or_else(|| "C:\\Windows".into());
    let program = std::path::Path::new(&root).join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe");
    let mut command = std::process::Command::new(program);
    command.args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded(script)]);
    std::os::windows::process::CommandExt::creation_flags(&mut command, CREATE_NO_WINDOW);
    command
}

/// `script` as `-EncodedCommand` takes it (base64 of UTF-16LE), so no quote in it is read twice.
#[cfg(any(target_os = "windows", test))]
fn encoded(script: &str) -> String {
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    crate::cmd::base64_encode(&bytes)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_script_is_encoded_as_powershell_reads_it() {
        assert_eq!(super::encoded("dir"), "ZABpAHIA");
    }
}
