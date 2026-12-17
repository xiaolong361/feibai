mod dictionary;
mod romaji;

use std::collections::HashSet;
use std::path::Path;

use dictionary::Dictionary;
use feibai_core::{Candidate, Engine, EngineAction, KeyEvent, KeyState};

const PAGE_SIZE: usize = 9;

pub struct JapaneseEngine {
    dictionary: Dictionary,
    input: String,
    candidates: Vec<String>,
    selected: usize,
    english: bool,
    shift_pressed_alone: bool,
}

impl JapaneseEngine {
    pub fn activate(&mut self) {
        self.english = false;
        self.shift_pressed_alone = false;
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let dictionary = Dictionary::from_file(path.as_ref())?;
        Ok(Self {
            dictionary,
            input: String::new(),
            candidates: Vec::new(),
            selected: 0,
            english: false,
            shift_pressed_alone: false,
        })
    }

    fn reading(&self, finalize: bool) -> String {
        romaji::to_hiragana(&self.input, finalize)
    }

    fn clear(&mut self) {
        self.input.clear();
        self.candidates.clear();
        self.selected = 0;
    }

    fn current_text(&self) -> String {
        self.candidates
            .get(self.selected)
            .cloned()
            .unwrap_or_else(|| self.reading(true))
    }

    fn commit(&mut self) -> Vec<EngineAction> {
        if self.input.is_empty() {
            return vec![EngineAction::Forward];
        }
        let text = self.current_text();
        self.clear();
        vec![EngineAction::Commit(text)]
    }

    fn update(&self) -> Vec<EngineAction> {
        let page_start = self.selected / PAGE_SIZE * PAGE_SIZE;
        let candidates = self
            .candidates
            .iter()
            .skip(page_start)
            .take(PAGE_SIZE)
            .map(|text| Candidate {
                text: text.clone(),
                comment: None,
            })
            .collect();
        let preedit = if self.candidates.is_empty() {
            self.reading(false)
        } else {
            self.current_text()
        };
        let candidate_action = if self.candidates.is_empty() {
            EngineAction::UpdateCandidates(candidates)
        } else {
            EngineAction::UpdateSelectedCandidates(candidates, self.selected % PAGE_SIZE)
        };
        vec![EngineAction::UpdatePreedit(preedit), candidate_action]
    }

    fn start_conversion(&mut self) {
        let reading = self.reading(true);
        let mut candidates = Vec::new();
        let mut seen = HashSet::new();
        if let Some(sentence) = self.best_sentence(&reading) {
            seen.insert(sentence.clone());
            candidates.push(sentence);
        }
        let mut entries: Vec<_> = self.dictionary.entries(&reading).collect();
        entries.sort_by(|a, b| a.cost.cmp(&b.cost).then_with(|| a.word.cmp(b.word)));
        for entry in entries {
            if seen.insert(entry.word.to_string()) {
                candidates.push(entry.word.to_string());
            }
        }
        for text in [reading.clone(), romaji::to_katakana(&reading)] {
            if seen.insert(text.clone()) {
                candidates.push(text);
            }
        }
        self.candidates = candidates;
        self.selected = 0;
    }

    fn best_sentence(&self, reading: &str) -> Option<String> {
        let mut boundaries: Vec<usize> = reading.char_indices().map(|(i, _)| i).collect();
        boundaries.push(reading.len());
        let n = boundaries.len() - 1;
        let mut costs = vec![i64::MAX; n + 1];
        let mut previous: Vec<Option<(usize, String)>> = vec![None; n + 1];
        costs[0] = 0;
        for start in 0..n {
            if costs[start] == i64::MAX {
                continue;
            }
            for end in start + 1..=n {
                let part = &reading[boundaries[start]..boundaries[end]];
                if let Some(entry) = self
                    .dictionary
                    .entries(part)
                    .min_by(|a, b| a.cost.cmp(&b.cost).then_with(|| a.word.cmp(b.word)))
                {
                    let cost = costs[start] + i64::from(entry.cost) + 5000;
                    if cost < costs[end] {
                        costs[end] = cost;
                        previous[end] = Some((start, entry.word.to_string()));
                    }
                }
                if end == start + 1 {
                    let cost = costs[start] + 12000;
                    if cost < costs[end] {
                        costs[end] = cost;
                        previous[end] = Some((start, part.to_string()));
                    }
                }
            }
        }
        let mut parts = Vec::new();
        let mut pos = n;
        while pos > 0 {
            let (start, word) = previous[pos].as_ref()?;
            parts.push(word.as_str());
            pos = *start;
        }
        parts.reverse();
        Some(parts.concat())
    }
}

