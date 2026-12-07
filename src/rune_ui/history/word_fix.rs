//! Fix a misheard word from History: select it in an entry's text, type the
//! spelling it should have been, and it joins the vocabulary as a term with
//! the selection as one of its "misheard as" spellings. The vocabulary shapes
//! future dictations; the entry's saved text stays as it was.

use rune::{El, TextEdit, Tx, row};
use rune_kit::TextInput;

use crate::desktop::i18n::{tr, tr_fill};
use crate::dictation::vocabulary::{self, MAX_ENTRIES, MAX_TERM_CHARS, VocabularyEntry};

use super::super::Ui;
use super::super::controls::{ButtonKind, METRICS, Paint, note};
use super::super::lists::row_button;

const INPUT: &str = "word-fix-input";

/// Why a selection can't join the vocabulary as typed.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Empty,
    TooLong,
    Full,
    Unchanged,
    Other(String),
}

impl Refusal {
    fn message(&self) -> String {
        match self {
            Self::Empty => tr("Type the correct spelling").to_string(),
            Self::TooLong => tr_fill("Use at most {} characters", &MAX_TERM_CHARS.to_string()),
            Self::Full => tr("The vocabulary is full").to_string(),
            Self::Unchanged => tr("Already in the vocabulary").to_string(),
            Self::Other(why) => tr_fill("Couldn't add to the vocabulary: {}", why),
        }
    }
}

/// The selected words of one entry, waiting for their spelling.
struct Mark {
    entry: u64,
    text: String,
}

/// What the bar under the card's header shows.
#[derive(Default)]
pub(in crate::rune_ui) struct WordFix {
    mark: Option<Mark>,
    pub(super) input: TextEdit,
    error: Option<Refusal>,
    /// The entry whose last fix was added, until its next selection.
    added: Option<u64>,
}

impl WordFix {
    /// A selection inside entry `entry`'s text changed. Releasing the press
    /// raises the bar; losing the selection (the field taking focus counts)
    /// leaves it up until it is added or cancelled.
    pub(super) fn selected(
        &mut self,
        entry: u64,
        selection: Option<&str>,
        dragging: bool,
        tx: &mut Tx,
    ) {
        let Some(text) = selection.and_then(words) else {
            return;
        };
        if dragging {
            return;
        }
        let fresh = self
            .mark
            .as_ref()
            .is_none_or(|mark| mark.entry != entry || mark.text != text);
        if fresh {
            self.mark = Some(Mark { entry, text });
            self.input = TextEdit::default();
            self.error = None;
            self.added = None;
            tx.focus(INPUT, tx.focus_visible());
        }
    }

    pub(super) fn cancel(&mut self) {
        self.mark = None;
        self.input = TextEdit::default();
        self.error = None;
    }

    /// The text the bar offers to fix for entry `entry`.
    fn marked(&self, entry: u64) -> Option<&str> {
        self.mark
            .as_ref()
            .filter(|mark| mark.entry == entry)
            .map(|mark| mark.text.as_str())
    }
}

