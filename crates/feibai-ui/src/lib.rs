mod renderer;
pub use renderer::{CandidateRenderer, RenderConfig, RenderedFrame, Theme};

#[cfg(test)]
mod tests {
    use super::*;
    use feibai_core::Candidate;

    #[test]
    fn render_produces_non_empty_buffer() {
        let mut renderer = CandidateRenderer::new(RenderConfig::default());
        let candidates = vec![
            Candidate { text: "你".into(), comment: None },
            Candidate { text: "妮".into(), comment: None },
            Candidate { text: "尼".into(), comment: None },
        ];
        let frame = renderer.render("ni", &candidates, None).unwrap();
        assert!(frame.width > 0 && frame.height > 0);
        assert_eq!(frame.data.len(), (frame.width * frame.height * 4) as usize);
    }

    #[test]
    fn render_empty_returns_none() {
        let mut renderer = CandidateRenderer::new(RenderConfig::default());
        assert!(renderer.render("", &[], None).is_none());
    }

    #[test]
    fn render_preedit_only() {
        let mut renderer = CandidateRenderer::new(RenderConfig::default());
        let frame = renderer.render("zhong", &[], None).unwrap();
        assert!(frame.width > 0 && frame.height > 0);
    }

    #[test]
    fn selection_is_visible_in_rendered_frame() {
        let mut renderer = CandidateRenderer::new(RenderConfig::default());
        let candidates = vec![
            Candidate { text: "one".into(), comment: None },
            Candidate { text: "two".into(), comment: None },
        ];
        let first = renderer.render("a", &candidates, Some(0)).unwrap();
        let second = renderer.render("a", &candidates, Some(1)).unwrap();
        let none = renderer.render("a", &candidates, None).unwrap();
        assert_ne!(first.data, second.data);
        assert_ne!(first.data, none.data);
    }
}
