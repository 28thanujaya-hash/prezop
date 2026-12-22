//! Work Windows does for PrezoP while the window goes on: Dictate's words and the Screenshot picture.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use super::{SlideApp, json};

/// A screenshot being taken.
pub(crate) struct Screenshot {
    /// The presentation it goes into.
    document: u64,
    answer: Receiver<Result<String, String>>,
}

/// How often a running helper is asked for news.
const ASK_AGAIN: Duration = Duration::from_millis(150);

impl SlideApp {
    /// Insert › Screenshot: ask for the picture; [`Self::poll_helpers`] inserts it.
    pub(super) fn start_screenshot(&mut self) -> Result<(), String> {
        use deckcraft_engine::screen_capture;
        if deckcraft_engine::file_access::current().is_some() {
            return Err("an agent can't take a picture of the screen".into());
        }
        if !screen_capture::AVAILABLE {
            return screen_capture::capture().map(|_| ());
        }
        let document = self.session.active().map(|d| d.uid).ok_or("no presentation is open")?;
        if self.screenshot.is_none() {
            let (send, answer) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = send.send(screen_capture::capture());
            });
            self.screenshot = Some(Screenshot { document, answer });
        }
        Ok(())
    }

    /// Types what Dictate has heard and inserts a screenshot that is ready.
    pub(super) fn poll_helpers(&mut self, ctx: &egui::Context) {
        if self.session.dictation.on() {
            let was_ready = std::mem::replace(&mut self.dictate_ready, self.session.dictation.ready());
            let (typed, ended) = self.session.take_dictation();
            if let Some(why) = ended {
                self.set_status(why);
            } else if !was_ready {
                self.set_status(if self.dictate_ready { "Dictate is listening. Speak now." } else { "Dictate is starting…" });
            }
            if typed > 0 {
                self.drain_requests();
                ctx.request_repaint();
            }
            ctx.request_repaint_after(ASK_AGAIN);
        } else {
            self.dictate_ready = false;
        }
        let Some(shot) = &self.screenshot else { return };
        let answer = match shot.answer.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(ASK_AGAIN);
                return;
            }
            Err(TryRecvError::Disconnected) => Err("The screen could not be captured.".into()),
        };
        let document = shot.document;
        self.screenshot = None;
        match answer {
            Ok(_) if self.session.active().map(|d| d.uid) != Some(document) => {
                self.set_status("The screenshot was not inserted: another presentation is open now.");
            }
            Ok(png) => {
                if self.run("insert.picture", json!({"name": "Screenshot.png", "data": png})).is_ok() {
                    self.set_status("The screenshot is on the slide. Use Crop to keep only the part you need.");
                }
            }
            Err(why) => self.set_status(why),
        }
    }
}