/// The selection as a "misheard as" spelling: whitespace collapsed and the
/// sentence punctuation around it left out ("Rune," is heard as "Rune").
pub(super) fn words(selection: &str) -> Option<String> {
    let cleaned = vocabulary::clean(selection);
    let trimmed = cleaned
        .trim_start_matches(|c: char| "\"'“”‘’([«¿¡".contains(c))
        .trim_end_matches(|c: char| ".,;:!?…\"'“”‘’)]»".contains(c))
        .trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// The list with `term` added and `misheard` among its spellings.
pub(super) fn merged(
    list: &[VocabularyEntry],
    misheard: &str,
    term: &str,
) -> Result<Vec<VocabularyEntry>, Refusal> {
    let term = vocabulary::clean(term);
    if term.is_empty() {
        return Err(Refusal::Empty);
    }
    if term.chars().count() > MAX_TERM_CHARS || misheard.chars().count() > MAX_TERM_CHARS {
        return Err(Refusal::TooLong);
    }
    let mut next = list.to_vec();
    match vocabulary::add(&mut next, &term, &[misheard.to_string()]) {
        Ok(true) => Ok(next),
        Ok(false) => Err(Refusal::Unchanged),
        Err(_) if !vocabulary::contains(list, &term) && list.len() >= MAX_ENTRIES => {
            Err(Refusal::Full)
        }
        Err(why) => Err(Refusal::Other(why)),
    }
}

/// Saves the typed spelling through the vocabulary sheet's own draft path,
/// so an open sheet and General's count follow.
pub(super) fn add(ui: &mut Ui) {
    let Some(mark) = ui.history.word_fix.mark.as_ref() else {
        return;
    };
    let (entry, misheard) = (mark.entry, mark.text.clone());
    let typed = ui.history.word_fix.input.text.clone();
    let next = merged(&ui.vocabulary.project(), &misheard, &typed);
    let list = match next {
        Ok(list) => list,
        Err(refusal) => {
            ui.history.word_fix.error = Some(refusal);
            return;
        }
    };
    ui.vocabulary.reload(&list);
    ui.vocabulary.drafts_dirty = true;
    if ui.flush_drafts() {
        let fix = &mut ui.history.word_fix;
        fix.cancel();
        fix.added = Some(entry);
    } else {
        let why = ui.error.clone().unwrap_or_default();
        ui.vocabulary.reload(&ui.settings.vocabulary);
        ui.history.word_fix.error = Some(Refusal::Other(why));
    }
}

/// Labs › Fix words from History: whether the detail's text can be selected
/// and the bar offered.
pub(super) fn enabled(ui: &Ui) -> bool {
    crate::labs::fix_words_from_history_enabled(&ui.settings)
}

/// `body` reporting selections made in entry `id`'s text, when the lab is on.
pub(super) fn watch_selection(body: El, on: bool, id: u64) -> El {
    if !on {
        return body;
    }
    body.on_selection_change(move |ui: &mut Ui, change, tx: &mut Tx| {
        let selected = change.selection().map(|selection| selection.text());
        ui.history
            .word_fix
            .selected(id, selected, change.dragging(), tx);
    })
}

/// The bar for entry `id`: what was selected, the spelling field, and Add to
/// vocabulary; or the confirmation after one was added.
pub(super) fn bar(ui: &Ui, p: Paint, id: u64) -> Option<El> {
    if !enabled(ui) {
        return None;
    }
    let fix = &ui.history.word_fix;
    let Some(misheard) = fix.marked(id) else {
        return (fix.added == Some(id))
            .then(|| note("word-fix-added", tr("Added to vocabulary"), p.success()).px(0.0));
    };
    let field = TextInput::new(&fix.input)
        .placeholder(tr("Spell as"))
        .width(None)
        .on_edit(|ui: &mut Ui| &mut ui.history.word_fix.input)
        .on_key(|ui: &mut Ui, event: &rune::KeyEvent, _: &mut Tx| {
            let escape = event.key == rune::Key::Escape;
            if escape {
                ui.history.word_fix.cancel();
            }
            escape
        })
        .on_submit(|ui: &mut Ui, _: &mut Tx| add(ui))
        .build(p.k)
        .key(INPUT)
        .grow(1.0);
    let bar = row()
        .key("word-fix-bar")
        .gap(8.0)
        .center_y()
        .pt(METRICS.label_gap)
        .child(
            rune::text(tr("Misheard as"))
                .key("word-fix-label")
                .font(p.description())
                .color(p.muted()),
        )
        .child(
            rune::text(misheard)
                .key("word-fix-misheard")
                .font(p.strong())
                .color(p.text())
                .truncate(),
        )
        .child(field)
        .child(row_button(
            p,
            "word-fix-add",
            tr("Add to vocabulary"),
            ButtonKind::Primary,
            |ui: &mut Ui, _| add(ui),
        ))
        .child(row_button(
            p,
            "word-fix-cancel",
            tr("Cancel"),
            ButtonKind::Secondary,
            |ui: &mut Ui, _| ui.history.word_fix.cancel(),
        ));
    Some(match &fix.error {
        Some(error) => rune::col()
            .key("word-fix")
            .child(bar)
            .child(note("word-fix-error", &error.message(), p.danger()).px(0.0)),
        None => rune::col().key("word-fix").child(bar),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(term: &str, sounds_like: &[&str]) -> VocabularyEntry {
        VocabularyEntry {
            term: term.into(),
            sounds_like: sounds_like.iter().map(|&text| text.into()).collect(),
        }
    }

    #[test]
    fn a_selection_keeps_its_words_and_drops_the_punctuation_around_them() {
        assert_eq!(words("  Rune,\n"), Some("Rune".into()));
        assert_eq!(words("“open  code”."), Some("open code".into()));
        assert_eq!(words("(clawed)"), Some("clawed".into()));
        assert_eq!(words(".NET"), Some(".NET".into()));
        assert_eq!(words(" ,. "), None);
        assert_eq!(words(""), None);
    }

    #[test]
    fn a_fix_adds_the_term_with_the_selection_as_its_spelling() {
        let list = merged(&[], "clawed", "Claude").unwrap();
        assert_eq!(list, [entry("Claude", &["clawed"])]);
        let list = merged(&list, "cloud", "claude").unwrap();
        assert_eq!(list, [entry("Claude", &["clawed", "cloud"])]);
    }

    #[test]
    fn a_fix_that_changes_nothing_or_does_not_fit_is_refused() {
        let list = vec![entry("Claude", &["clawed"])];
        assert_eq!(merged(&list, "clawed", "Claude"), Err(Refusal::Unchanged));
        assert_eq!(merged(&list, "clawed", "claude"), Err(Refusal::Unchanged));
        assert_eq!(merged(&list, "x", "  "), Err(Refusal::Empty));
        let long = "a".repeat(MAX_TERM_CHARS + 1);
        assert_eq!(merged(&list, "x", &long), Err(Refusal::TooLong));
        assert_eq!(merged(&list, &long, "Rune"), Err(Refusal::TooLong));
        let full: Vec<_> = (0..MAX_ENTRIES)
            .map(|index| entry(&format!("term{index}"), &[]))
            .collect();
        assert_eq!(merged(&full, "x", "Rune"), Err(Refusal::Full));
        assert!(merged(&full, "x", "term3").is_ok());
        let spellings: Vec<String> = (0..vocabulary::MAX_SOUNDS_LIKE)
            .map(|index| format!("s{index}"))
            .collect();
        let crowded = vec![VocabularyEntry {
            term: "Rune".into(),
            sounds_like: spellings,
        }];
        assert!(matches!(
            merged(&crowded, "roon", "Rune"),
            Err(Refusal::Other(_))
        ));
    }

    #[test]
    fn the_lab_is_off_by_default() {
        let mut ui = Ui::with(
            crate::app_settings::AppSettings::default(),
            super::super::super::Service::Fixture(Vec::new()),
        );
        assert!(!enabled(&ui));
        ui.settings.labs.fix_words_from_history = true;
        assert!(enabled(&ui));
    }

    #[test]
    fn adding_saves_through_the_vocabulary_and_clears_the_mark() {
        let mut ui = Ui::with(
            crate::app_settings::AppSettings::default(),
            super::super::super::Service::Fixture(Vec::new()),
        );
        let fix = &mut ui.history.word_fix;
        fix.mark = Some(Mark {
            entry: 7,
            text: "clawed".into(),
        });
        add(&mut ui);
        assert_eq!(ui.history.word_fix.error, Some(Refusal::Empty));
        assert!(ui.settings.vocabulary.is_empty());

        ui.history.word_fix.input = TextEdit::new("Claude");
        add(&mut ui);
        assert_eq!(ui.settings.vocabulary, [entry("Claude", &["clawed"])]);
        assert_eq!(ui.vocabulary.project(), ui.settings.vocabulary);
        let fix = &ui.history.word_fix;
        assert!(fix.mark.is_none() && fix.error.is_none());
        assert_eq!(fix.added, Some(7));
    }
}
