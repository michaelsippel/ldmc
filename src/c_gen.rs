use {
    crate::{c_gen_types::{encode_morph_type_to_symbol, encode_type_to_value, get_c_repr_arg_type,
        get_c_repr_definition, get_c_repr_type}, morphism::LdmcPrimMorph,
    struct_layout::{get_type_size, LayoutType, ObjectSize, StructLayout}},
    chumsky::{chain::Chain, primitive::Container},
    laddertypes::{morphism::{MorphismInstance, Morphism, MorphismType},
        parser::*, substitution::Substitution, unparser::*,
        EnumVariant, StructMember, TypeTerm, TypeDict, DesugaredTypeTerm},
    std::collections::HashMap
};

impl LdmcPrimMorph {
    pub fn instantiated_symbol_name(&self, dict: &mut impl TypeDict, σ: &impl Substitution) -> String {
        let mut s = self.symbol.clone();
        for (k_id,v) in self.type_args.iter() {

                if let Some(val_trm) = σ.get(k_id) {
                    if let laddertypes::TypeID::Var(var_id) = k_id {

                        //if self.get_type().strip_halo().src_type.contains_var(*var_id) ||
                        //self.get_type().strip_halo().dst_type.contains_var(*var_id) {

                            let name = dict.get_varname(*var_id).unwrap();
                            let val_str = get_c_repr_type(dict, &val_trm);
                            s.push_str(&format!("_{}_{}", name, val_str));

                            //}
                    }
                } else {
                    if let laddertypes::TypeID::Var(var_id) = k_id {
                        let k = dict.get_varname(*var_id).unwrap();
                        s.push_str(&format!("_{:?}_MISSING", k));
                        eprintln!("INCOMPLETE MORPHISM INSTANTIATION, missing type parameter {} ({})", k, var_id);
                    }
                }
        }
        s
    }

    pub fn expected_c_type_signature(&self, dict: &mut impl TypeDict,
        σ: &std::collections::HashMap<laddertypes::TypeID, laddertypes::TypeTerm>
    ) -> String {
        format!("int {} ({} const * restrict src, {} * restrict dst);",
            self.instantiated_symbol_name(dict, σ),
            get_c_repr_definition(dict, self.ty.src_type.clone(), true).expect("cant get c-repr type for src type"),
            get_c_repr_definition(dict, self.ty.dst_type.clone(), true).expect("cant get c-repr type for dst type"))
    }

