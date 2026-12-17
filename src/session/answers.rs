//! SikaDive: when an answer drawn on the screen is taken down again.
//!
//! Freefall leaves every reply where it was drawn until the model erases it. In a long spoken
//! conversation the model often does not, or erases only part of a card, and old answers pile
//! up over the desktop. This keeps the screen to one answer at a time, whatever the model does:
//!
//! - **A new answer replaces the one before it.** The first drawing that arrives after you
//!   have spoken or typed again — or after a long quiet spell — clears what was there.
//! - **A finished answer leaves by itself** once there has been time to read it: longer for
//!   longer text, and never while the model is still working or you are still talking.
//! - **A status note** ("Opening Settings…") goes once the model has been idle for a moment.
//!
//! `answers = "next_answer"` in config.toml keeps the first rule only, and `"keep"` switches
//! all of it off. This type only decides; the session's command loop does the clearing.
use std::time::Duration;

use tokio::time::Instant;

use crate::config::AnswerLifetime;

/// After you have asked again, a drawing this long after the last one starts a new answer.
/// One answer can arrive as several commands; they come in a burst, well inside this gap.
const ASKED_GAP: Duration = Duration::from_secs(2);
/// With no sign of a new question (a muted microphone, say), this much quiet between
/// drawings starts a new answer anyway.
const QUIET_GAP: Duration = Duration::from_secs(8);
/// Reading time: a base, plus a share for every character of text in the answer.
const READ_BASE: Duration = Duration::from_secs(10);
const READ_PER_CHAR: Duration = Duration::from_millis(90);
/// Arrows and boxes with little or no text still stay this long.
const READ_MIN: Duration = Duration::from_secs(15);
const READ_MAX: Duration = Duration::from_secs(90);
/// An answer stays at least this long after you last spoke or typed: you may be asking
/// about it.
const ASKED_HOLD: Duration = Duration::from_secs(8);
/// A status note stays this long after the model last did anything.
const NOTE_LINGER: Duration = Duration::from_secs(8);

fn reading_time(chars: usize) -> Duration {
    let per_char = READ_PER_CHAR.saturating_mul(u32::try_from(chars).unwrap_or(u32::MAX));
    READ_BASE.saturating_add(per_char).clamp(READ_MIN, READ_MAX)
}

#[derive(Clone, Copy, Debug)]
struct Answer {
    /// When it was last added to.
    drawn: Instant,
    /// Characters of reply text in it so far.
    chars: usize,
}

/// What has run out of time and should be taken off the screen now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Due {
    pub answer: bool,
    pub note: bool,
}

#[derive(Debug)]
pub(super) struct Answers {
    lifetime: AnswerLifetime,
    /// The answer on the screen, if the model has drawn one that is still there.
    answer: Option<Answer>,
    /// You have spoken or typed since the answer was last added to.
    asked: bool,
    /// When you last spoke or typed.
    heard: Option<Instant>,
    /// When the model last did something other than draw (a click, a key, an action).
    worked: Option<Instant>,
    /// Since when a status note has been showing.
    note: Option<Instant>,
}

impl Answers {
    pub(super) fn new(lifetime: AnswerLifetime) -> Self {
        Self {
            lifetime,
            answer: None,
            asked: false,
            heard: None,
            worked: None,
            note: None,
        }
    }

    /// You spoke or typed.
    pub(super) fn asked(&mut self, now: Instant) {
        self.heard = Some(now);
        if self.answer.is_some() {
            self.asked = true;
        }
    }

    /// The model did something that is not a drawing.
    pub(super) fn worked(&mut self, now: Instant) {
        self.worked = Some(now);
    }

    /// A drawing is about to be applied. True when it begins a new answer, so the one on the
    /// screen has to be cleared first.
    pub(super) fn starts_new_answer(&self, now: Instant) -> bool {
        if self.lifetime == AnswerLifetime::Keep {
            return false;
        }
        self.answer.is_some_and(|answer| {
            let gap = now.saturating_duration_since(answer.drawn);
            gap >= QUIET_GAP || (self.asked && gap >= ASKED_GAP)
        })
    }

