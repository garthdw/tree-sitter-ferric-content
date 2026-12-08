//! ferric-oxide's content format. `src/parser.c` is generated from
//! `grammar.js` by `tree-sitter generate`; edit the grammar, not the C.

use tree_sitter_language::LanguageFn;

unsafe extern "C" {
    fn tree_sitter_ferric_content() -> *const ();
}

pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_ferric_content) };

#[cfg(test)]
mod tests {
    #[test]
    fn the_grammar_loads() -> Result<(), tree_sitter::LanguageError> {
        tree_sitter::Parser::new().set_language(&super::LANGUAGE.into())
    }
}
