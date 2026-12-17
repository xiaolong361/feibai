use super::*;

fn event(keysym: u32, unicode: Option<char>, state: KeyState, modifiers: Modifiers) -> KeyEvent {
    KeyEvent {
        keysym,
        unicode,
        state,
        modifiers,
    }
}

fn toggle_japanese(engine: &mut MultilingualEngine) -> Vec<EngineAction> {
    let modifiers = Modifiers {
        ctrl: true,
        shift: true,
        ..Modifiers::default()
    };
    engine.process_key(&event(0xffe1, None, KeyState::Press, modifiers));
    let actions = engine.process_key(&event('J' as u32, Some('J'), KeyState::Press, modifiers));
    engine.process_key(&event('J' as u32, Some('J'), KeyState::Press, modifiers));
    engine.process_key(&event('J' as u32, Some('J'), KeyState::Release, modifiers));
    engine.process_key(&event(0xffe1, None, KeyState::Release, modifiers));
    actions
}

fn shift(engine: &mut MultilingualEngine) {
    engine.process_key(&event(0xffe1, None, KeyState::Press, Modifiers::default()));
    engine.process_key(&event(
        0xffe1,
        None,
        KeyState::Release,
        Modifiers::default(),
    ));
}

#[test]
fn switches_languages_and_converts_with_mozc_dictionary() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/dicts");
    let chinese = PinyinEngine::from_file(root.join("feibai.base.dict.yaml")).unwrap();
    let mut engine = MultilingualEngine::new(chinese, root.join("feibai.ja.dict.tsv"));

    shift(&mut engine);
    assert!(!engine.chinese.is_chinese_mode());
    shift(&mut engine);
    assert!(engine.chinese.is_chinese_mode());
    engine.process_key(&event(
        'n' as u32,
        Some('n'),
        KeyState::Press,
        Modifiers::default(),
    ));
    let actions = toggle_japanese(&mut engine);
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, EngineAction::Commit(s) if s == "n"))
    );
    assert!(engine.japanese_active);
    for ch in "nihongo".chars() {
        engine.process_key(&event(
            ch as u32,
            Some(ch),
            KeyState::Press,
            Modifiers::default(),
        ));
    }
    let actions = engine.process_key(&event(
        ' ' as u32,
        Some(' '),
        KeyState::Press,
        Modifiers::default(),
    ));
    assert!(actions.iter().any(
        |a| matches!(a, EngineAction::UpdateSelectedCandidates(c, _) if c.iter().any(|x| x.text == "日本語"))
    ));
    let actions = engine.process_key(&event(0xff0d, None, KeyState::Press, Modifiers::default()));
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, EngineAction::Commit(s) if s == "日本語"))
    );
    shift(&mut engine);
    let actions = engine.process_key(&event(
        'a' as u32,
        Some('a'),
        KeyState::Press,
        Modifiers::default(),
    ));
    assert!(actions.iter().any(|a| matches!(a, EngineAction::Forward)));
    shift(&mut engine);
    let actions = engine.process_key(&event(
        'a' as u32,
        Some('a'),
        KeyState::Press,
        Modifiers::default(),
    ));
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, EngineAction::UpdatePreedit(s) if s == "あ"))
    );
    toggle_japanese(&mut engine);
    assert!(!engine.japanese_active);
    assert!(engine.chinese.is_chinese_mode());
}
