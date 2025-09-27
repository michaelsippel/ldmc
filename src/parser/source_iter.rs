
//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

use laddertypes::lexer::{LadderTypeLexer, LadderTypeToken};
use rocket::figment::Source;
use tiny_diagnostics::{InputRegionTag, input_source::InputSource};
use std::{cell::RefCell, sync::{Arc,RwLock}};

use crate::parser::lexer::{LexError, MorphismBaseLexer, MorphismBaseToken};

//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

pub struct SourceIter<CharsIt>
where CharsIt: Iterator<Item = char>
{
    pub chars: CharsIt,
    pub position: usize,
}

impl<CharsIt> Iterator for SourceIter<CharsIt>
where CharsIt: Iterator<Item = char> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        let res = self.chars.next();

        if res.is_some() {
            self.position += 1;
        }

        res
    }
}

impl<CharsIt> SourceIter<CharsIt>
where CharsIt: Iterator<Item = char> {
    pub fn get_position(&self) -> usize {
        self.position
    }
}


//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

pub struct SourceChars<CharsIt>
where CharsIt: Iterator<Item = char> {
    pub source: Arc<RwLock<SourceIter<CharsIt>>>
}

impl<CharsIt> Clone for SourceChars<CharsIt>
where CharsIt: Iterator<Item = char> {
    fn clone(&self) -> Self {
        SourceChars { source: self.source.clone() }
    }
}

impl<CharsIt> Iterator for SourceChars<CharsIt>
where CharsIt: Iterator<Item = char> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        self.source.write().unwrap().next()
    }
}


//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

pub struct SourceLadderTypeTokens<CharsIt>
where CharsIt: Iterator<Item = char> {
    source: SourceChars<CharsIt>,
    tokens: LadderTypeLexer<
        SourceChars<CharsIt>
    >
}

impl<CharsIt> Iterator for SourceLadderTypeTokens<CharsIt>
where CharsIt: Iterator<Item = char> {
    type Item = (InputRegionTag, Result<LadderTypeToken, laddertypes::lexer::LexError>);

    fn next(&mut self) -> Option<Self::Item> {
        self.tokens.next()
    }
}

impl<CharsIt> SourceLadderTypeTokens<CharsIt>
where CharsIt: Iterator<Item = char> {
    pub fn get_position(&self) -> usize {
        self.source.source.read().unwrap().get_position()
    }
}


//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\


pub struct SourceMorphbaseTokens<CharsIt>
where CharsIt: Iterator<Item = char> {
    source: SourceChars<CharsIt>,
    tokens: MorphismBaseLexer<CharsIt>
}

impl<CharsIt> Iterator for SourceMorphbaseTokens<CharsIt>
where CharsIt: Iterator<Item = char> {
    type Item = (InputRegionTag, Result<MorphismBaseToken, LexError>);

    fn next(&mut self) -> Option<Self::Item> {
        self.tokens.next()
    }
}

impl<CharsIt> SourceMorphbaseTokens<CharsIt>
where CharsIt: Iterator<Item = char> {
    pub fn get_position(&self) -> usize {
        self.source.source.read().unwrap().get_position()
    }
}


//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

impl<CharsIt> SourceChars<CharsIt>
where CharsIt: Iterator<Item = char> {
    pub fn morphbase_tokens(&self) -> SourceMorphbaseTokens<CharsIt> {
        let mut tokens = MorphismBaseLexer::from_source_chars(self.clone());
        SourceMorphbaseTokens {
            source: self.clone(),
            tokens
        }
    }

    pub fn laddertype_tokens(&self) -> SourceLadderTypeTokens<CharsIt> {
        let mut tokens = LadderTypeLexer::from(self.clone());
        tokens.position = self.get_position();
        SourceLadderTypeTokens {
            source: self.clone(),
            tokens
        }
    }


    pub fn get_position(&self) -> usize {
        self.source.read().unwrap().get_position()
    }
}