impl Engine for JapaneseEngine {
    fn process_key(&mut self, key: &KeyEvent) -> Vec<EngineAction> {
        if key.keysym == 0xffe1 || key.keysym == 0xffe2 {
            if key.state == KeyState::Press {
                self.shift_pressed_alone =
                    !key.modifiers.ctrl && !key.modifiers.alt && !key.modifiers.super_;
                return vec![EngineAction::Forward];
            }
            let alone = std::mem::take(&mut self.shift_pressed_alone);
            if alone {
                self.english = !self.english;
                if self.english && !self.input.is_empty() {
                    let mut actions = self.commit();
                    actions.push(EngineAction::Forward);
                    return actions;
                }
            }
            return vec![EngineAction::Forward];
        }
        if key.state == KeyState::Press {
            self.shift_pressed_alone = false;
        }
        if self.english {
            return vec![EngineAction::Forward];
        }
        if key.state == KeyState::Release {
            return vec![EngineAction::Noop];
        }
        if key.modifiers.ctrl || key.modifiers.alt || key.modifiers.super_ {
            return vec![EngineAction::Forward];
        }
        match key.keysym {
            0xff1b if !self.input.is_empty() => {
                self.clear();
                return self.update();
            }
            0xff08 if !self.input.is_empty() => {
                if !self.candidates.is_empty() {
                    self.candidates.clear();
                    self.selected = 0;
                } else {
                    self.input.pop();
                }
                return self.update();
            }
            0xff0d if !self.input.is_empty() => return self.commit(),
            0x20 if !self.input.is_empty() => {
                if self.candidates.is_empty() {
                    self.start_conversion();
                } else {
                    self.selected = (self.selected + 1) % self.candidates.len();
                }
                return self.update();
            }
            0x2b | 0xff53 | 0xff56 if !self.candidates.is_empty() => {
                if (self.selected / PAGE_SIZE + 1) * PAGE_SIZE >= self.candidates.len() {
                    return vec![EngineAction::Noop];
                }
                self.selected = (self.selected + PAGE_SIZE).min(self.candidates.len() - 1);
                return self.update();
            }
            0x2d | 0xff51 | 0xff55 if !self.candidates.is_empty() => {
                if self.selected < PAGE_SIZE {
                    return vec![EngineAction::Noop];
                }
                self.selected -= PAGE_SIZE;
                return self.update();
            }
            0xff54 if !self.candidates.is_empty() => {
                if self.selected + 1 >= self.candidates.len() {
                    return vec![EngineAction::Noop];
                }
                self.selected += 1;
                return self.update();
            }
            0xff52 if !self.candidates.is_empty() => {
                if self.selected == 0 {
                    return vec![EngineAction::Noop];
                }
                self.selected -= 1;
                return self.update();
            }
            0xffc4 if !self.input.is_empty() => {
                self.candidates = vec![romaji::to_katakana(&self.reading(true))];
                self.selected = 0;
                return self.update();
            }
            _ => {}
        }
        if let Some(ch) = key.unicode {
            if ('1'..='9').contains(&ch) && !self.candidates.is_empty() {
                let index = self.selected / PAGE_SIZE * PAGE_SIZE + (ch as usize - '1' as usize);
                if index < self.candidates.len() {
                    self.selected = index;
                    return self.commit();
                }
                return vec![EngineAction::Noop];
            }
            if ch.is_ascii_lowercase()
                || (!self.input.is_empty() && matches!(ch, '\'' | '-' | ',' | '.'))
            {
                let mut actions = if self.candidates.is_empty() {
                    Vec::new()
                } else {
                    self.commit()
                };
                self.input.push(ch);
                actions.extend(self.update());
                return actions;
            }
        }
        if self.input.is_empty() {
            return vec![EngineAction::Forward];
        }
        let mut actions = self.commit();
        actions.push(EngineAction::Forward);
        actions
    }

