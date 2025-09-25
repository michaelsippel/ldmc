use {
    crate::struct_layout::LayoutType,
    laddertypes::{
        morphism::MorphismType, parser::*, unparser::*, ContextPtr, EnumVariant, LayeredContext, StructMember, TypeDict, TypeID, TypeKind, TypeTerm
    },
    std::{ops::Deref}
};


/* for a given ladder type `t`, get the corresponding C type
 */
pub fn get_c_repr_definition(mut root_ctx: ContextPtr, t: TypeTerm, skip_pointer: bool) -> Option<String> {
    match t {
        TypeTerm::Id(tyid) => {
            if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.UInt8") {
                Some("uint8_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.UInt16") {
                Some("uint16_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.UInt32") {
                Some("uint32_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.UInt64") {
                Some("uint64_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.Int8") {
                Some("int8_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.Int16") {
                Some("int16_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.Int32") {
                Some("int32_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.Int64") {
                Some("int64_t".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.Address") {
                Some("void*".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.Float32") {
                Some("float".into())
            } else if TypeID::Fun(tyid) == root_ctx.get_typeid_creat("native.Float64") {
                Some("double".into())
            } else {
                None
            }
        }

        TypeTerm::Seq{ seq_repr, item } => {
            if let Some(seq_repr) = seq_repr.clone().as_mut() {
                let item_type = item.deref().clone();
                let item_c_type : String = get_c_repr_type(&mut root_ctx, &item_type);

                let mut ctx = root_ctx.scope(&"getTypeRepr-Seq".into(),laddertypes::AddressingMode::StackUp);

                ctx.add_variable("Length", TypeKind::Value(root_ctx.parse("ℕ").expect("")));
                ctx.add_variable("LengthType", TypeKind::Type);
                ctx.add_variable("TermValue", TypeKind::Value(item_type.clone()));

                seq_repr.apply_subst(&ctx);

                //eprintln!("seq repr: {}", seq_repr.pretty(&mut ctx,0));

                if let Ok((ψ, σ)) = laddertypes::constraint_system::subtype_unify(
                    seq_repr.as_ref(),
                    &ctx.parse("<StaticLength Length>").expect("parse template type")
                ) {
                    //eprintln!("static length!");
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
                    &ctx.parse("<LengthPrefix LengthType>").expect("parse template type")
                ) {
                    let length_type = σ.get(
                            &ctx.get_varid("LengthType").expect("no LengthType ID")
                        ).expect("no length type specified");

                    let length_c_type = get_c_repr_type(&ctx, &length_type);

                    Some(format!("struct {{ {} len; {} items[]; }} ", length_c_type, item_c_type))
                }
                else if let Ok((ψ, σ)) = laddertypes::constraint_system::subtype_unify(
                    seq_repr.as_ref(),
                    &ctx.parse("<ValueTerminated TermValue>").expect("parse template type")
                ) {
                    if skip_pointer {
                        Some(item_c_type)
                    } else {
                        Some(format!("{} *", item_c_type))
                    }
                }
                else if let Ok((ψ, σ)) = laddertypes::constraint_system::subtype_unify(
                    seq_repr.as_ref(),
                    &ctx.parse("MsbCont").expect("parse template type")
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
                    if sr.deref() == &TypeTerm::Id(0x59742) {
                        // native repr., no attributes
                        ""
                    } else {
                        match LayoutType::parse(&mut root_ctx, &sr).expect("layout type") {
                            LayoutType::Aligned => "",
                            LayoutType::Packed => "__attribute((packed))__"
                        }
                    }
                } else {""};

            let mut c_type = format!("struct {} {{\n", c_struct_attribute);

            for StructMember{ symbol, ty } in members {
                let field_c_type = get_c_repr_definition(root_ctx.clone(), ty, false).expect("");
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
                let variant_c_type = get_c_repr_definition(root_ctx.clone(), ty, false).expect("cant get C-Repr type for variant");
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
                get_c_repr_definition(root_ctx, t.clone(), false)
            } else {
                None
            }
        }

        _ => { None }
    }
}

pub fn get_c_repr_type(ctx: &ContextPtr, t: &laddertypes::TypeTerm)-> String {
    let mut t = t.clone().strip();
    t.apply_subst(&ctx.0.read().unwrap().σ);

    match t {
        TypeTerm::Char(c) => {
                match c {
                    '.' => format!("_dot_"),
                    '-' => format!("_minus_"),
                    _ =>
                    format!("{}", (c as u64))
                }
            },
        TypeTerm::Num(n) => {
                format!("{}", n)
            }
        TypeTerm::Id(ty_id) => {
                if let Some(name) = ctx.get_typename(ty_id) {
                    name
                        .replace("-", "_")
                        .replace(".", "")
                } else {
                    format!("")
                }
            }
        TypeTerm::Ladder(rs) |
            TypeTerm::Spec(rs) => {
                let mut s = String::new();
                s.push('_');
                for r in rs {
                    s.push_str(&get_c_repr_type(ctx, &r));
                    s.push('_');
                }
                s
            }

        TypeTerm::Struct { struct_repr, members } => {
            let mut s = String::new();
            s.push_str("_Struct_");
            if let Some(sr) = struct_repr.as_ref() {
                s.push('_');
                s.push_str(&get_c_repr_type(ctx, &sr));
                s.push('_');
            }
            for member in members.iter() {
                s.push('_');
                s.push_str(&member.symbol);
                s.push('_');
                s.push_str(&get_c_repr_type(ctx, &member.ty));
                s.push('_');
            }
            s
        },
        TypeTerm::Enum { enum_repr, variants } => {
            let mut s = String::new();
            s.push_str("_Enum_");
            if let Some(sr) = enum_repr.as_ref() {
                s.push('_');
                s.push_str(&get_c_repr_type(ctx, &sr));
                s.push('_');
            }
            for member in variants.iter() {
                s.push('_');
                s.push_str(&member.symbol);
                s.push('_');
                s.push_str(&get_c_repr_type(ctx, &member.ty));
                s.push('_');
            }
            s
        },
        TypeTerm::Seq { seq_repr, item } => {
            let mut s = String::new();
            s.push_str("_Seq_");
            if let Some(sr) = seq_repr.as_ref() {
                s.push('_');
                s.push_str(&get_c_repr_type(ctx, &sr));
                s.push('_');
            }

            s.push('_');
            s.push_str(&get_c_repr_type(ctx, &item.deref()));
            s.push('_');
            s
        },

        // ??
        TypeTerm::Func(type_terms) => todo!(),
        TypeTerm::Morph(type_term, type_term1) => todo!(),

        // err
        TypeTerm::Var(_) => {
            "_VAR_".into()
        },
        TypeTerm::Univ{ Γ, bounds, τ } => unreachable!(),
    }
}

pub fn get_c_repr_arg_type(mut ctx: ContextPtr, t: &laddertypes::TypeTerm)-> String {
    let t = t.clone().strip().get_floor_type().1;

    let mut ctx = ctx.scope(&"get_c_repr_arg_type".into(), laddertypes::AddressingMode::StackUp);
    ctx.add_variable("TerminatorValue", TypeKind::Value(TypeTerm::unit()));
    match &t {
        TypeTerm::Seq { seq_repr, item } => {
            if let Some(seq_repr) = seq_repr.as_ref() {
                if let Ok(ψ) = laddertypes::constraint_system::subtype_unify(
                    seq_repr,
                    &ctx.parse("<ValueTerminated TerminatorValue>").expect("")
                ) {
                    return get_c_repr_type(&ctx, &item.clone().strip().get_floor_type().1);
                }
                else if let Ok(ψ) = laddertypes::constraint_system::subtype_unify(
                    seq_repr,
                    &ctx.parse("MsbCont").expect("")
                ) {
                    return get_c_repr_type(&ctx, &item.clone().strip().get_floor_type().1);
                }
            }
        }

        _ => {}
    }
    get_c_repr_type(&ctx, &t)
}

pub fn encode_morph_type_to_symbol(ctx: &ContextPtr, t: &MorphismType) -> String {
    //eprintln!("encode morph_type_to symbol:");
    //eprintln!("t = {} -> {}",
    //    t.src_type.pretty(&mut ctx.clone(), 0),
    //    t.dst_type.pretty(&mut ctx.clone(), 0));
    //eprintln!("Γ = {}", ctx.pretty());
    let t = t.apply_subst(&ctx.0.read().unwrap().σ);
    format!(
        "morph__{}___TO__{}",
        get_c_repr_type(&ctx, &t.src_type),
        get_c_repr_type(&ctx, &t.dst_type)
    )
}

pub fn encode_type_to_value(ctx: &ContextPtr, t: &laddertypes::TypeTerm) -> String {
    ctx.unparse(&t)
}
