use std::path::PathBuf;

use feibai_core::{Engine, EngineAction, KeyEvent, KeyState, Modifiers, log_error, log_info};
use feibai_japanese::JapaneseEngine;
use feibai_pinyin::PinyinEngine;

pub struct MultilingualEngine {
    chinese: PinyinEngine,
    japanese: Option<JapaneseEngine>,
    japanese_path: PathBuf,
    japanese_active: bool,
    shortcut_pressed: bool,
}

impl MultilingualEngine {
    pub fn new(chinese: PinyinEngine, japanese_path: PathBuf) -> Self {
        Self {
            chinese,
            japanese: None,
            japanese_path,
            japanese_active: false,
            shortcut_pressed: false,
        }
    }

    fn active(&mut self) -> &mut dyn Engine {
        if self.japanese_active {
            self.japanese.as_mut().expect("active Japanese engine")
        } else {
            &mut self.chinese
        }
    }
}

impl Engine for MultilingualEngine {
    fn process_key(&mut self, key: &KeyEvent) -> Vec<EngineAction> {
        let is_j = key.keysym == u32::from('j') || key.keysym == u32::from('J');
        if is_j && key.state == KeyState::Release && std::mem::take(&mut self.shortcut_pressed) {
            return vec![EngineAction::Noop];
        }
        if is_j
            && key.state == KeyState::Press
            && key.modifiers.ctrl
            && key.modifiers.shift
            && !key.modifiers.alt
            && !key.modifiers.super_
        {
            if self.shortcut_pressed {
                return vec![EngineAction::Noop];
            }
            self.shortcut_pressed = true;
            // Cancel Shift-alone tracking in the outgoing engine.
            self.active().process_key(key);
            if !self.japanese_active && self.japanese.is_none() {
                match JapaneseEngine::from_file(&self.japanese_path) {
                    Ok(engine) => self.japanese = Some(engine),
                    Err(error) => {
                        log_error!("{error}; Japanese mode unavailable");
                        return vec![EngineAction::Noop];
                    }
                }
            }
            let enter = KeyEvent {
                keysym: 0xff0d,
                unicode: None,
                modifiers: Modifiers::default(),
                state: KeyState::Press,
            };
            let mut actions: Vec<_> = self
                .active()
                .process_key(&enter)
                .into_iter()
                .filter(|action| matches!(action, EngineAction::Commit(_)))
                .collect();
            self.active().reset();
            self.japanese_active = !self.japanese_active;
            if self.japanese_active {
                self.japanese
                    .as_mut()
                    .expect("Japanese engine loaded")
                    .activate();
            }
            log_info!(
                "input language: {}",
                if self.japanese_active {
                    "Japanese"
                } else {
                    "Chinese"
                }
            );
            actions.push(EngineAction::UpdatePreedit(String::new()));
            actions.push(EngineAction::UpdateCandidates(Vec::new()));
            return actions;
        }
        self.active().process_key(key)
    }

    fn reset(&mut self) {
        self.chinese.reset();
        if let Some(engine) = &mut self.japanese {
            engine.reset();
        }
        self.shortcut_pressed = false;
    }
}

#[cfg(test)]
mod tests;