    fn reset(&mut self) {
        self.clear();
        self.shift_pressed_alone = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use feibai_core::Modifiers;

    fn engine() -> JapaneseEngine {
        let dictionary = Dictionary::parse("ご\t語\t100\nにほん\t日本\t100\n".into()).unwrap();
        JapaneseEngine {
            dictionary,
            input: String::new(),
            candidates: Vec::new(),
            selected: 0,
            english: false,
            shift_pressed_alone: false,
        }
    }

    fn key(engine: &mut JapaneseEngine, keysym: u32, unicode: Option<char>) -> Vec<EngineAction> {
        engine.process_key(&KeyEvent {
            keysym,
            unicode,
            state: KeyState::Press,
            modifiers: Modifiers::default(),
        })
    }

    #[test]
    fn converts_and_commits_a_sentence() {
        let mut engine = engine();
        for c in "nihongo".chars() {
            key(&mut engine, c as u32, Some(c));
        }
        let actions = key(&mut engine, 0x20, Some(' '));
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, EngineAction::UpdatePreedit(s) if s == "日本語"))
        );
        assert!(
            key(&mut engine, 0xff0d, None)
                .iter()
                .any(|a| matches!(a, EngineAction::Commit(s) if s == "日本語"))
        );
    }

    #[test]
    fn supports_kana_backspace_and_number_selection() {
        let mut engine = engine();
        for c in "nihonn".chars() {
            key(&mut engine, c as u32, Some(c));
        }
        key(&mut engine, 0xff08, None);
        key(&mut engine, 0x20, Some(' '));
        assert!(
            key(&mut engine, '1' as u32, Some('1'))
                .iter()
                .any(|a| matches!(a, EngineAction::Commit(s) if s == "日本"))
        );
        key(&mut engine, 'a' as u32, Some('a'));
        key(&mut engine, 0xffc4, None);
        assert!(
            key(&mut engine, 0xff0d, None)
                .iter()
                .any(|a| matches!(a, EngineAction::Commit(s) if s == "ア"))
        );
    }

    #[test]
    fn plus_and_minus_page_candidates_without_changing_mode() {
        let mut engine = engine();
        let data = (0..12)
            .map(|i| format!("あ\t候補{i:02}\t{i}\n"))
            .collect::<String>();
        engine.dictionary = Dictionary::parse(data).unwrap();
        key(&mut engine, 'a' as u32, Some('a'));
        let first = key(&mut engine, 0x20, Some(' '));
        let page = |actions: &[EngineAction]| {
            actions
                .iter()
                .find_map(|action| match action {
                    EngineAction::UpdateSelectedCandidates(candidates, _) => Some(
                        candidates
                            .iter()
                            .map(|candidate| candidate.text.clone())
                            .collect::<Vec<_>>(),
                    ),
                    _ => None,
                })
                .unwrap()
        };
        let first_page = page(&first);
        assert_eq!(first_page.len(), PAGE_SIZE);

        key(&mut engine, 0xffe1, None);
        let next = engine.process_key(&KeyEvent {
            keysym: '+' as u32,
            unicode: Some('+'),
            state: KeyState::Press,
            modifiers: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        });
        engine.process_key(&KeyEvent {
            keysym: 0xffe1,
            unicode: None,
            state: KeyState::Release,
            modifiers: Modifiers::default(),
        });
        let second_page = page(&next);
        assert!(!second_page.is_empty());
        assert_ne!(first_page, second_page);
        assert!(matches!(
            key(&mut engine, '+' as u32, Some('+')).as_slice(),
            [EngineAction::Noop]
        ));
        assert_eq!(page(&key(&mut engine, '-' as u32, Some('-'))), first_page);
        assert!(matches!(
            key(&mut engine, '-' as u32, Some('-')).as_slice(),
            [EngineAction::Noop]
        ));
    }

    #[test]
    fn plus_and_minus_do_not_refresh_single_page() {
        let mut engine = engine();
        key(&mut engine, 'a' as u32, Some('a'));
        key(&mut engine, 0x20, Some(' '));
        for ch in ['+', '-'] {
            assert!(matches!(
                key(&mut engine, ch as u32, Some(ch)).as_slice(),
                [EngineAction::Noop]
            ));
        }
        assert!(
            key(&mut engine, 0xff0d, None)
                .iter()
                .any(|a| matches!(a, EngineAction::Commit(s) if s == "あ"))
        );
        key(&mut engine, 'a' as u32, Some('a'));
        assert!(
            key(&mut engine, '-' as u32, Some('-'))
                .iter()
                .any(|a| matches!(a, EngineAction::UpdatePreedit(s) if s == "あー"))
        );
    }

    #[test]
    fn arrow_keys_select_candidates_across_pages_and_enter_commits() {
        let mut engine = engine();
        let data = (0..12)
            .map(|i| format!("あ\t候補{i:02}\t{i}\n"))
            .collect::<String>();
        engine.dictionary = Dictionary::parse(data).unwrap();
        key(&mut engine, 'a' as u32, Some('a'));
        key(&mut engine, 0x20, Some(' '));
        assert!(matches!(
            key(&mut engine, 0xff52, None).as_slice(),
            [EngineAction::Noop]
        ));

        for expected in 1..=PAGE_SIZE {
            let actions = key(&mut engine, 0xff54, None);
            assert!(actions.iter().any(|action| matches!(
                action,
                EngineAction::UpdateSelectedCandidates(_, selected)
                    if *selected == expected % PAGE_SIZE
            )));
        }
        let actions = key(&mut engine, 0xff52, None);
        assert!(actions.iter().any(|action| matches!(
            action, EngineAction::UpdateSelectedCandidates(_, selected) if *selected == PAGE_SIZE - 1
        )));
        let actions = key(&mut engine, 0xff53, None);
        let (last_page, selected) = actions
            .iter()
            .find_map(|action| match action {
                EngineAction::UpdateSelectedCandidates(candidates, selected) => {
                    Some((candidates, *selected))
                }
                _ => None,
            })
            .unwrap();
        let expected = last_page[selected].text.clone();
        assert!(matches!(
            key(&mut engine, 0xff54, None).as_slice(),
            [EngineAction::Noop]
        ));
        assert!(
            key(&mut engine, 0xff0d, None)
                .iter()
                .any(|action| matches!(action, EngineAction::Commit(text) if text == &expected))
        );
    }

    #[test]
    fn left_right_switch_pages_and_number_selects_on_current_page() {
        let mut engine = engine();
        let data = (0..12)
            .map(|i| format!("あ\t候補{i:02}\t{i}\n"))
            .collect::<String>();
        engine.dictionary = Dictionary::parse(data).unwrap();
        key(&mut engine, 'a' as u32, Some('a'));
        key(&mut engine, 0x20, Some(' '));
        assert!(matches!(
            key(&mut engine, 0xff51, None).as_slice(),
            [EngineAction::Noop]
        ));
        let actions = key(&mut engine, 0xff53, None);
        let expected = actions
            .iter()
            .find_map(|action| match action {
                EngineAction::UpdateSelectedCandidates(candidates, 0) => {
                    Some(candidates[1].text.clone())
                }
                _ => None,
            })
            .unwrap();
        assert!(matches!(
            key(&mut engine, 0xff53, None).as_slice(),
            [EngineAction::Noop]
        ));
        assert!(
            key(&mut engine, '2' as u32, Some('2'))
                .iter()
                .any(|action| matches!(action, EngineAction::Commit(text) if text == &expected))
        );
    }
}
