//! Dictate (Home): speech typed into the text being edited, at the caret. Windows' own desktop
//! speech recogniser listens on this computer, through Windows PowerShell: nothing is sent anywhere. The helper prints one line for each phrase it hears, a
//! thread collects them, and [`crate::Session::take_dictation`] types them.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What the helper has said since it was last asked.
#[derive(Default)]
struct Heard {
    /// Phrases not typed yet.
    phrases: Vec<String>,
    /// The microphone is open.
    ready: bool,
    error: Option<String>,
    /// The helper has ended.
    ended: bool,
}

/// Most phrases kept for a window that isn't drawing.
const MAX_WAITING: usize = 1000;

/// The Dictate helper.
#[derive(Default)]
pub struct Dictation {
    heard: Arc<Mutex<Heard>>,
    on: bool,
    /// The document the words go to (`DocState::uid`).
    pub document: Option<u64>,
    #[cfg(not(target_arch = "wasm32"))]
    child: Option<std::process::Child>,
}

fn lock(m: &Mutex<Heard>) -> MutexGuard<'_, Heard> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether this computer's system has the recogniser Dictate uses.
pub const AVAILABLE: bool = cfg!(any(target_os = "windows", test));

/// The helper: it loads Windows' recogniser with its dictation grammar, opens the microphone, and
/// prints `!ready`, then `=` and the words of each phrase, or `!error` and why it can't. It ends by
/// itself when the program that started it is gone.
#[cfg(any(target_os = "windows", test))]
fn script(parent: u32) -> String {
    format!(
        "[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; \
         try {{ Add-Type -AssemblyName System.Speech; \
         if ([System.Speech.Recognition.SpeechRecognitionEngine]::InstalledRecognizers().Count -eq 0) {{ throw 'Windows has no speech recognition language installed. Add one in Settings, Time & language, Speech.' }}; \
         $e = New-Object System.Speech.Recognition.SpeechRecognitionEngine; \
         $e.LoadGrammar((New-Object System.Speech.Recognition.DictationGrammar)); \
         $e.SetInputToDefaultAudioDevice(); \
         Register-ObjectEvent -InputObject $e -EventName SpeechRecognized -SourceIdentifier heard | Out-Null; \
         $e.RecognizeAsync([System.Speech.Recognition.RecognizeMode]::Multiple); \
         [Console]::WriteLine('!ready'); \
         while (Get-Process -Id {parent} -ErrorAction SilentlyContinue) {{ \
         $w = Wait-Event -SourceIdentifier heard -Timeout 2; \
         if ($w) {{ foreach ($x in @($w)) {{ [Console]::WriteLine('=' + $x.SourceEventArgs.Result.Text); Remove-Event -EventIdentifier $x.EventIdentifier }} }} }} \
         }} catch {{ [Console]::WriteLine('!error ' + $_.Exception.Message) }}"
    )
}

impl Dictation {
    /// Dictate is on.
    pub fn on(&self) -> bool {
        self.on
    }

    /// The microphone is open: what is said now is typed.
    pub fn ready(&self) -> bool {
        self.on && lock(&self.heard).ready
    }

    /// Start to listen for `document`.
    pub fn start(&mut self, document: u64) -> Result<(), String> {
        self.stop();
        self.heard = Arc::default();
        self.document = Some(document);
        // Tests never open a microphone.
        if cfg!(test) || std::env::var("DECKCRAFT_SPEECH").is_ok_and(|v| v == "off") {
            self.on = true;
            return Ok(());
        }
        self.listen()?;
        self.on = true;
        Ok(())
    }

