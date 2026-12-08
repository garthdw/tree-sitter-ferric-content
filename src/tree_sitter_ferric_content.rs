//! ferric-oxide's content format. `src/parser.c` is generated from
//! `grammar.js` by `tree-sitter generate`; edit the grammar, not the C.

use tree_sitter_language::LanguageFn;

unsafe extern "C" {
    fn tree_sitter_ferric_content() -> *const ();
}

pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_ferric_content) };

pub const HIGHLIGHTS_QUERY: &str = include_str!("../queries/highlights.scm");

#[cfg(test)]
mod tests {
    use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator};

    #[test]
    fn the_grammar_loads() -> Result<(), tree_sitter::LanguageError> {
        Parser::new().set_language(&super::LANGUAGE.into())
    }

    #[test]
    fn the_highlight_query_captures_each_kind_of_token() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"// ships
ships {
    new Ship2 : Ship1 {
        name: "A \"B\"";
        speed: -1.5;
        live: true;
        weapons: add ["laser"];
        hull { hp: 100; }
        engine: delete;
    }
    delete OldShip;
}
"#;
        let language = super::LANGUAGE.into();
        let mut parser = Parser::new();
        parser.set_language(&language)?;
        let tree = parser.parse(source, None).ok_or("parse was cancelled")?;
        let query = Query::new(&language, super::HIGHLIGHTS_QUERY)?;

        let mut highlights = Vec::new();
        let mut cursor = QueryCursor::new();
        let mut captures = cursor.captures(&query, tree.root_node(), source.as_bytes());
        while let Some((query_match, index)) = captures.next() {
            let capture = query_match
                .captures()
                .get(*index)
                .ok_or("capture out of range")?;
            let name = query
                .capture_names()
                .get(capture.index as usize)
                .ok_or("capture name out of range")?;
            highlights.push((capture.node.utf8_text(source.as_bytes())?, *name));
        }

        assert_eq!(
            highlights,
            [
                ("// ships", "comment"),
                ("ships", "module"),
                ("new", "keyword"),
                ("Ship2", "type.definition"),
                ("Ship1", "type"),
                ("name", "property"),
                (r#""A \"B\"""#, "string"),
                (r#"\""#, "string.escape"),
                (r#"\""#, "string.escape"),
                ("speed", "property"),
                ("-1.5", "number"),
                ("live", "property"),
                ("true", "boolean"),
                ("weapons", "property"),
                ("add", "keyword"),
                (r#""laser""#, "string"),
                ("hull", "property"),
                ("hp", "property"),
                ("100", "number"),
                ("engine", "property"),
                ("delete", "keyword"),
                ("delete", "keyword"),
                ("OldShip", "type"),
            ]
        );
        Ok(())
    }
}
