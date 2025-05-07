#![allow(mixed_script_confusables)]

mod morphism;
mod parser;
mod c_gen;
mod struct_layout;

use {
    crate::{
        morphism::LdmcPrimMorph,
        parser::morphism_base_parser,
    },
    ariadne::{Color, Label, Report, ReportKind, Source},
    chumsky::prelude::*,
    laddertypes::{
        morphism::MorphismType,
        parser::ParseLadderType, BimapTypeDict
    },
    std::{sync::{Arc, RwLock}},
    tiny_ansi::TinyAnsi
};

fn main() {
    let mut type_dict = Arc::new(RwLock::new(BimapTypeDict::new()));

    let mut morphism_base = laddertypes::morphism_base::MorphismBase::<LdmcPrimMorph>::new();

    let mut args = std::env::args().skip(1);
    let src_type_arg = args.next().expect("src type expected");
    let dst_type_arg = args.next().expect("dst type expected");

    for mb_path in args {
        let src = std::fs::read_to_string(mb_path.clone()).expect("failed to read morphism base");
        let result = morphism_base_parser(type_dict.clone()).parse(src.clone());
        match result {
            Ok((includes, morphisms)) => {
                println!("{}",includes);
                eprintln!("[{}] parse ok.", mb_path.bright_yellow());
                for m in morphisms {
                    morphism_base.add_morphism(m);
                }
            }
            Err(errs) => {
                errs.into_iter().for_each(|e| {
                        Report::build(ReportKind::Error, (), e.span().start)
                            .with_message(e.to_string())
                            .with_label(
                                Label::new(e.span())
                                    .with_message(e)
                                    .with_color(Color::Red),
                            )
                            .finish()
                            .print(Source::from(&src))
                            .unwrap()
                        });
            }
        }
    }

    let src_type = type_dict.parse( src_type_arg.as_str() ).expect("");
    let dst_type = type_dict.parse( dst_type_arg.as_str() ).expect("");

    let ty = MorphismType{ src_type, dst_type };
    let m = morphism_base.get_morphism_instance( &ty ).expect("failed to find morphism");
    println!("{}", crate::c_gen::gen_main::generate_main(&mut type_dict, m).expect("failed to generate main function"));
}
