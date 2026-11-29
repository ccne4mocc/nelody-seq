//! Best-effort native "choose a folder" dialog.
//!
//! No GUI toolkit is linked into the plug-in: the desktop's own dialog tool is spawned and
//! polled from the editor timer. A slow or cancelled dialog therefore never blocks the host's
//! event loop, and a system without zenity/kdialog still has the text field as a fallback.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdout, Command, Stdio};

/// The state of one folder-picker process.
pub enum State {
    /// The dialog is still open.
    Pending,
    /// The user confirmed a folder.
    Folder(PathBuf),
    /// The user closed the dialog without choosing (or the tool exited quietly).
    Cancelled,
    /// The dialog could not run or failed with a message.
    Failed(String),
}

pub struct FolderPicker {
    child: Child,
    stdout: ChildStdout,
    stderr: ChildStderr,
}

/// Open the platform folder chooser near `initial` when that folder exists.
///
/// Returns an error when no known chooser is installed; the caller shows that text in the
/// settings status line instead of failing silently.
pub fn spawn(initial: &Path) -> Result<FolderPicker, String> {
    #[cfg(target_os = "linux")]
    {
        spawn_linux(initial)
    }
    #[cfg(target_os = "windows")]
    {
        spawn_windows(initial)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = initial;
        let mut command = Command::new("osascript");
        command.args([
            "-e",
            "POSIX path of (choose folder with prompt \"Choose the MIDI export folder\")",
        ]);
        launch(command).ok_or_else(no_picker_message)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = initial;
        Err(no_picker_message())
    }
}

#[cfg(target_os = "linux")]
fn spawn_linux(initial: &Path) -> Result<FolderPicker, String> {
    use std::ffi::OsString;

    let start = initial.is_dir().then(|| initial.to_path_buf());
    let zenity = |program: &str| {
        let mut args: Vec<OsString> = vec![
            "--file-selection".into(),
            "--directory".into(),
            "--title=Choose the MIDI export folder".into(),
        ];
        if let Some(start) = &start {
            args.push(format!("--filename={}/", start.display()).into());
        }
        (program.to_string(), args)
    };
    let kdialog = || {
        let mut args: Vec<OsString> = vec!["--getexistingdirectory".into()];
        if let Some(start) = &start {
            args.push(start.clone().into_os_string());
        }
        args.push("--title".into());
        args.push("Choose the MIDI export folder".into());
        ("kdialog".to_string(), args)
    };

    // KDE users expect kdialog; elsewhere zenity is the most common choice. A missing program
    // only fails at spawn, so the next candidate is tried without a PATH probe.
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    let order: &[&str] = if prefer_kdialog(desktop.as_deref()) {
        &["kdialog", "zenity", "yad", "qarma"]
    } else {
        &["zenity", "kdialog", "yad", "qarma"]
    };
    for program in order {
        let (_, args) = if *program == "kdialog" { kdialog() } else { zenity(program) };
        let mut command = Command::new(program);
        command.args(args);
        if let Some(picker) = launch(command) {
            return Ok(picker);
        }
    }
    Err(no_picker_message())
}

#[cfg(target_os = "windows")]
fn spawn_windows(initial: &Path) -> Result<FolderPicker, String> {
    // Windows PowerShell 5.1 ships with every supported Windows release. The dialog runs in an
    // STA thread, prints the path as UTF-8, and writes nothing when the user cancels.
    const SCRIPT: &str = "Add-Type -AssemblyName System.Windows.Forms; \
        [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
        $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
        $d.Description = 'Choose the MIDI export folder'; \
        $d.ShowNewFolderButton = $true; \
        if ($env:SEQ_PICKER_INITIAL) { $d.SelectedPath = $env:SEQ_PICKER_INITIAL }; \
        if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { \
            [Console]::Out.Write($d.SelectedPath) \
        }";
    let initial = initial.is_dir().then(|| initial.to_path_buf());
    for program in ["powershell.exe", "pwsh.exe"] {
        let mut command = Command::new(program);
        command.args(["-NoProfile", "-STA", "-Command", SCRIPT]);
        if let Some(initial) = &initial {
            command.env("SEQ_PICKER_INITIAL", initial);
        }
        if let Some(picker) = launch(command) {
            return Ok(picker);
        }
    }
    Err(no_picker_message())
}

/// Launch `command` with piped output; `None` means the program is not installed.
fn launch(mut command: Command) -> Option<FolderPicker> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Do not flash a console window for the PowerShell helper.
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let stderr = child.stderr.take()?;
    Some(FolderPicker { child, stdout, stderr })
}

/// KDE ships kdialog and may not ship zenity; every other desktop is left on the zenity-first
/// order. Kept separate from `spawn` so the preference is testable without launching anything.
#[cfg(target_os = "linux")]
fn prefer_kdialog(desktop: Option<&str>) -> bool {
    desktop.is_some_and(|name| name.to_ascii_lowercase().contains("kde"))
}

fn no_picker_message() -> String {
    #[cfg(target_os = "linux")]
    {
        "No folder picker found. Install zenity or kdialog, or paste the path with Ctrl+V."
            .to_string()
    }
    #[cfg(target_os = "windows")]
    {
        "No folder picker available. Paste the path with Ctrl+V instead.".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        "No folder picker available. Paste the path with Command+V instead.".to_string()
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        "No folder picker available. Paste the path instead.".to_string()
    }
}

impl FolderPicker {
    /// Check the dialog without blocking. Reads the output only once the process has exited, so
    /// a half-written path is never used.
    pub fn poll(&mut self) -> State {
        match self.child.try_wait() {
            Ok(None) => State::Pending,
            Ok(Some(status)) => {
                let mut stdout = String::new();
                let mut stderr = String::new();
                let _ = self.stdout.read_to_string(&mut stdout);
                let _ = self.stderr.read_to_string(&mut stderr);
                if let Some(folder) = first_line(&stdout) {
                    return State::Folder(PathBuf::from(folder));
                }
                if !status.success() {
                    if let Some(message) = first_line(&stderr) {
                        return State::Failed(message);
                    }
                }
                State::Cancelled
            }
            Err(error) => State::Failed(format!("could not read the folder picker: {error}")),
        }
    }
}

impl Drop for FolderPicker {
    fn drop(&mut self) {
        // Closing the editor while the dialog is open must not leave an orphan process behind.
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// The first non-empty line of what a chooser wrote. `zenity` and `kdialog` print one path line;
/// macOS `osascript` and PowerShell can add a trailing newline.
fn first_line(text: &str) -> Option<String> {
    text.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooser_output_is_one_path_line() {
        assert_eq!(first_line("/home/x/Music\n"), Some("/home/x/Music".into()));
        assert_eq!(first_line("  /home/x/Music  \r\n"), Some("/home/x/Music".into()));
        assert_eq!(first_line("\n\n"), None);
        assert_eq!(first_line(""), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn kde_prefers_kdialog_and_other_desktops_do_not() {
        assert!(prefer_kdialog(Some("KDE")));
        assert!(prefer_kdialog(Some("ubuntu:KDE")));
        assert!(!prefer_kdialog(Some("GNOME")));
        assert!(!prefer_kdialog(None));
    }
}
