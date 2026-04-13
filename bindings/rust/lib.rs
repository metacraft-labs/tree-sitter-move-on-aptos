//! Move-on-Aptos grammar for tree-sitter.
use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_move_on_aptos() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for Move-on-Aptos.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_move_on_aptos) };

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Move-on-Aptos grammar");
    }
}
