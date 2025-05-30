use {
    crate::struct_layout::LayoutType,
    laddertypes::{
        morphism::MorphismType, parser::*, unparser::*,
        Context, EnumVariant, LayeredContext, StructMember,
        TypeDict, TypeID, TypeKind, TypeTerm
    },
    std::sync::{Arc, RwLock}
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
pub fn get_c_repr_definition(mut ctx: Arc<RwLock<Context>>, t: TypeTerm, skip_pointer: bool) -> Option<String> {
    match t {
        TypeTerm::Id(tyid) => {
            if TypeID::Fun(tyid) == ctx.get_typeid_creat("native.UInt8") {
                Some("uint8_t".into())
            } else if TypeID::Fun(tyid) == ctx.get_typeid_creat("native.UInt16") {
                Some("uint16_t".into())
            } else if TypeID::Fun(tyid) == ctx.get_typeid_creat("native.UInt32") {
                Some("uint32_t".into())
            } else if TypeID::Fun(tyid) == ctx.get_typeid_creat("native.UInt64") {
                Some("uint64_t".into())
            } else if TypeID::Fun(tyid) == ctx.get_typeid_creat("native.Address") {
                Some("void*".into())
            } else if TypeID::Fun(tyid) == ctx.get_typeid_creat("native.Float32") {
                Some("float".into())
            } else if TypeID::Fun(tyid) == ctx.get_typeid_creat("native.Float64") {
                Some("double".into())
            } else {
                None
            }
        }

        TypeTerm::Seq{ seq_repr, items } => {
            if let Some(seq_repr) = seq_repr {
                let item_type = items.first().expect("no item type specified!").clone();
                let item_c_type : String = get_c_repr_type(&mut ctx, &item_type);

                let ctx = ctx.scope();

                ctx.add_variable("Length", TypeKind::ValueUInt);
                ctx.add_variable("LengthType", TypeKind::Type);
                ctx.add_variable("TermValue", TypeKind::ValueUInt); // Kind: Value of Type ItemType

                if let Ok((ψ, σ)) = laddertypes::constraint_system::subtype_unify(
                    seq_repr.as_ref(),
                    &ctx.clone().parse_desugared("<StaticLength Length>").expect("parse template type").sugar(&mut ctx.clone())
                ) {
                    let length = match
                        σ.get(
                            &ctx.get_varid("Length").expect("no Length ID")
                        ).expect("no length specified!")
                    {
                        TypeTerm::Num(l) => l,
                        _ => {
                            eprintln!("invalid Length!");
                            return None;
                        }
                    };
                    Some(format!("struct {{ {} items[{}]; }} ", item_c_type, length))
                }
                else if let Ok((ψ, σ)) = laddertypes::constraint_system::subtype_unify(
                    seq_repr.as_ref(),
                    &ctx.clone().parse_desugared("<LengthPrefix LengthType>").expect("parse template type").sugar(&mut ctx.clone())
                ) {
                    let length_type = σ.get(
                            &ctx.get_varid("LengthType").expect("no LengthType ID")
                        ).expect("no length type specified");

                    let length_c_type = get_c_repr_type(&ctx, &length_type);

                    Some(format!("struct {{ {} len; {} items[]; }} ", length_c_type, item_c_type))
                }
                else if let Ok((ψ, σ)) = laddertypes::constraint_system::subtype_unify(
                    seq_repr.as_ref(),
                    &ctx.clone().parse_desugared("<ValueTerminated TermValue>").expect("parse template type").sugar(&mut ctx.clone())
                ) {
                    if skip_pointer {
                        Some(item_c_type)
                    } else {
                        Some(format!("{} *", item_c_type))
                    }
                }
                else if let Ok((ψ, σ)) = laddertypes::constraint_system::subtype_unify(
                    seq_repr.as_ref(),
                    &ctx.clone().parse_desugared("MsbCont").expect("parse template type").sugar(&mut ctx.clone())
                ) {
                    if skip_pointer {
                        Some(item_c_type)
                    } else {
                        Some(format!("{} *", item_c_type))
                    }
                }
                else {
                    eprintln!("can't get C-repr for sequence type `{}`!", seq_repr.pretty(&mut ctx.clone(), 0));
                    None
                }
            } else {
                eprintln!("no sequence-representation type specified!");
                None
            }
        }

        TypeTerm::Struct{ struct_repr, members } => {
            let c_struct_attribute =
                if let Some(sr) = struct_repr {
                    let sr = sr.desugar(&mut ctx);
                    match LayoutType::parse(&mut ctx, &sr).expect("layout type") {
                        LayoutType::Aligned => "",
                        LayoutType::Packed => "__attribute((packed))__"
                    }
                } else {""};

            let mut c_type = format!("struct {} {{\n", c_struct_attribute);

            for StructMember{ symbol, ty } in members {
                let field_c_type = get_c_repr_definition(ctx.clone(), ty, false).expect("");
                c_type.push_str(&format!("    {} {};\n",
                    field_c_type,
                    symbol.replace("-", "_").replace(".","_dot_")
                ));
            }

            c_type.push_str("}");
            Some(c_type)
        }

        TypeTerm::Enum { enum_repr, variants } => {
            let mut c_type = format!("
struct {{
    enum {{
");

            for (i, EnumVariant{ symbol, ty }) in variants.iter().enumerate() {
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

            for EnumVariant{ symbol, ty } in variants {
                let variant_c_type = get_c_repr_definition(ctx.clone(), ty, false).expect("cant get C-Repr type for variant");
                c_type.push_str(&format!(
                    "       {} {};\n", variant_c_type, symbol.replace("-", "_").replace(".","_dot_")
                ));
            }

            c_type.push_str("
    };
}");

            Some(c_type)
        }

        TypeTerm::Ladder(rungs) => {
            if let Some(t) = rungs.last() {
                get_c_repr_definition(ctx, t.clone(), false)
            } else {
                None
            }
        }

        _ => { None }
    }
}

pub fn get_c_repr_type(parent: &Arc<RwLock<Context>>, t: &laddertypes::TypeTerm)-> String {
    let t = t.clone().strip();

    match t.desugar(&mut parent.clone()) {
        laddertypes::DesugaredTypeTerm::Char(c) => {
            match c {
                '.' => format!("_dot_"),
                '-' => format!("_minus_"),
                _ =>
                format!("{}", (c as u64))
            }
        },
        laddertypes::DesugaredTypeTerm::Num(n) => {
            format!("{}", n)
        }
        laddertypes::DesugaredTypeTerm::TypeID(ty_id) => {
            if let Some(name) = parent.get_name(ty_id.clone()) {
                name
                    .replace("-", "_")
                    .replace(".", "")
            } else {
                format!("")
            }
        }
        laddertypes::DesugaredTypeTerm::Ladder(rs) |
        laddertypes::DesugaredTypeTerm::App(rs) => {
            let mut s = String::new();
            s.push('_');
            for r in rs {
                let r = r.sugar(&mut parent.clone());
                s.push_str(&get_c_repr_type(parent, &r));
                s.push('_');
            }
            s
        }
    }
}

pub fn get_c_repr_arg_type(mut ctx: Arc<RwLock<Context>>, t: &laddertypes::TypeTerm)-> String {
    let t = t.clone().strip().get_floor_type().1;
    ctx.add_variable("TerminatorValue", TypeKind::ValueUInt);
    match &t {
        TypeTerm::Seq { seq_repr, items } => {
            if let Some(seq_repr) = seq_repr.as_ref() {
                if let Ok(ψ) = laddertypes::constraint_system::subtype_unify(
                    seq_repr,
                    &ctx.parse_desugared("<ValueTerminated TerminatorValue>").expect("").sugar(&mut ctx.clone())
                ) {
                    return get_c_repr_type(&ctx, &items[0].clone().strip().get_floor_type().1);
                }
                else if let Ok(ψ) = laddertypes::constraint_system::subtype_unify(
                    seq_repr,
                    &ctx.parse_desugared("MsbCont").expect("").sugar(&mut ctx.clone())
                ) {
                    return get_c_repr_type(&ctx, &items[0].clone().strip().get_floor_type().1);
                }
            }
        }

        _ => {}
    }
    get_c_repr_type(&ctx, &t)
}

pub fn encode_morph_type_to_symbol(ctx: &Arc<RwLock<Context>>, t: &MorphismType) -> String {
    format!(
        "morph__{}___TO__{}",
        get_c_repr_type(ctx, &t.strip_common_rungs().src_type),
        get_c_repr_type(ctx, &t.strip_common_rungs().dst_type)
    )
}

pub fn encode_type_to_value(ctx: &Arc<RwLock<Context>>, t: &laddertypes::TypeTerm) -> String {
    let t = t.clone().desugar(&mut ctx.clone());
    ctx.unparse(&t)
}
