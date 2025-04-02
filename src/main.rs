#![allow(mixed_script_confusables)]

mod morphism;
mod parser;
mod c_gen;
mod c_gen_types;
mod struct_layout;

use {
    crate::{
        morphism::LdmcPrimMorph,
        parser::morphism_base_parser,
    }, ariadne::{Color, Label, Report, ReportKind, Source}, c_gen::LdmcCTargetMorph, chumsky::prelude::*, laddertypes::{
        morphism_path_sugared::SugaredShortestPathProblem, morphism_sugared::{MorphismInstance2, SugaredMorphism, SugaredMorphismType}, parser::ParseLadderType, unparser::*, BimapTypeDict, MorphismType, SugaredTypeTerm, TypeDict
    }, std::{collections::HashMap, sync::{Arc, RwLock}}, tiny_ansi::TinyAnsi
};

fn main() {
    let mut type_dict = Arc::new(RwLock::new(BimapTypeDict::new()));

    let mut morphism_base = laddertypes::morphism_base_sugared::SugaredMorphismBase::<LdmcPrimMorph>::new();

    let mut args = std::env::args().skip(1);
    let src_type_arg = args.next().expect("src type expected");
    let dst_type_arg = args.next().expect("dst type expected");

    for mb_path in args {
        let src = std::fs::read_to_string(mb_path.clone()).expect("read");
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

    let mut γ = HashMap::new();
    γ.insert(
        type_dict.get_typeid_creat(&"Byte"),
        type_dict.parse("<Seq~<StaticLength 8> Bit>").expect("parse")
            .apply_subst(&γ)
            .clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt8"),
        type_dict.parse("ℤ_2^8 ~ <PosInt 2 BigEndian> ~ <Seq~<StaticLength 8> <Digit 2> ~ Bit>").expect("parse")
            .apply_subst(&γ)
            .clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt16"),
        type_dict.parse("ℤ_2^16 ~ <PosInt 256 LittleEndian> ~ <Seq~<StaticLength 2> <Digit 256> ~ x86.UInt8 >").expect("parse")
            .apply_subst(&γ)
            .clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt32"),
        type_dict.parse("ℤ_2^32 ~ <PosInt 256 LittleEndian> ~ <Seq~<StaticLength 4> <Digit 256> ~ x86.UInt8 >").expect("parse")
            .apply_subst(&γ).clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt64"),
        type_dict.parse("ℤ_2^64 ~ <PosInt 256 LittleEndian> ~ <Seq~<StaticLength 8> <Digit 256> ~ x86.UInt8 >").expect("parse")
            .apply_subst(&γ).clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.Float32"),
        type_dict.parse("ℝ ~ IEEE-754.Float32 ~ <Seq~<StaticLength 4> Byte>").expect("parse")
            .apply_subst(&γ).clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.Float64"),
        type_dict.parse("ℝ ~ IEEE-754.Float64 ~ <Seq~<StaticLength 4> Byte>").expect("parse")
            .apply_subst(&γ).clone()
    );

    let src_type = type_dict.parse( src_type_arg.as_str() ).expect("");
    let dst_type = type_dict.parse( dst_type_arg.as_str() ).expect("");

    let ty = SugaredMorphismType{ src_type: src_type.sugar(&mut type_dict), dst_type: dst_type.sugar(&mut type_dict) };
    let m = morphism_base.get_morphism_instance( &ty ).expect("failed to find morphism");
    println!("{}", crate::c_gen::generate_main(&mut type_dict, m).expect("failed to generate main function"));
}