    /// A drawing was applied; `chars` is the length of its text when it was a reply.
    pub(super) fn drew(&mut self, now: Instant, chars: usize) {
        let before = self.answer.map_or(0, |answer| answer.chars);
        self.answer = Some(Answer {
            drawn: now,
            chars: before.saturating_add(chars),
        });
        self.asked = false;
    }

    /// The drawings were cleared — by the model, by you, or because of this module.
    pub(super) fn cleared(&mut self) {
        self.answer = None;
        self.asked = false;
    }

    /// A status note was shown (`true`) or replaced by nothing (`false`).
    pub(super) fn noted(&mut self, now: Instant, showing: bool) {
        self.note = showing.then_some(now);
    }

    fn answer_expiry(&self) -> Option<Instant> {
        if self.lifetime != AnswerLifetime::Auto {
            return None;
        }
        let answer = self.answer?;
        // The model's last move, drawing or not: the answer is not finished before that.
        let finished = self
            .worked
            .map_or(answer.drawn, |worked| worked.max(answer.drawn));
        let read = finished + reading_time(answer.chars);
        // Talking keeps it up a little longer, but background noise cannot pin it for ever.
        let held = self
            .heard
            .map_or(read, |heard| read.max(heard + ASKED_HOLD));
        Some(held.min(finished + READ_MAX))
    }

    fn note_expiry(&self) -> Option<Instant> {
        if self.lifetime == AnswerLifetime::Keep {
            return None;
        }
        let shown = self.note?;
        let last = [self.worked, self.answer.map(|answer| answer.drawn)]
            .into_iter()
            .flatten()
            .fold(shown, Instant::max);
        Some(last + NOTE_LINGER)
    }

    /// When the command loop next has something to take off the screen.
    pub(super) fn deadline(&self) -> Option<Instant> {
        match (self.answer_expiry(), self.note_expiry()) {
            (Some(answer), Some(note)) => Some(answer.min(note)),
            (answer, note) => answer.or(note),
        }
    }

