use nucleo::{
    Config, Matcher, Utf32String,
    pattern::{AtomKind, CaseMatching, Normalization, Pattern},
};

/// A cached index of just the current source. IDs point into domain state.
/// Pattern::new forces fuzzy matching; punctuation cannot enable regex/exact operators.
pub struct SearchIndex {
    items: Vec<(String, Utf32String)>,
    matcher: Matcher,
}
impl Default for SearchIndex {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            matcher: Matcher::new(Config::DEFAULT),
        }
    }
}
impl SearchIndex {
    pub fn replace(&mut self, items: impl IntoIterator<Item = (String, String)>) {
        self.items = items
            .into_iter()
            .map(|(id, text)| (id, Utf32String::from(text)))
            .collect();
    }
    pub fn filter(&mut self, query: &str) -> Vec<String> {
        if query.trim().is_empty() {
            return self.items.iter().map(|(id, _)| id.clone()).collect();
        }
        let pattern = Pattern::new(
            query,
            CaseMatching::Ignore,
            Normalization::Never,
            AtomKind::Fuzzy,
        );
        // Retain original source ordering. Search only filters the browser.
        self.items
            .iter()
            .filter(|(_, text)| pattern.score(text.slice(..), &mut self.matcher).is_some())
            .map(|(id, _)| id.clone())
            .collect()
    }
}
