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
                eprintln!("[{}] parse ok.", mb_path.bright_yellow());
                println!("{}", includes);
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

/*
    let struct_type1 = type_dict.parse("
        <Struct ~ Aligned
            <online-since          TimePoint ~ <TimeSince UnixEpoch> ~ Duration ~ Seconds ~ ℝ ~ <QuantizedLinear 0 1 1000> ~ ℕ ~ native.UInt64 >
            <capacity              Energy ~ Wh ~ ℝ ~ <QuantizedLinear 0 1 1000> ~ ℕ ~ native.UInt64 >
            <battery-charge        Energy ~ Wh ~ ℝ ~ <QuantizedLinear 0 1 1000> ~ ℕ ~ native.UInt64 >
            <min-sampling-period   Duration ~ Seconds ~ ℝ ~ <QuantizedLinear 0 1 1000> ~ ℕ ~ native.UInt32 >
            <cur-sampling-period   Duration ~ Seconds ~ ℝ ~ <QuantizedLinear 0 1 1000> ~ ℕ ~ native.UInt32 >
            <max-chunk-size        ℕ ~ native.UInt32 >
            <cur-chunk-size        ℕ ~ native.UInt32 >
            <n-chunks-capacity     ℕ ~ native.UInt32 >
            <n-full-data-chunks    ℕ ~ native.UInt32 >
            <n-empty-data-chunks   ℕ ~ native.UInt32 >
        >
    ").expect("parse struct type");

    let struct_type2 = type_dict.parse("
        <Struct ~ Packed
            <battery-charge        Energy ~ Wh ~ ℝ ~ native.Double >
            <battery-capacity      Energy ~ Wh ~ ℝ ~ native.Double >
            <min-sampling-period   Duration ~ Seconds ~ ℝ ~ native.Double >
            <cur-sampling-period   Duration ~ Seconds ~ ℝ ~ native.Double >
            <max-chunk-size        ℕ ~ native.UInt32 >
            <cur-chunk-size        ℕ ~ native.UInt32 >
            <n-chunks-capacity     ℕ ~ native.UInt32 >
            <n-full-data-chunks    ℕ ~ native.UInt32 >
            <n-empty-data-chunks   ℕ ~ native.UInt32 >
            <online-since          TimePoint ~ <TimeSince UnixEpoch> ~ Duration ~ Seconds ~ ℝ ~ native.Double >
        >
    ").expect("parse struct type");
*/

/*
    let struct_type1 = type_dict.parse("
        RGB~<Struct
            <red ℝ ~ <QuantizedLinear 0 1 255> ~ ℕ ~ native.UInt8>
            <green ℝ ~ <QuantizedLinear 0 1 255> ~ ℕ ~ native.UInt8>
            <blue ℝ ~ <QuantizedLinear 0 1 255> ~ ℕ ~ native.UInt8>
        >
        ").expect("parse");

    let struct_type2 = type_dict.parse("
        RGB~<Struct
            <red ℝ ~ native.Float64>
            <green ℝ ~ native.Float64>
            <blue ℝ ~ native.Float64>
        >
    ").expect("parse");
*/

    let ty = SugaredMorphismType{ src_type: src_type.sugar(&mut type_dict), dst_type: dst_type.sugar(&mut type_dict) };
    let mut target = LdmcCTargetMorph::new();
    target.add_instantiation(&mut type_dict, morphism_base.get_morphism_instance( &ty ).expect("cant get instance"));
    println!("{}", target.into_c_source(&mut type_dict));
/*
    return;

    let m = LdmcMorphism::new_struct_map(&mut type_dict, &morphism_base, struct_type1, struct_type2);

    println!("{}",
        m.into_prim_c_morphism(&mut type_dict, "morph_my_struct".into(), &HashMap::new())
            .c_source
    );


return;
    let path = laddertypes::morphism_path::ShortestPathProblem::new(
        &morphism_base,
        MorphismType {
            src_type: src_type.clone(),
            dst_type: dst_type.clone(),
        }).solve();

    match path {
        Some(path) => {
            c_gen::generate_main(&mut type_dict, path, src_type, dst_type);
        }
        None => {
            eprintln!("Error: could not find morphism path");
            std::process::exit(-1);
        }
    }
    */
}
