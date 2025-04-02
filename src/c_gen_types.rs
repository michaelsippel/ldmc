use {
    crate::{morphism::LdmcPrimMorph, struct_layout::{get_type_size, LayoutType, ObjectSize, StructLayout}}, chumsky::chain::Chain, laddertypes::{morphism::{Morphism, MorphismInstance}, morphism_sugared::{MorphismInstance2, SugaredMorphismType}, parser::*, substitution_sugared::SugaredSubstitution, unparser::*, Substitution, SugaredEnumVariant, SugaredStructMember, SugaredTypeTerm, TypeDict, TypeTerm}
};

/*
*/
pub fn get_c_repr_kind(kind: String) -> Option<String> {
    match kind.as_str() {
        "ℤ" => Some("uint64_t".into()),
        _ => None
    }
}

/* for a given ladder type `t`, get the corresponding C type
 */
pub fn get_c_repr_type(dict: &mut impl TypeDict, t: SugaredTypeTerm, skip_pointer: bool) -> Option<String> {
    match t.get_floor_type().1.strip() {
        SugaredTypeTerm::TypeID(tyid) => {
            if tyid == dict.get_typeid_creat("native.UInt8") {
                Some("uint8_t".into())
            } else if tyid == dict.get_typeid_creat("native.UInt16") {
                Some("uint16_t".into())
            } else if tyid == dict.get_typeid_creat("native.UInt32") {
                Some("uint32_t".into())
            } else if tyid == dict.get_typeid_creat("native.UInt64") {
                Some("uint64_t".into())
            } else if tyid == dict.get_typeid_creat("native.Address") {
                Some("void*".into())
            } else if tyid == dict.get_typeid_creat("native.Float32") {
                Some("float".into())
            } else if tyid == dict.get_typeid_creat("native.Float64") {
                Some("double".into())
            } else {
                None
            }
        }

        SugaredTypeTerm::Seq{ seq_repr, items } => {
            if let Some(sr_sugar) = seq_repr {
                let sr = sr_sugar.desugar(dict);

                let item_type = items.first().expect("no item type specified!").clone();
                let item_c_type : String = get_c_repr_type(dict, item_type, false).expect("cant get item type representation");

                dict.add_varname("Length".into()); // Kind: Num
                dict.add_varname("LengthType".into()); // Kind: Type
                dict.add_varname("TermValue".into()); // Kind: Value of Type ItemType

                if let Ok(σ) = laddertypes::unify(
                    &sr,
                    &dict.parse("<StaticLength Length>").expect("parse")
                ) {
                    let length = match
                        σ.get(
                            &dict.get_typeid(&"Length".into()).expect("no Length ID")
                        ).expect("no length specified!")
                    {
                        TypeTerm::Num(l) => l,
                        _ => {
                            eprintln!("invalid Length!");
                            return None;
                        }
                    };
                    Some(format!("{}[{}]", item_c_type, length))
                }
                else if let Ok(σ) = laddertypes::unify(
                    &sr,
                    &dict.parse("<LengthPrefix LengthType>").expect("parse")
                ) {
                    let length_type = σ.get(
                            &dict.get_typeid(&"LengthType".into()).expect("no LengthType ID")
                        ).expect("no length type specified")
                        .clone()
                        .sugar(dict);
                    let length_c_type : String = get_c_repr_type(dict, length_type, false).expect("cant get length type representation");

                    match length_c_type.as_str() {
                        "uint8_t" |
                        "uint16_t" |
                        "uint32_t" |
                        "uint64_t" => {}
                        s => {
                                eprintln!("invalid length type '{}' !", s);
                                return None;
                            }
                        }
                        match item_c_type.as_str() {
                            "uint8_t" |
                            "uint16_t" |
                            "uint32_t" |
                            "uint64_t" |
                            "void*" => {}
                            s => {
                                eprintln!("invalid item type '{}'!", s);
                                return None;
                        }
                    }

                    Some(format!("LengthPrefix_{}_Array_{}", length_c_type, item_c_type))
                }
                else if let Ok(σ) = laddertypes::unify(
                    &sr,
                    &dict.parse("<ValueTerminated TermValue>").expect("")
                ) {
                    if skip_pointer {
                        Some(item_c_type)
                    } else {
                        Some(format!("{} *", item_c_type))
                    }
                }
                else {
                    eprintln!("can't get C-repr for sequence type `{}`!", dict.unparse(&sr));
                    None
                }
            } else {
                eprintln!("no sequence-representation type specified!");
                None
            }
        }

        SugaredTypeTerm::Struct{ struct_repr, members } => {
            let c_struct_attribute =
                if let Some(sr) = struct_repr {
                    let sr = sr.desugar(dict);
                    match LayoutType::parse(dict, &sr).expect("layout type") {
                        LayoutType::Aligned => "",
                        LayoutType::Packed => "__attribute((packed))__"
                    }
                } else {""};

            let mut c_type = format!("struct {} {{\n", c_struct_attribute);

            for SugaredStructMember{ symbol, ty } in members {
                let field_c_type = get_c_repr_type(dict, ty, false).expect("");
                c_type.push_str(&format!("    {} {};\n",
                    field_c_type,
                    symbol.replace("-", "_").replace(".","_dot_")
                ));
            }

            c_type.push_str("}");
            Some(c_type)
        }

        SugaredTypeTerm::Enum { enum_repr, variants } => {
            let mut c_type = format!("
struct {{
    enum {{
");

            for (i, SugaredEnumVariant{ symbol, ty }) in variants.iter().enumerate() {
                c_type.push_str(&format!(
                    "       {} = {}", symbol.replace("-", "_").replace(".","_dot_").to_uppercase(), i
                ));

                if i+1 < variants.len() {
                    c_type.push_str(",\n");
                }
            }

            c_type.push_str("
    } tag;

    union {
");

            for SugaredEnumVariant{ symbol, ty } in variants {
                let variant_c_type = get_c_repr_type(dict, ty, false).expect("cant get C-Repr type for variant");
                c_type.push_str(&format!(
                    "       {} {};\n", variant_c_type, symbol.replace("-", "_").replace(".","_dot_")
                ));
            }

            c_type.push_str("
    };
}");

            Some(c_type)
        }

        SugaredTypeTerm::Ladder(rungs) => {
            if let Some(t) = rungs.last() {
                get_c_repr_type(dict, t.clone(), false)
            } else {
                None
            }
        }

        _ => { None }
    }
}

pub fn encode_type_to_symbol(dict: &mut impl TypeDict, t: &laddertypes::SugaredTypeTerm)-> String {
    let t = t.clone().desugar(dict);
    match t {
        laddertypes::TypeTerm::Char(c) => {
            match c {
                '.' => format!("_dot_"),
                '-' => format!("_minus_"),
                _ =>
                format!("{}", (c as u64))
            }
        },
        laddertypes::TypeTerm::Num(n) => {
            format!("{}", n)
        }
        laddertypes::TypeTerm::TypeID(ty_id) => {
            if let Some(name) = dict.get_typename(&ty_id) {
                name
                    .replace("-", "_")
                    .replace(".", "_dot_")
            } else {
                format!("")
            }
        }
        laddertypes::TypeTerm::Ladder(rs) |
        laddertypes::TypeTerm::App(rs) => {
            let mut s = String::new();
            for r in rs {
                s.push('_');

                let r = r.sugar(dict);
                s.push_str(&encode_type_to_symbol(dict, &r));
            }
            s
        }
    }
}

pub fn encode_type_to_arg_ty(dict: &mut impl TypeDict, t: &laddertypes::SugaredTypeTerm) -> String {
    match t.get_floor_type().1 {
        SugaredTypeTerm::Seq { seq_repr, items } => {

            if let Some(seq_repr) = seq_repr {
                if seq_repr.as_ref() == &dict.parse("<ValueTerminated 0>").expect("").sugar(dict) {
                    return encode_type_to_symbol(dict, items.first().unwrap());
                }
            }
        }
        _=>{}
    }

    encode_type_to_symbol(dict, t)
}

pub fn encode_morph_type_to_symbol(dict: &mut impl TypeDict, t: &SugaredMorphismType) -> String {
    format!(
        "morph_{}__to_{}",
        encode_type_to_symbol(dict, &t.src_type),
        encode_type_to_symbol(dict, &t.dst_type)
    )
}

pub fn encode_type_to_value(dict: &mut impl TypeDict, t: &laddertypes::SugaredTypeTerm) -> String {
    let t = t.clone().desugar(dict);
    dict.unparse(&t)
}
