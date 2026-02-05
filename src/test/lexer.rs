use crate::parser::lexer::*;
use laddertypes::lexer::*;
use tiny_diagnostics::InputRegionTag;

//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

#[test]
fn test_lexer_symbol() {
    let mut lex = MorphismBaseLexer::from("symbol".chars());

    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 0, end: 6 },
            Ok(MorphismBaseToken::Symbol("symbol".into()))
        ))
    );
    assert_eq!(lex.next(), None);
}

#[test]
fn test_lexer_keyword_type() {
    let mut lex = MorphismBaseLexer::from("type".chars());

    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 0, end: 4 },
            Ok(MorphismBaseToken::KeywordType)
        ))
    );
    assert_eq!(lex.next(), None);
}

#[test]
fn test_lexer_keyword_morph() {
    let mut lex = MorphismBaseLexer::from("morph".chars());

    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 0, end: 5 },
            Ok(MorphismBaseToken::KeywordMorph)
        ))
    );
    assert_eq!(lex.next(), None);
}

#[test]
fn test_lexer_quote() {
    let mut lex = MorphismBaseLexer::from("```quoted text```".chars());

    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 0, end: 17 },
            Ok(MorphismBaseToken::Quote("quoted text".into()))
        ))
    );
    assert_eq!(lex.next(), None);
}

#[test]
fn test_lexer_typedef1() {
    let mut lex = MorphismBaseLexer::from("type X = A ~ B ~ C;".chars());

    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 0, end: 4 },
            Ok(MorphismBaseToken::KeywordType)
        ))
    );

    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 6, end: 7 },
            Ok(MorphismBaseToken::Symbol("X".into()))
        ))
    );
    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 8, end: 9 },
            Ok(MorphismBaseToken::AssignValue)
        ))
    );
    
    let mut lt_lexer = lex.laddertype_lexer();
    assert_eq!(
        lt_lexer.next(),
        Some((
            InputRegionTag { begin: 9, end: 10 },
            Ok(LadderTypeToken::Symbol("A".into()))
        ))
    );
    assert_eq!(
        lt_lexer.next(),
        Some((
            InputRegionTag { begin: 11, end: 12 },
            Ok(LadderTypeToken::Ladder)
        ))
    );
    assert_eq!(
        lt_lexer.next(),
        Some((
            InputRegionTag { begin: 13, end: 14 },
            Ok(LadderTypeToken::Symbol("B".into()))
        ))
    );
    assert_eq!(
        lt_lexer.next(),
        Some((
            InputRegionTag { begin: 15, end: 16 },
            Ok(LadderTypeToken::Ladder)
        ))
    );
    assert_eq!(
        lt_lexer.next(),
        Some((
            InputRegionTag { begin: 17, end: 18 },
            Ok(LadderTypeToken::Symbol("C".into()))
        ))
    );

    /*
      The ladder type lexer will terminate on ';' outside of a struct
      however the delimiter will already be consumed by peek().
    */
    /*
    assert_eq!(
        lex.next(),
        Some((
            InputRegionTag { begin: 18, end: 19 },
            Ok(MorphismBaseToken::Delim)
        ))
    );
    */
}
