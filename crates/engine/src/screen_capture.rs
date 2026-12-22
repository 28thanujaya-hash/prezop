//! Screenshot (Insert › Images): a picture of the screen PrezoP is on. Windows PowerShell takes it,
//! with PrezoP's window out of the way, and brings the window back.

/// Whether this computer's system can take the picture.
pub const AVAILABLE: bool = cfg!(target_os = "windows");

/// Minimizes the main window of process `parent`, prints `=` and the screen under it as a base64
/// PNG, and puts the window back; prints `!error` and why when it can't.
#[cfg(any(target_os = "windows", test))]
fn script(parent: u32) -> String {
    format!(
        "$ErrorActionPreference = 'Stop'; \
         try {{ Add-Type -Namespace PrezoP -Name Screen -MemberDefinition '\
         [DllImport(\"user32.dll\")] public static extern bool SetProcessDPIAware(); \
         [DllImport(\"user32.dll\")] public static extern bool ShowWindowAsync(System.IntPtr window, int how);'; \
         [PrezoP.Screen]::SetProcessDPIAware() | Out-Null; \
         Add-Type -AssemblyName System.Windows.Forms, System.Drawing; \
         $w = (Get-Process -Id {parent}).MainWindowHandle; \
         $r = [System.Windows.Forms.Screen]::FromHandle($w).Bounds; \
         $b = New-Object System.Drawing.Bitmap $r.Width, $r.Height; \
         $g = [System.Drawing.Graphics]::FromImage($b); \
         [PrezoP.Screen]::ShowWindowAsync($w, 6) | Out-Null; \
         try {{ Start-Sleep -Milliseconds 700; $g.CopyFromScreen($r.Location, [System.Drawing.Point]::Empty, $r.Size) }} \
         finally {{ [PrezoP.Screen]::ShowWindowAsync($w, 9) | Out-Null }}; \
         $m = New-Object System.IO.MemoryStream; \
         $b.Save($m, [System.Drawing.Imaging.ImageFormat]::Png); \
         [Console]::WriteLine('=' + [Convert]::ToBase64String($m.ToArray())) \
         }} catch {{ [Console]::WriteLine('!error ' + $_.Exception.Message) }}"
    )
}

/// The picture in what the script printed.
#[cfg(any(target_os = "windows", test))]
fn answer(printed: &str) -> Result<String, String> {
    for line in printed.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if let Some(png) = line.strip_prefix('=') {
            return Ok(png.to_string());
        }
        if let Some(why) = line.strip_prefix("!error ") {
            return Err(format!("The screen could not be captured: {}", why.trim().chars().take(300).collect::<String>()));
        }
    }
    Err("The screen could not be captured.".into())
}

/// Take the picture: a PNG as base64. It takes about a second, so call it away from the window's
/// own thread.
#[cfg(target_os = "windows")]
pub fn capture() -> Result<String, String> {
    let out = crate::powershell::command(&script(std::process::id()))
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("The screen could not be captured: {e}"))?;
    answer(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(not(target_os = "windows"))]
pub fn capture() -> Result<String, String> {
    Err("Screenshot works on Windows only for now. Copy a picture of the screen and paste it here.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_a_picture_or_a_reason() {
        assert_eq!(answer("\u{feff}=aGk=\r\n").as_deref(), Ok("aGk="));
        assert!(answer("!error No screen").unwrap_err().contains("No screen"));
        assert!(answer("").is_err());
        assert!(script(12).contains("Get-Process -Id 12"));
    }
}
