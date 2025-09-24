
//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

use laddertypes::input_region::InputRegionTag;

#[derive(PartialEq, Eq, Clone, Debug)]
pub enum MorphismBaseToken {
    Symbol( String ),
    TypeToken(laddertypes::lexer::LadderTypeToken),
    KeywordHeader,
    KeywordMorph,
    KeywordType,
    AssignType,
    AssignValue,
    Quote( String ),
    Delim,
}


#[derive(PartialEq, Eq, Clone, Debug)]
pub enum LexError {
    InvalidQuote
}

//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

#[derive(PartialEq, Eq, Clone, Debug)]
enum LexerState {
    Any,
    Sym( String ),
    BeginQuote( usize ),
    EndQuote( usize, String ),
}

impl LexerState {
    fn into_token(self) -> Option<MorphismBaseToken> {
        match self {
            LexerState::Any => None,
            LexerState::Sym(s) => {
                if s == "morph" {
                    Some(MorphismBaseToken::KeywordMorph)
                } else if s == "type" {
                    Some(MorphismBaseToken::KeywordType)
                } else {
                    Some(MorphismBaseToken::Symbol(s))
                }
            },
            LexerState::BeginQuote(n) => {
                None
            }
            LexerState::EndQuote(n, s) => {
                if n == 3 {
                    Some(MorphismBaseToken::Quote(s))
                } else {
                    None
                }
            }
        }
    }
}

//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\

pub struct MorphismBaseLexer<It>
where It: std::iter::Iterator<Item = char>
{
    chars: std::iter::Peekable<It>,
    position: usize,
    current_region: InputRegionTag
}

impl<It> MorphismBaseLexer<It> where It: std::iter::Iterator<Item = char> {
    fn advance_region(&mut self) -> Option<char> {
        self.position += 1;
        self.current_region.end += 1;
        self.chars.next()
    }
}

impl<It> From<It> for MorphismBaseLexer<It>
where It: Iterator<Item = char>
{
    fn from(chars: It) -> Self {
        MorphismBaseLexer {
            chars: chars.peekable(),
            position: 0,
            current_region: InputRegionTag { begin: 0, end: 0 }
        }
    }
}

impl<It> Iterator for MorphismBaseLexer<It>
where It: Iterator<Item = char>
{
    type Item = (InputRegionTag, Result<MorphismBaseToken, LexError>);

    fn next(&mut self) -> Option<Self::Item> {
        let mut state = LexerState::Any;

        self.current_region.begin = self.position;
        self.current_region.end   = self.position;

        while let Some(c) = self.chars.peek() {
            match &mut state {

                // determine token type
                LexerState::Any => {
                    if c.is_whitespace() {
                        self.advance_region();
                        self.current_region.begin += 1;
                    } else {
                        match c {
                            ':' => {
                                self.advance_region();
                                return Some((self.current_region, Ok(MorphismBaseToken::AssignType)));
                            },
                            '=' => {
                                self.advance_region();
                                return Some((self.current_region, Ok(MorphismBaseToken::AssignValue)));
                            },
                            ';' => {
                                self.advance_region();
                                return Some((self.current_region, Ok(MorphismBaseToken::Delim)));
                            },
                            '`' => {
                                state = LexerState::BeginQuote(0);
                            },
                            c => {
                                state = LexerState::Sym( String::new() );
                            }
                        }
                    }
                }

                LexerState::BeginQuote(n) => {
                    match c {
                        '`' => {
                            if *n < 3 {
                                self.advance_region();
                                *n += 1;
                            } else {
                                return Some((self.current_region, Err(LexError::InvalidQuote)));
                            }
                        }
                        _ => {
                            if *n == 3 {
                                state = LexerState::EndQuote(0, String::new());
                            } else {
                                state = LexerState::Sym( std::iter::repeat_n('`', *n).collect::<String>() );
                            }
                        }
                    }
                }

                LexerState::EndQuote(n, s) => {
                    match self.advance_region().unwrap() {
                        '`' => {
                            *n += 1;
                            if let Some(token) = state.clone().into_token() {
                                return Some((self.current_region, Ok(token)));
                            }
                        }
                        c => {
                            for i in 0..*n { s.push('`'); }
                            *n = 0;

                            s.push(c);
                        }
                    }
                },
                _ => {
                    if c.is_whitespace()
                    || *c == '='
                    || *c == ':'
                    || *c == ';'
                    {
                        // finish the current token
                        if let Some(token) = state.clone().into_token() {
                            return Some((self.current_region, Ok(token)));
                        }
                    } else {
                        match &mut state {
                            LexerState::Sym(s) => {
                                // append to the current token
                                s.push(self.advance_region().unwrap());
                            },
                            _ => {
                                unreachable!()
                            }
                        }
                    }
                }
            }
        }

        if let Some(token) = state.into_token() {
            Some((self.current_region, Ok(token)))
        } else {
            None
        }
    }
}

//<<<<>>>><<>><><<>><<<*>>><<>><><<>><<<<>>>>\\
