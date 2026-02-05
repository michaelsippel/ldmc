pub mod source_iter;
pub mod lexer;

use {
    crate::{morphism::LdmcPrimMorph,
        parser::{lexer::{LexError, MorphismBaseLexer, MorphismBaseToken}, morphbase_ast::CHeader, source_iter::{SourceChars, SourceIter, SourceLadderTypeTokens, SourceMorphbaseTokens}}
    },
    laddertypes::{
        BimapTypeDict, ContextPtr, LayeredContext, MorphismBase, TypeDict, TypeKind, TypeTerm, lexer::LadderTypeToken, morphism::MorphismType, parser::*
    },
    std::{cell::RefCell, iter::Peekable, sync::{Arc, RwLock}},
    tiny_ansi::TinyAnsi,
    tiny_diagnostics::{InputRegionTag, ParseInfo, input_source::StringSource, print_diagnostic}
};


pub struct MorphismRequest {
    pub morph_name: String,
    pub morph_type: MorphismType
}

pub mod morphbase_ast {

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct DefType{
        pub type_name: String,
        pub type_value: laddertypes::TypeTerm
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct CHeader(pub String);

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct DefCMorph {
       pub morph_name: String,
       pub morph_type: laddertypes::TypeTerm,
       pub source: String
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Module {
        pub type_defs: Vec< DefType >,

        pub headers: Vec< CHeader >,
        pub morph_defs: Vec< DefCMorph >,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Expr {
        Header(CHeader),
        DefType(DefType),
        DefMorph(DefCMorph),
        Module(Module)
    }

}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseInfoType {
    Debug(String),
    InvalidMorphname(String),
    LadderTypeInfo(laddertypes::parser::ParseInfoType)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    UnexpectedEnd,
    UnexpectedToken,
    MorphnameAlreadyUsed,
    InvalidMorphname,
    InvalidMorphtype,
    LadderTypeError( laddertypes::parser::ParseError ),
    LexError( LexError )
}

pub fn parse_expect<It>(
    tokens: &mut Peekable<It>,
    expected_token: MorphismBaseToken,
) -> Result<(), (InputRegionTag, ParseError)>
where It: Iterator<Item = (InputRegionTag, Result<MorphismBaseToken, LexError>)>
{
    match tokens.next() {
        Some((region, Ok(t))) => {
            if t == expected_token {
                Ok(())
            } else {
                eprintln!("expected {expected_token:?}, found {t:?}");
                Err((region, ParseError::UnexpectedToken))
            }
        }
        Some((region, Err(err))) => Err((region, ParseError::LexError(err))),
        None => Err((InputRegionTag::default(), ParseError::UnexpectedEnd)),
    }
}

pub trait ParseMorphismBase : ParseLadderType {
    fn parse_morphbase<It>(
        &mut self,
        req_chars: &mut SourceChars<It>,
        info: &mut Vec< ParseInfo<ParseInfoType> >
    ) -> Result< morphbase_ast::Module, (InputRegionTag, ParseError) >
    where It: Iterator<Item = char>
    {
        let mut headers = Vec::new();
        let mut morph_defs = Vec::new();
        let mut type_defs = Vec::new();

        loop {
            let mut tokens = req_chars.morphbase_tokens().peekable();
            let tok = tokens.peek().cloned();

            match tok {
                Some((header_region, Ok(MorphismBaseToken::Quote(header_src)))) => {
                    tokens.next();
                    headers.push(morphbase_ast::CHeader(header_src.clone()));
                },
                Some((region, Ok(MorphismBaseToken::KeywordMorph))) => {
                    morph_defs.push(self.parse_morphdef(tokens, &mut req_chars.clone(), info)?);
                }
                Some((region, Ok(MorphismBaseToken::KeywordType))) => {
                    type_defs.push(self.parse_typedef(tokens, &mut req_chars.clone(), info)?);
                }
                Some((region, Ok(_))) => {
                    return Err((region, ParseError::UnexpectedToken));
                }
                Some((region, Err(lexerr))) => {
                    return Err((region, ParseError::LexError(lexerr.clone())));
                }
                None => {

                    break;
                }
            }
        }

        Ok(morphbase_ast::Module {
            type_defs,
            headers,
            morph_defs
        })
    }

    fn parse_type<It>(
        &mut self,
        info: &mut Vec<ParseInfo<ParseInfoType>>,
        chars: &mut SourceChars<It>
    ) -> Result< (InputRegionTag, TypeTerm), (InputRegionTag, ParseError) >
    where It: Iterator<Item = char>
    {
        let mut type_tokens = chars.laddertype_tokens().peekable();

        let mut ty_info = Vec::new();
        let ty_result = self.parse_top(&mut type_tokens, &mut ty_info);

        info.append( &mut ty_info.into_iter().map(|i| ParseInfo {
            char_range: i.char_range,
            info: ParseInfoType::LadderTypeInfo(i.info)
        }).collect() );

        match ty_result {
            Ok((mut type_region, t)) => Ok((type_region, t)),
            Err((mut type_region, err)) => Err((type_region, ParseError::LadderTypeError(err)))
        }
    }

    fn parse_morphdef<It>(
        &mut self,
        mut tokens: Peekable<SourceMorphbaseTokens<It>>,
        src_chars: &mut SourceChars<It>,
        info: &mut Vec< ParseInfo<ParseInfoType> >
    ) -> Result< morphbase_ast::DefCMorph, (InputRegionTag, ParseError) >
    where It: Iterator<Item = char>
    {
        //let mut tokens = req_chars.morphbase_tokens().peekable();
        parse_expect(&mut tokens, MorphismBaseToken::KeywordMorph)?;

        match tokens.next() {
            Some((region, Ok( MorphismBaseToken::Symbol(morph_name) ))) => {
                parse_expect(&mut tokens, MorphismBaseToken::AssignType)?;

                let first_c = morph_name.chars().next().unwrap_or(' ');
                if !first_c.is_alphabetic() {
                    info.push(ParseInfo { char_range: region, info: ParseInfoType::InvalidMorphname(morph_name.clone()) });
                }

                let (mut type_region, t) = self.parse_type( info, src_chars )?;
                //parse_expect(&mut tok, MorphismBaseToken::AssignValue)?;

                match tokens.next() {
                    Some((region, Ok(MorphismBaseToken::Quote(source)))) => {

                        parse_expect(&mut tokens, MorphismBaseToken::Delim)?;

                        if let Some(morph_type) = t.clone().into_morphism_type() {
                            Ok(morphbase_ast::DefCMorph {
                                morph_name,
                                morph_type: t,
                                source,
                            })
                        } else {
                            Err((type_region, ParseError::InvalidMorphtype))
                        }
                    }

                    Some(_) => {
                        Err((region, ParseError::UnexpectedToken))
                    }

                    None => {
                        Err((region, ParseError::UnexpectedEnd))
                    }
                }
            }
            Some((region, Ok(_tok))) => {
                Err((region, ParseError::UnexpectedToken))
            }
            Some((region, Err(err))) => Err((region, ParseError::LexError(err))),
            None => Err((InputRegionTag::default(), ParseError::UnexpectedEnd)),
        }
    }


    fn parse_typedef<It>(
        &mut self,
        mut tokens: Peekable<SourceMorphbaseTokens<It>>,
        src_chars: &mut SourceChars<It>,
        info: &mut Vec< ParseInfo<ParseInfoType> >
    ) -> Result< morphbase_ast::DefType, (InputRegionTag, ParseError) >
    where It: Iterator<Item = char>
    {
        parse_expect(&mut tokens, MorphismBaseToken::KeywordType)?;

        match tokens.next() {
            Some((region, Ok( MorphismBaseToken::Symbol(type_name) ))) => {
                parse_expect(&mut tokens, MorphismBaseToken::AssignValue)?;

                let (mut type_region, t) = self.parse_type( info, src_chars )?;
                if src_chars.get_position() > 0 {
                    type_region.end = src_chars.get_position()-1;
                }

                // the ';' delimiter token will be consumed by the ladder type lexer
                //parse_expect(&mut tokens, MorphismBaseToken::Delim)?;

                Ok(morphbase_ast::DefType {
                    type_name,
                    type_value: t,
                })
            }
            Some((region, Ok(_tok))) => {
                Err((region, ParseError::UnexpectedToken))
            }
            Some((region, Err(err))) => Err((region, ParseError::LexError(err))),
            None => Err((InputRegionTag::default(), ParseError::UnexpectedEnd)),
        }
    }
}

pub trait ParseMorphismType : ParseLadderType {
    fn parse_type<It>(
        &mut self,
        info: &mut Vec<ParseInfo<ParseInfoType>>,
        chars: &mut SourceChars<It>
    ) -> Result< (InputRegionTag, TypeTerm), (InputRegionTag, ParseError) >
    where It: Iterator<Item = char>
    {
        let mut type_tokens = chars.laddertype_tokens().peekable();

        let mut ty_info = Vec::new();
        let ty_result = self.parse_top(&mut type_tokens, &mut ty_info);

        info.append( &mut ty_info.into_iter().map(|i| ParseInfo {
            char_range: i.char_range,
            info: ParseInfoType::LadderTypeInfo(i.info)
        }).collect() );

        match ty_result {
            Ok((mut type_region, t)) => Ok((type_region, t)),
            Err((mut type_region, err)) => Err((type_region, ParseError::LadderTypeError(err)))
        }
    }


    fn parse_request<It>(
        &mut self,
        req_chars: SourceChars<It>,
        info: &mut Vec< ParseInfo<ParseInfoType> >
    ) -> Result< MorphismRequest, (InputRegionTag, ParseError) >
    where It: Iterator<Item = char> {
        let mut tokens = req_chars.morphbase_tokens().peekable();

        match tokens.next() {
            Some((region, Ok( MorphismBaseToken::Symbol(morph_name) ))) => {
                parse_expect(&mut tokens, MorphismBaseToken::AssignType)?;

                let pos = req_chars.get_position();

                // validate that morphism name is valid
                let first_c = morph_name.chars().next().unwrap_or(' ');
                if !first_c.is_alphabetic() && first_c != '_' {
                    info.push(ParseInfo { char_range: region, info: ParseInfoType::InvalidMorphname(morph_name.clone()) });
                }

                let (mut type_region, t) = self.parse_type( info, &mut req_chars.clone() )?;

                if tokens.next().is_some() {
                    return Err(
                        (InputRegionTag {
                            begin: pos,
                            end: pos+1,
                        },
                        ParseError::UnexpectedToken)
                    );
                } else {
                    //eprintln!("next token is none");
                }

                if let Some(morph_type) = t.into_morphism_type() {
                    Ok(
                        MorphismRequest {
                            morph_name,
                            morph_type,
                        }
                    )
                } else {
                    Err((type_region, ParseError::InvalidMorphtype))
                }
            }
            Some((region, Ok(tok))) => {
                Err((region, ParseError::UnexpectedToken))
            }
            Some((region, Err(err))) => Err((region, ParseError::LexError(err))),
            None => Err((InputRegionTag::default(), ParseError::UnexpectedEnd)),
        }
    }
}

impl<T: LayeredContext> ParseMorphismType for T {}
impl<T: LayeredContext> ParseMorphismBase for T {}