    /// What has run out of time by `now`. Each is reported once.
    pub(super) fn take_due(&mut self, now: Instant) -> Due {
        let due = Due {
            answer: self.answer_expiry().is_some_and(|at| at <= now),
            note: self.note_expiry().is_some_and(|at| at <= now),
        };
        if due.answer {
            self.cleared();
        }
        if due.note {
            self.note = None;
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(seconds: f64) -> Duration {
        Duration::from_secs_f64(seconds)
    }

    #[test]
    fn a_new_question_makes_the_next_drawing_replace_the_answer() {
        let t0 = Instant::now();
        let mut answers = Answers::new(AnswerLifetime::Auto);
        assert!(!answers.starts_new_answer(t0));

        // One answer arriving as three commands in a burst stays one answer.
        answers.drew(t0, 40);
        assert!(!answers.starts_new_answer(t0 + secs(0.4)));
        answers.drew(t0 + secs(0.4), 40);
        answers.drew(t0 + secs(0.9), 0);

        // You speak while it is still being written: too soon to be a new answer.
        answers.asked(t0 + secs(1.0));
        assert!(!answers.starts_new_answer(t0 + secs(1.5)));
        // The reply to what you said comes later and replaces it.
        assert!(answers.starts_new_answer(t0 + secs(4.0)));

        answers.cleared();
        answers.drew(t0 + secs(4.0), 25);
        // The question was used up by that answer; more of the same answer just adds to it.
        assert!(!answers.starts_new_answer(t0 + secs(7.0)));
    }

    #[test]
    fn a_long_quiet_spell_starts_a_new_answer_without_hearing_a_question() {
        let t0 = Instant::now();
        let mut answers = Answers::new(AnswerLifetime::NextAnswer);
        answers.drew(t0, 30);
        assert!(!answers.starts_new_answer(t0 + secs(7.5)));
        assert!(answers.starts_new_answer(t0 + secs(8.0)));
        // Speaking before anything is on the screen is not a question about an answer.
        let mut fresh = Answers::new(AnswerLifetime::Auto);
        fresh.asked(t0);
        fresh.drew(t0 + secs(3.0), 10);
        assert!(!fresh.starts_new_answer(t0 + secs(5.5)));
    }

    #[test]
    fn a_finished_answer_leaves_after_a_reading_time_that_grows_with_its_text() {
        assert_eq!(reading_time(0), READ_MIN);
        assert_eq!(reading_time(100), secs(19.0));
        assert_eq!(reading_time(250), secs(32.5));
        assert_eq!(reading_time(100_000), READ_MAX);
        assert_eq!(reading_time(usize::MAX), READ_MAX);

        let t0 = Instant::now();
        let mut answers = Answers::new(AnswerLifetime::Auto);
        assert_eq!(answers.deadline(), None);
        answers.drew(t0, 60);
        answers.drew(t0 + secs(1.0), 40);
        assert_eq!(answers.deadline(), Some(t0 + secs(20.0)));
        assert_eq!(answers.take_due(t0 + secs(19.9)), Due::default());
        assert_eq!(
            answers.take_due(t0 + secs(20.0)),
            Due {
                answer: true,
                note: false
            }
        );
        // Reported once, and nothing is left to expire.
        assert_eq!(answers.take_due(t0 + secs(30.0)), Due::default());
        assert_eq!(answers.deadline(), None);
    }

    #[test]
    fn the_answer_waits_while_the_model_works_or_you_are_talking() {
        let t0 = Instant::now();
        let mut answers = Answers::new(AnswerLifetime::Auto);
        answers.drew(t0, 0);
        assert_eq!(answers.deadline(), Some(t0 + READ_MIN));

        // The model keeps clicking for a while: reading time counts from its last move.
        answers.worked(t0 + secs(20.0));
        assert_eq!(answers.deadline(), Some(t0 + secs(35.0)));

        // You ask about it near the end: it stays a little longer.
        answers.asked(t0 + secs(33.0));
        assert_eq!(answers.deadline(), Some(t0 + secs(41.0)));

        // Constant noise cannot keep it up for ever.
        answers.asked(t0 + secs(500.0));
        assert_eq!(answers.deadline(), Some(t0 + secs(20.0) + READ_MAX));
    }

    #[test]
    fn a_status_note_goes_once_the_model_has_been_idle() {
        let t0 = Instant::now();
        let mut answers = Answers::new(AnswerLifetime::NextAnswer);
        answers.noted(t0, true);
        assert_eq!(answers.deadline(), Some(t0 + NOTE_LINGER));
        answers.worked(t0 + secs(5.0));
        assert_eq!(answers.deadline(), Some(t0 + secs(13.0)));
        assert_eq!(answers.take_due(t0 + secs(12.0)), Due::default());
        assert_eq!(
            answers.take_due(t0 + secs(13.0)),
            Due {
                answer: false,
                note: true
            }
        );
        assert_eq!(answers.deadline(), None);

        // A note the model replaced with nothing has no timer left.
        answers.noted(t0 + secs(20.0), true);
        answers.noted(t0 + secs(21.0), false);
        assert_eq!(answers.deadline(), None);
    }

    #[test]
    fn next_answer_never_expires_and_keep_does_nothing_at_all() {
        let t0 = Instant::now();
        let mut next = Answers::new(AnswerLifetime::NextAnswer);
        next.drew(t0, 10);
        assert_eq!(next.deadline(), None);
        next.asked(t0 + secs(60.0));
        assert!(next.starts_new_answer(t0 + secs(62.0)));

        let mut keep = Answers::new(AnswerLifetime::Keep);
        keep.drew(t0, 10);
        keep.noted(t0, true);
        keep.asked(t0 + secs(60.0));
        assert!(!keep.starts_new_answer(t0 + secs(600.0)));
        assert_eq!(keep.deadline(), None);
        assert_eq!(keep.take_due(t0 + secs(600.0)), Due::default());
    }
}