    pub fn generate_instantiation(&self, dict: &mut impl TypeDict, σ: &impl Substitution) -> Option<String> {
        let mut s = String::new();
        let symbol = self.instantiated_symbol_name(dict, σ);

        eprintln!("generate instantiation:");
        let ty = self.ty.clone();
        eprintln!("full type: {}   ---->    {}", ty.src_type.pretty(dict, 0),  ty.dst_type.pretty(dict,0));
        let ty = ty.strip_halo().apply_subst(σ);
        eprintln!("stripped type:  {}   ---->    {}", ty.src_type.pretty(dict, 0),  ty.dst_type.pretty(dict,0));

        let src_c_symbol = get_c_repr_arg_type(dict, &ty.src_type);
        let dst_c_symbol = get_c_repr_arg_type(dict, &ty.dst_type);

        s.push_str(&format!(r#"
int {} ( {} const * restrict src, {} * restrict dst ) {{
"#,
            symbol, src_c_symbol, dst_c_symbol,
        ));
        s.push_str(&self.c_source);
        s.push_str(&format!(r#"
    return 0;
}}
"#));
        Some(s)
    }
}





pub struct LdmcCTargetMorph {
    includes: Vec< String >,
    active_types: Vec< TypeTerm >,
    active_instantiations: Vec< LdmcPrimMorph >,
    macro_calls: Vec< String >
}

impl LdmcCTargetMorph {
    pub fn new() -> Self {
        LdmcCTargetMorph {
            includes: vec![
                "#include <stdint.h>".into(),
                "#include <array/length-prefix.h>".into(),
                "#define FUSE(morph, src, dst) { int result = morph(src,dst); if(result) return result; }".into(),
            ],
            active_instantiations: Vec::new(),
            active_types: Vec::new(),
            macro_calls: Vec::new()
        }
    }

    pub fn add_type(&mut self, dict: &mut impl TypeDict, ty: TypeTerm) {
        let ty = ty.strip();
        if ! self.active_types.contains(&ty) {
            eprintln!("add type {:?}", ty);
            match &ty {
                TypeTerm::Seq { seq_repr, items } =>{
                    let item_type = items.first().unwrap().clone();
                    self.add_type(dict, item_type.clone());

                    if let Some(seq_repr) = seq_repr {
                        dict.add_varname("LengthType".into());
                        if let Ok(σ) =
                            laddertypes::constraint_system::unify(
                                seq_repr.as_ref(),
                                &dict.parse_desugared("<LengthPrefix LengthType>").expect("").sugar(dict)
                            )
                        {
                            let length_type = σ.get(&dict.get_typeid(&"LengthType".into()).expect("")).expect("cant get Length type");
                            self.add_type(dict, length_type.clone());
                            self.macro_calls.push(
                                format!("DEFINE_LENGTH_PREFIX_ARRAY({}, {})\n",
                                    get_c_repr_type(dict, &length_type),
                                    get_c_repr_type(dict, &item_type)
                                )
                            );
                        }
                    }
                }
                _=>{}
            }
            self.active_types.push(ty.clone());
        }
    }

    pub fn add_instantiation(
        &mut self,
        dict: &mut impl TypeDict,
        morph: MorphismInstance<LdmcPrimMorph>,
    ) -> Result<LdmcPrimMorph, ()> {
        let new_inst = self.bake_morphism(dict, morph)?;
        if ! self.active_instantiations.contains(&new_inst) {
            self.active_instantiations.push(new_inst.clone());
        }

        let ty = new_inst.get_type().strip_halo();
        self.add_type(dict, ty.src_type);
        self.add_type(dict, ty.dst_type);

        Ok(new_inst)
    }

    pub fn into_c_source(mut self, dict: &mut impl TypeDict) -> String {
        let mut source = String::new();
        self.includes.dedup();
        self.macro_calls.dedup();
        self.active_types.dedup();

        for inc in self.includes {
            source.push_str(&inc);
            source.push('\n');
        }

        source.push('\n');

        for ty in self.active_types {
            if let Some(type_def) = get_c_repr_definition(dict, ty.clone(), false) {
                let type_name = get_c_repr_type(dict, &ty);
                source.push_str(&format!("typedef {} {};\n", type_def, type_name));
            } else {
                eprintln!("cant get c-repr type for type '{}'", ty.pretty(dict,0));
            }
        }
        source.push('\n');


        for m in self.macro_calls {
            source.push_str(&m);
            source.push('\n');
        }
        source.push('\n');

        for m in self.active_instantiations {
            source.push_str(&m.generate_instantiation(dict, &HashMap::new()).expect("cant create function"));
        }
        source
    }

    pub fn bake_morphism(
        &mut self,
        dict: &mut impl laddertypes::TypeDict,
        morph_inst: MorphismInstance<LdmcPrimMorph>,
    ) -> Result<LdmcPrimMorph, ()> {
        let ty = morph_inst.get_type();
        let symbol = encode_morph_type_to_symbol(dict, &ty);

        match &morph_inst {
            MorphismInstance::Primitive { ψ, σ, morph } => {
                let mut c_source = String::new();
                for (ty_id, kind) in morph.type_args.iter() {
                    if let laddertypes::TypeID::Var(var_id) = ty_id {
                        //if morph_inst.get_type().strip_halo().src_type.contains_var(*var_id) ||
                        //morph_inst.get_type().strip_halo().dst_type.contains_var(*var_id) {
                            if let Some(val) = σ.get(ty_id) {
                                let type_var_value =
                                    if let Some(c_repr_type) = get_c_repr_definition(dict, val.clone(), true) {
                                        c_repr_type
                                    } else {
                                        encode_type_to_value(dict, &val)
                                    };

                                c_source.push_str(&format!("    #define {} {}\n", dict.get_typename(&ty_id).unwrap(), type_var_value));
                            }
                            //}
                    }
                }
                c_source.push_str(&morph.c_source);
                for (ty_id, kind) in morph.type_args.iter() {
                    if let laddertypes::TypeID::Var(var_id) = ty_id {
                        //if morph_inst.get_type().strip_halo().src_type.contains_var(*var_id) ||
                        //morph_inst.get_type().strip_halo().dst_type.contains_var(*var_id) {

                            c_source.push_str(&format!("\n    #undef {}", dict.get_typename(&ty_id).unwrap()));
                            //}
                    }
                }

                Ok(LdmcPrimMorph{
                    symbol: morph.instantiated_symbol_name(dict, σ),
                    type_args: Vec::new(),
                    ty: morph_inst.get_type().apply_subst(σ).strip_halo(),
                    c_source
                })
            },
            MorphismInstance::Chain { path } => {
                let mut c_source = String::new();

                if path.len() > 1 {
                    c_source.push_str(r#"
            uint8_t bufA[4096];
            uint8_t bufB[4096];
    "#);
                }

                for (i,morph) in path.iter().enumerate() {
                    if let Ok(inst) = self.add_instantiation(dict, morph.clone()) {
                        let morph_symbol = inst.instantiated_symbol_name(dict, &morph.get_subst());
                        let src_buf = if i == 0 { "(void*)src" } else if i%2 == 0 { "(void*)bufA" } else { "(void*)bufB" };
                        let dst_buf = if i+1 == path.len() { "(void*)dst" } else if i%2 == 0 { "(void*)bufB" } else { "(void*)bufA" };

                        c_source.push_str(&format!(r#"
        FUSE( {}, {}, {} );"#,
                            morph_symbol, src_buf, dst_buf,
                        ));
                    } else {
                        c_source.push_str(&format!("/* ERROR: missing morphism */"));
                        eprintln!("failed to add instantiation of item morphism");
                    }
                }

                Ok(LdmcPrimMorph {
                    symbol, type_args: Vec::new(), ty,
                    c_source
                })
            }
            MorphismInstance::MapSeq { ψ, seq_repr, item_morph } => {
                if let Ok(item_morph_inst) = self.add_instantiation(dict, item_morph.as_ref().clone()) {
                    if let Some(seq_repr) = seq_repr {
                        dict.add_varname("Length".into());
                        dict.add_varname("LengthType".into());
                        dict.add_varname("TerminatorValue".into());

                        if let Ok(γ) = laddertypes::constraint_system::unify(
                            &dict.parse_desugared("<StaticLength Length>").expect("parse type template").sugar(dict),
                            seq_repr.as_ref()
                        ) {
                            let length = γ.get(&dict.get_typeid(&"Length".into()).expect("")).expect("cant get Length");
                            match length {
                                TypeTerm::Num(l) => {
                                    let item_morph_symbol = item_morph_inst.instantiated_symbol_name(dict, &HashMap::new());

                                    self.add_type( dict, morph_inst.get_type().strip_halo().src_type );
                                    self.add_type( dict, morph_inst.get_type().strip_halo().dst_type );

                                    let c_source = format!(r#"
                                        for( size_t i = 0; i < {}; ++i ) {{
                                            FUSE( {}, &src->items[i], &dst->items[i] );
                                        }}
                                        "#,
                                        l,
                                        item_morph_symbol,
                                    );

                                    Ok(LdmcPrimMorph{
                                        symbol, type_args: Vec::new(), ty,
                                        c_source
                                    })
                                }
                                _ => {
                                    eprintln!("invalid length '{}'", length.pretty(dict, 0));
                                    Err(())
                                }
                            }
                        }

                        else if let Ok(γ) = laddertypes::constraint_system::unify(
                            &dict.parse_desugared("<LengthPrefix LengthType>").expect("parse type template").sugar(dict),
                            seq_repr.as_ref()
                        ) {
                            // todo: assert that length type is native.UIntX
                            //let length_type = γ.get(&dict.get_typeid(&"LengthType".into()).expect("")).expect("cant get LengthType");
                            let item_morph_symbol = item_morph_inst.instantiated_symbol_name(dict, &HashMap::new());

                            self.add_type( dict, morph_inst.get_type().strip_halo().src_type );
                            self.add_type( dict, morph_inst.get_type().strip_halo().dst_type );

                            let c_source = format!(r#"
                                for( size_t i = 0; i < src->len; ++i ) {{
                                    FUSE( {}, &src->items[i], &dst->items[i] );
                                }}
                                dst->len = src->len;
                                "#,
                                item_morph_symbol,
                            );

                            Ok(LdmcPrimMorph{
                                symbol, type_args: Vec::new(), ty,
                                c_source
                            })
                        }

                        else if let Ok(γ) = laddertypes::constraint_system::unify(
                            &dict.parse_desugared("<ValueTerminated TerminatorValue>").expect("parse type template").sugar(dict),
                            seq_repr.as_ref()
                        ) {
                            let terminator_value = γ.get(&dict.get_typeid(&"TerminatorValue".into()).expect("")).expect("cant get TerminatorValue");
                            let item_morph_symbol = item_morph_inst.instantiated_symbol_name(dict, &HashMap::new());
                            let terminator = encode_type_to_value(dict, terminator_value);

                            let c_source = format!(r#"
                                while( *src != {} ) {{
                                    FUSE( {}, src, dst );
                                    ++src;
                                    ++dst;
                                }}
                                *dst = {};"#,
                                terminator,
                                item_morph_symbol,
                                terminator
                            );

                            Ok(LdmcPrimMorph{
                                symbol, type_args: Vec::new(), ty,
                                c_source
                            })
                        }


                        else {
                            eprintln!("Error: Unknown Seq- Representation!!");
                            Err(())
                        }
                    } else {
                        eprintln!("Error: missing Seq- Representation!!");
                        Err(())
                    }
                } else {
                    eprintln!("failed to add item-morph instantiation");
                    Err(())
                }
            },
            MorphismInstance::MapStruct { ψ, src_struct_repr, dst_struct_repr, member_morph } => {

                let mut c_source = String::new();

                for (name, morph) in member_morph.iter() {
                    if let Ok(inst) = self.add_instantiation(dict, morph.clone()) {
                        let name = name.replace("-", "_").replace(".","_dot_");
                        c_source.push_str(
                            &format!("
        FUSE( {}, &src->{}, &dst->{} );",
                            inst.symbol,
                            name, name
                        ));
                    } else {
                        c_source.push_str(&format!("/* ERROR: missing morphism for struct member '{}' */", name));
                        eprintln!("failed to create morphism instantiation for struct member");
                        return Err(());
                    }
                }

                Ok(LdmcPrimMorph{
                    symbol, type_args: Vec::new(), ty,
                    c_source
                })
            }
            MorphismInstance::MapEnum { ψ, enum_repr, variant_morph } => {
                todo!();
            }
        }
    }
}

pub fn generate_main(dict: &mut impl TypeDict, morph: MorphismInstance<LdmcPrimMorph>) -> Result<String, ()> {
    let mut target = LdmcCTargetMorph::new();
    let ty = morph.get_type();
    match target.add_instantiation(dict, morph) {
        Ok(inst) => {
            let mut c_source = target.into_c_source(dict);

            c_source.push_str(&format!(r#"
        #include <unistd.h>

        int main() {{
            uint8_t bufIn[4096];
            uint8_t bufOut[4096];"#));

            let (src_top, src_floor) = ty.src_type.get_floor_type();
            if src_floor == dict.parse_desugared("<Seq~<ValueTerminated 0> native.UInt8>").expect("").sugar(dict) {
                c_source.push_str("scanf(\"%s\", bufIn);");
            } else {
                c_source.push_str("read(0, bufIn, sizeof(bufIn));");
            }

            c_source.push_str(&format!(r#"FUSE( {}, (void const*)bufIn, (void*)bufOut );"#, inst.instantiated_symbol_name(dict, &HashMap::new())));

            if let Ok(ψ) = laddertypes::constraint_system::subtype_unify(
                &ty.src_type,
                &dict.parse_desugared("<Seq~<ValueTerminated 0> native.UInt8>").expect("").sugar(dict)
            ) {
                c_source.push_str("printf(\"%s\\n\", bufOut);");
            } else {
                c_source.push_str("write(1, bufOut, sizeof(bufOut));");
            }
            c_source.push_str("
            return 0;
        }");

            Ok(c_source)
        }
        Err(err) => {
            eprintln!("failed to create morphism instatiation");
            Err(())
        }
    }
}
