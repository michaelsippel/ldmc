
use {
    crate::{
    parser::*,
    SourceChars,SourceIter
    },
    laddertypes::parser::*,
    std::sync::{Arc, RwLock}
};

#[test]
fn test_parser_morphdef1() {
    let mut ctx = laddertypes::Context::new();

    let mut source_chars = SourceChars{
        source: Arc::new(RwLock::new(SourceIter {
            position: 0,
            chars: "morph my_morph_def : A ~ B --> A ~ C = ```impl```;".chars()
        }))
    };

    let mut info = Vec::new();
    let toks = source_chars.morphbase_tokens().peekable();

    let result = ctx.parse_morphdef(toks, &mut source_chars, &mut info);

    assert_eq!(
        result,
        Ok((
            morphbase_ast::DefCMorph {
                morph_name: "my_morph_def".into(),
                morph_type: ctx.parse("A ~ B --> A ~ C").expect("cant parse type"),
                source: "impl".into()
            }
        ))
    );
}

#[test]
fn test_parser_typedef1() {
    let mut ctx = laddertypes::Context::new();

    let mut source_chars = SourceChars{
        source: Arc::new(RwLock::new(SourceIter {
            position: 0,
            chars: "type A = B ~ C;".chars()
        }))
    };

    let mut info = Vec::new();
    let toks = source_chars.morphbase_tokens().peekable();

    let result = ctx.parse_typedef(toks, &mut source_chars, &mut info);

    assert_eq!(
        result,
        Ok((
            morphbase_ast::DefType {
                type_name: "A".into(),
                type_value: ctx.parse("B ~ C").expect("cant parse type"),
            }
        ))
    );
}

