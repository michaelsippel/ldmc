pub mod lexer;

use {
    crate::morphism::LdmcPrimMorph,

    chumsky::{
        debug::ParserInfo, error::SimpleReason, prelude::*, text::*
    },

    laddertypes::{
        morphism::MorphismType,
        parser::*,
        BimapTypeDict, ContextPtr, LayeredContext, TypeKind, TypeTerm
    },
    std::sync::{Arc, RwLock},
    tiny_ansi::TinyAnsi,
    tiny_diagnostics::{input_source::StringSource, print_diagnostic, InputRegionTag}
};


/* morphism-base text format:
 *     NAME '(' [TYPE-ARG-NAME ':' Kind]  ')'
 *     where
 *           SRC-TYPE
 *     '-->' DST-TYPE
 *     ```
 *          TEMPLATE-CODE
 *     ```
 */
pub fn morphism_base_parser(
    root_ctx: ContextPtr
) -> impl Parser<char, (String, Vec<LdmcPrimMorph>), Error = Simple<char>> {

    /* header block */
    just("```")
    .then(take_until(just("```")))
    .map(
        move |(_a, (b, _c))| {
            b.iter().collect()
        }
    )

    .then(

        just("morph").padded()

        // morph name
        .then(ident().padded()

        // type
        .then(
            just(":").padded()
            .then(none_of("=").repeated().padded())
        )

        .then_ignore(just('=').padded())
        .then_ignore(just("```"))
        // c sourcecode template
        .then(take_until(just("```")))
        .then_ignore(just(";").padded())
    )
    .map(
        move |(morph_keyword, ((symbol, (_dot, morphtype)), (c_source, _)))| {
            let mut ctx = root_ctx.clone();
            let c_source = c_source.iter().collect();
            let morphtype : String = morphtype.iter().collect();

            let mut warnings = Vec::new();

            let ty = match ctx.parse_warn(&morphtype, &mut warnings) {
                Ok(ty) => {
                    ty
                },
                Err(err) => {
                    eprintln!("failed to parse morph type of `{}`", symbol);
                    TypeTerm::unit()
                    //return Err(SimpleReason::Custom("cant parse morph type".into()));
                }
            };
            //eprintln!("read {}", ty.pretty(&ctx, 0));
            let ty = ty.into_morphism_type().expect("invalid morphism type");

            LdmcPrimMorph {
                symbol,
                ty,
                c_source
            }
        }
        /*
        move |((((symbol, type_args), (src_type, _)), (dst_type, _)), (c_source, _))| {
            let c_source = c_source.iter().collect();
            let mut ctx = root_ctx.scope();
            let type_args : Vec<_> = type_args.into_iter().map(|(v,k)| (v,k.into_iter().collect::<String>())).collect();
            for (var, bound) in type_args.into_iter() {
                let var_id = ctx.add_variable(var.as_str(),
                    if bound == "Type" {
                        TypeKind::Type
                    } else if bound == "ℕ" {
                        TypeKind::ValueUInt
                    } else {
                        unreachable!()
                    }
                );
            }

            let src_type = ctx.parse(&src_type.iter().collect::<String>()).expect("couldnt parse src type");
            let dst_type = ctx.parse(&dst_type.iter().collect::<String>()).expect("couldnt parse dst type");

            LdmcPrimMorph {
                symbol,
                Γ: ctx,
                ty: MorphismType{
                    bounds: Vec::new(),
                    src_type,
                    dst_type
                },
                c_source
            }
            */
        )

        .repeated()
    )
    //.separated_by(text::newline())
}

pub fn morphism_type_parser(
    ctx: ContextPtr
) -> impl Parser<char, (String, TypeTerm, TypeTerm), Error = Simple<char>> {
    ident()
        .padded()
        .then(just(":").ignored())
        .then(
            take_until(just("-->").ignored())
        )
        .then(take_until(end()))
        .map({
            let ctx = ctx.clone();
            move |((name, p_src_type), p_dst_type)| {
                let src_type_str = p_src_type.0.iter().collect::<String>();
                let dst_type_str = p_dst_type.0.iter().collect::<String>();
                let mut warnings_src = Vec::new();
                let mut warnings_dst = Vec::new();
                let mut src_type = None;
                let mut dst_type = None;

                match ctx.clone().parse_warn(&src_type_str, &mut warnings_src) {
                    Ok(ssrc_type) => {
                        src_type = Some(ssrc_type);
                    }
                    Err((w, err)) => {
                        print_diagnostic(
                            &StringSource{
                                name: "Src-Type".into(),
                                text: &src_type_str
                            },
                            w,
                            &format!("{:?}",err)
                        );
                    }
                }

                for w in warnings_src.iter() {
                    print_diagnostic(
                        &StringSource{
                            name: "Src-Type".into(),
                            text: &src_type_str
                        },
                        w.char_range,
                        &match &w.info {
                            ParseInfoType::UnknownTypeName(n) => {
                                format!("unkown type name '{}'", n.blue())
                            }
                        }
                    );
                }


                match ctx.clone().parse_warn(&dst_type_str, &mut warnings_dst) {
                    Ok(ddst_type) => {
                        dst_type = Some(ddst_type);
                    }
                    Err((w, err)) => {
                        print_diagnostic(
                            &StringSource{
                                name: "Dst-Type".into(),
                                text: &dst_type_str
                            },
                            w,
                            &format!("{:?}",err)
                        );
                    }
                }


                for w in warnings_dst.iter() {
                    print_diagnostic(
                        &StringSource{
                            name: "Dst-Type".into(),
                            text: &dst_type_str
                        },
                        w.char_range,
                        &match &w.info {
                            ParseInfoType::UnknownTypeName(n) => {
                                format!("unkown type name '{}'", n.blue())
                            }
                        }
                    );
                }


                (
                    name.0,
                    src_type.unwrap(),
                    dst_type.unwrap()
                )
            }
        })
}