    #[cfg(target_os = "windows")]
    fn listen(&mut self) -> Result<(), String> {
        use std::io::BufRead;
        use std::process::Stdio;
        let mut command = crate::powershell::command(&script(std::process::id()));
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Dictate couldn't start Windows speech recognition: {e}"))?;
        let Some(out) = child.stdout.take() else {
            let _ = child.kill();
            return Err("Dictate couldn't start Windows speech recognition.".into());
        };
        self.child = Some(child);
        let heard = self.heard.clone();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                take_line(&heard, &line);
            }
            lock(&heard).ended = true;
        });
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    fn listen(&mut self) -> Result<(), String> {
        Err("Dictate uses the speech recognition of Windows, which this system doesn't have.".into())
    }

    /// Stop listening and close the microphone.
    pub fn stop(&mut self) {
        self.on = false;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// The phrases heard since the last call, and why dictation stopped by itself, if it did.
    pub fn take(&mut self) -> (Vec<String>, Option<String>) {
        let (phrases, error, ended) = {
            let mut h = lock(&self.heard);
            (std::mem::take(&mut h.phrases), h.error.take(), h.ended)
        };
        if self.on && (ended || error.is_some()) {
            self.stop();
            let why = error.unwrap_or_else(|| "Windows speech recognition stopped.".into());
            return (phrases, Some(why));
        }
        (phrases, None)
    }

    /// Hear a line the helper would print.
    #[cfg(test)]
    pub fn hear(&self, line: &str) {
        take_line(&self.heard, line);
    }
}

impl Drop for Dictation {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn take_line(heard: &Mutex<Heard>, line: &str) {
    let mut h = lock(heard);
    let line = line.trim_start_matches('\u{feff}').trim_end();
    if line == "!ready" {
        h.ready = true;
    } else if let Some(why) = line.strip_prefix("!error ") {
        h.error = Some(why.trim().chars().take(300).collect());
    } else if let Some(words) = line.strip_prefix('=')
        && !words.trim().is_empty()
        && h.phrases.len() < MAX_WAITING
    {
        h.phrases.push(words.trim().to_string());
    }
}

/// A phrase as it is typed after `before` (the text left of the caret in its paragraph): spoken
/// line and paragraph breaks and punctuation become what they name, a space parts it from the word
/// before it, and the first word of a sentence gets its capital.
pub fn typed(phrase: &str, before: &str) -> String {
    match phrase.trim().trim_end_matches('.').to_lowercase().as_str() {
        "new line" | "newline" => return "\u{000b}".into(),
        "new paragraph" | "next paragraph" => return "\n".into(),
        _ => {}
    }
    const MARKS: [(&str, &str); 8] = [
        (" question mark", "?"),
        (" exclamation mark", "!"),
        (" exclamation point", "!"),
        (" full stop", "."),
        (" semicolon", ";"),
        (" period", "."),
        (" comma", ","),
        (" colon", ":"),
    ];
    let mut text = format!(" {}", phrase.trim());
    for (word, mark) in MARKS {
        // Only a whole word at the end of the phrase: "the Roman period was long" keeps its word.
        if text.to_lowercase().ends_with(word) {
            let keep = text.len() - word.len();
            if text.is_char_boundary(keep) {
                text.truncate(keep);
                text.push_str(mark);
            }
            break;
        }
    }
    let text = text.trim_start();
    let left = before.trim_end();
    let sentence = left.is_empty() || left.ends_with(['.', '?', '!']);
    let mut chars = text.chars();
    let Some(first) = chars.next() else { return String::new() };
    let body: String = if sentence { first.to_uppercase().chain(chars).collect() } else { text.to_string() };
    let joins = before.is_empty() || before.ends_with(char::is_whitespace) || before.ends_with(['(', '[', '“', '‘']);
    if joins || first.is_ascii_punctuation() && first != '(' { body } else { format!(" {body}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrases_are_typed_as_sentences() {
        assert_eq!(typed("hello world", ""), "Hello world");
        assert_eq!(typed("hello world period", ""), "Hello world.");
        assert_eq!(typed("this is next", "Hello world."), " This is next");
        assert_eq!(typed("and more", "Hello world"), " and more");
        assert_eq!(typed("comma", "Hello"), ",");
        assert_eq!(typed("New line", "Hello"), "\u{000b}");
        assert_eq!(typed("new paragraph", "Hello"), "\n");
        assert_eq!(typed("the period was long", "In"), " the period was long");
    }

    #[test]
    fn the_helper_is_heard_line_by_line() {
        let mut d = Dictation::default();
        d.start(7).unwrap();
        assert!(d.on() && !d.ready());
        d.hear("\u{feff}!ready");
        d.hear("=good morning");
        d.hear("=");
        assert!(d.ready());
        assert_eq!(d.take(), (vec!["good morning".to_string()], None));
        d.hear("!error No microphone");
        assert_eq!(d.take().1.as_deref(), Some("No microphone"));
        assert!(!d.on(), "an error ends dictation");
        assert!(script(12).contains("Get-Process -Id 12"));
    }
}
