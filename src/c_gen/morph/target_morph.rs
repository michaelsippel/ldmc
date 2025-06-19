use {
    crate::{
        c_gen::types::{
            encode_morph_type_to_symbol, encode_type_to_value, get_c_repr_definition, get_c_repr_type
        },
        morphism::LdmcPrimMorph
    },
    laddertypes::{
        parser::*, ContextPtr, HashMapSubst, LayeredContext, Morphism, MorphismInstance, MorphismType, SubstitutionMut, TypeDict, TypeKind, TypeTerm
    }, std::{collections::HashMap, ops::Deref}
};

pub struct LdmcCTargetMorph {
    Γ: ContextPtr,
    header_blocks: Vec< String >,
    header_dependencies: HashMap< MorphismType, usize >,
    active_headers: Vec< usize >,
    active_types: Vec< TypeTerm >,
    active_morphisms: Vec< (HashMapSubst, LdmcPrimMorph) >,
    active_lenpfx_types: Vec< (TypeTerm, TypeTerm) >,
    typedefs: Vec< String >,
    macro_calls: Vec< String >
}

impl LdmcCTargetMorph {
    pub fn add_required_header_block(&mut self, block: String) {
        if ! self.header_blocks.contains(&block) {
            let i = self.header_blocks.len();
            self.active_headers.push(i);
            self.header_blocks.push(block);
        }
    }

    pub fn new(
        Γ: ContextPtr,
        include_blocks: Vec< String >,
        include_dependencies: HashMap< MorphismType, usize >
    ) -> Self {
        let mut m = LdmcCTargetMorph {
            Γ,
            header_blocks: include_blocks,
            header_dependencies: include_dependencies,
            active_headers: Vec::new(),
            active_morphisms: Vec::new(),
            active_types: Vec::new(),
            active_lenpfx_types: Vec::new(),
            typedefs: Vec::new(),
            macro_calls: Vec::new()
        };

        m.add_required_header_block(
            "/* default ldmc header */
#include <stdint.h>
#define FUSE(morph, src, dst) { int result = morph(src,dst); if(result) return result; }

".into()
        );
        m
    }

    pub fn add_type(&mut self, ty: TypeTerm) {
        let ty = ty.strip();
        if ! self.active_types.contains(&ty) {
            eprintln!("add type {}", ty.pretty(&mut self.Γ,0));
            self.active_types.push(ty.clone());

            let (ht,ft) = ty.get_floor_type();
            if ht.is_empty() {

                match &ft {
                    TypeTerm::Seq { seq_repr, items } => {
                        let item_type = items.first().unwrap().clone();
                        self.add_type(item_type.clone());

                        if let Some(seq_repr) = seq_repr {
                            let mut ctx = self.Γ.scope();
                            ctx.add_variable("LengthType", TypeKind::Type);
                            if let Ok(σ) =
                                laddertypes::constraint_system::unify(
                                    seq_repr.as_ref(),
                                    &ctx.parse_desugared("<LengthPrefix LengthType>").expect("").sugar(&mut ctx)
                                )
                            {
                                let length_type = σ.get(&ctx.get_varid("LengthType").expect("")).expect("cant get Length type");
                                self.add_type(length_type.clone());
                                self.macro_calls.push(
                                    format!("DEFINE_LENGTH_PREFIX_ARRAY({}, {})\n",
                                        get_c_repr_type(&ctx, &length_type),
                                        get_c_repr_type(&ctx, &item_type)
                                    )
                                );
                            }
                        }
                    }
                    _ => {}
                }

                if let Some(type_def) = get_c_repr_definition(self.Γ.clone(), ft, false) {
                    let type_name = get_c_repr_type(&self.Γ, &ty);
                    self.typedefs.push(format!("typedef {} {};\n", type_def, type_name));
                } else {
                    eprintln!("cant get c-repr type for type '{}'", ty.pretty(&mut self.Γ,0));
                }
            } else {
                let type_name = get_c_repr_type(&self.Γ, &ty);
                let type_def = get_c_repr_type(&self.Γ, &ft);
                self.add_type(ft);
                self.typedefs.push(format!("typedef {} {};\n", type_def, type_name));
            }
        }
    }

    pub fn add_instantiation(
        &mut self,
        Γ: &ContextPtr,
        morph: MorphismInstance<LdmcPrimMorph>,
    ) -> Result<(HashMapSubst, LdmcPrimMorph), ()> {
        let (σs, new_inst) = self.bake_morphism(TypeTerm::unit(), Γ, morph)?;
        eprintln!("add inst: σs.len() = {}", σs.len());
        if ! self.active_morphisms.contains(&(σs.clone(), new_inst.clone())) {
            self.active_morphisms.push((σs.clone(), new_inst.clone()));
        }

        let ty = new_inst.get_type();//.apply_subst(&new_inst.Γ);
        self.add_type(ty.src_type);
        self.add_type(ty.dst_type);

        Ok((σs, new_inst))
    }

    pub fn into_c_source(mut self) -> String {
        let mut source = String::new();
        self.active_headers.sort();
        self.active_headers.dedup();
        self.typedefs.dedup();
        self.macro_calls.dedup();

        for i in self.active_headers {
            source.push_str( &self.header_blocks[i] );
            source.push('\n');
        }
        source.push('\n');

        for typedef in self.typedefs {
            source.push_str(&typedef);
        }

        source.push('\n');


        for m in self.macro_calls {
            source.push_str(&m);
            source.push('\n');
        }
        source.push('\n');

        for (σs, mut m) in self.active_morphisms {
            source.push_str(&m.generate_instantiation(&self.Γ, &σs).expect("cant create function"));
        }
        source
    }

    pub fn bake_morphism(
        &mut self,
        mut ψ: TypeTerm,
        Γ0: &ContextPtr,
        morph_inst: MorphismInstance<LdmcPrimMorph>,
    ) -> Result<(HashMapSubst, LdmcPrimMorph), ()> {

        let ty = morph_inst.get_type();
        let symbol = encode_morph_type_to_symbol(&Γ0, &ty);

        eprintln!("BAKE {}", symbol);

        match &morph_inst {
            MorphismInstance::Id { τ } => {
                self.add_required_header_block("#include <string.h>".into());
                Ok((HashMap::new(), LdmcPrimMorph {
                    symbol,
                    Γ: Γ0.clone(),
                    ty: MorphismType { bounds: Vec::new(), src_type: τ.clone(), dst_type: τ.clone() }.apply_subst(Γ0),
                    c_source: String::from("memcpy(dst, src, sizeof(*src));")
                }))
            }
            MorphismInstance::Sub { ψ:ψ1, m } => {
                ψ = TypeTerm::Ladder(vec![ ψ1.clone(), ψ.clone() ]).normalize();
                self.bake_morphism(ψ, Γ0, m.deref().clone())
            }
            MorphismInstance::Specialize { Γ, m } => {
                self.bake_morphism(ψ, Γ, m.deref().clone())
            }
            MorphismInstance::Primitive { σs, m: morph } => {

                if let Some(i) = self.header_dependencies.get(&morph.get_type()) {
                    self.active_headers.push(*i);
                }

                let mut c_source = String::new();

                let m_ctx = morph.ctx().clone();
                let mut new_ctx = self.Γ.scope();
                for (i,entry) in m_ctx.0.read().unwrap().γ.iter().enumerate() {
                    if let Some(mut val) = σs.get(&(i as u64)).cloned() {
                        val.apply_subst(Γ0);

                        let type_var_value =
                            match m_ctx.get_varkind(i as u64) {
                                Some(TypeKind::Type) => {
                                    eprintln!("type VAR ({}) : Type", i);
                                    get_c_repr_type(&Γ0, &val)
                                },
                                Some(TypeKind::ValueUInt) => {
                                    eprintln!("type VAR ({}) : UINnt", i);
                                    eprintln!("[In CTX: ={:?}]", Γ0);
                                    encode_type_to_value(&Γ0, &val)
                                },
                                _ => "/* ERROR */".into()
                            };

                        c_source.push_str(&format!("    #define {} {}\n", entry.symbol, type_var_value));
                    } else {
                        // todo: add variable to new_ctx
                        c_source.push_str(&format!("// Error: cannot '#define': missing variable name for Var({})", i));
                    }
                }
                c_source.push_str(&morph.c_source);
                for entry in m_ctx.0.read().unwrap().γ.iter() {
                    c_source.push_str(&format!("\n    #undef {}", entry.symbol));
                }

                Ok((σs.clone(), LdmcPrimMorph{
                    symbol: morph.instantiated_symbol_name(Γ0, σs),
                    Γ: new_ctx,
                    ty: morph_inst.get_type().apply_subst(Γ0),
                    c_source
                }))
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
                    if let Ok((σs, inst)) = self.add_instantiation(Γ0, morph.clone()) {
                        //let ty = inst.get_type().apply_subst(&inst.Γ).apply_subst(Γ0);
                        let morph_symbol = inst.instantiated_symbol_name(Γ0, &σs);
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

                Ok((HashMap::new(), LdmcPrimMorph {
                    symbol, ty: ty.apply_subst(Γ0),
                    Γ: Γ0.clone(),
                    c_source
                }))
            }
            MorphismInstance::MapSeq { seq_repr, item_morph } => {
                if let Ok((σs, item_morph_inst)) = self.add_instantiation(Γ0, item_morph.as_ref().clone()) {
                    if let Some(seq_repr) = seq_repr {
                        let mut ctx = Γ0.scope();
                        ctx.add_variable("Length", TypeKind::ValueUInt);
                        ctx.add_variable("LengthType", TypeKind::Type);
                        ctx.add_variable("TerminatorValue", TypeKind::ValueUInt);

                        if let Ok(γ) = laddertypes::constraint_system::unify(
                            &ctx.parse_desugared("<StaticLength Length>").expect("parse type template").sugar(&mut ctx),
                            seq_repr.as_ref()
                        ) {
                            let length = γ.get(&ctx.get_varid("Length").expect("")).expect("cant get Length");
                            match length {
                                TypeTerm::Num(l) => {
                                    let item_morph_symbol = item_morph_inst.instantiated_symbol_name(&Γ0, &σs);

                                    let mty = morph_inst.get_type().strip_common_rungs().apply_subst(&σs);
                                    self.add_type( mty.src_type );
                                    self.add_type( mty.dst_type );

                                    let c_source = format!(r#"
                                        for( size_t i = 0; i < {}; ++i ) {{
                                            FUSE( {}, &src->items[i], &dst->items[i] );
                                        }}
                                        "#,
                                        l,
                                        item_morph_symbol,
                                    );

                                    Ok((σs, LdmcPrimMorph{
                                        Γ: Γ0.clone(),
                                        symbol, ty,
                                        c_source
                                    }))
                                }
                                _ => {
                                    eprintln!("invalid length '{}'", length.pretty(&mut ctx, 0));
                                    Err(())
                                }
                            }
                        }

                        else if let Ok(γ) = laddertypes::constraint_system::unify(
                            &ctx.parse_desugared("<LengthPrefix LengthType>").expect("parse type template").sugar(&mut ctx),
                            seq_repr.as_ref()
                        ) {
                            // todo: assert that length type is native.UIntX
                            //let length_type = γ.get(&dict.get_typeid(&"LengthType".into()).expect("")).expect("cant get LengthType");
                            let item_morph_symbol = item_morph_inst.instantiated_symbol_name(&Γ0, &σs);

                            self.add_type( morph_inst.get_type().strip_common_rungs().src_type );
                            self.add_type( morph_inst.get_type().strip_common_rungs().dst_type );

                            let c_source = format!(r#"
                                for( size_t i = 0; i < src->len; ++i ) {{
                                    FUSE( {}, &src->items[i], &dst->items[i] );
                                }}
                                dst->len = src->len;
                                "#,
                                item_morph_symbol,
                            );

                            Ok((σs, LdmcPrimMorph{
                                Γ: Γ0.clone(),
                                symbol, ty,
                                c_source
                            }))
                        }

                        else if let Ok(γ) = laddertypes::constraint_system::unify(
                            &ctx.parse_desugared("<ValueTerminated TerminatorValue>").expect("parse type template").sugar(&mut ctx),
                            seq_repr.as_ref()
                        ) {
                            let terminator_value = γ.get(&ctx.get_varid("TerminatorValue").expect("")).expect("cant get TerminatorValue");
                            let item_morph_symbol = item_morph_inst.instantiated_symbol_name(&Γ0, &σs);
                            let terminator = encode_type_to_value(&Γ0, terminator_value);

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

                            Ok((σs.clone(), LdmcPrimMorph{
                                Γ: Γ0.clone(),
                                symbol, ty,
                                c_source
                            }))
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
            MorphismInstance::MapStruct { struct_repr, member_morph } => {

                let mut c_source = String::new();

                let mut σs0 = HashMap::new();

                for (name, morph) in member_morph.iter() {
                    if let Ok((σs, inst)) = self.add_instantiation(Γ0, morph.clone()) {
                        σs0.append(&σs);
                        let name = name.replace("-", "_").replace(".","_dot_");
                        c_source.push_str(
                            &format!("
        FUSE( {}, (void*)&src->{}, (void*)&dst->{} );",
                            inst.symbol,
                            name, name
                        ));
                    } else {
                        c_source.push_str(&format!("/* ERROR: missing morphism for struct member '{}' */", name));
                        eprintln!("failed to create morphism instantiation for struct member");
                        return Err(());
                    }
                }

                Ok((σs0, LdmcPrimMorph{
                    Γ: Γ0.clone(),
                    symbol,
                    ty,
                    c_source
                }))
            }
            MorphismInstance::MapEnum { enum_repr, variant_morph } => {
                todo!();
            }
        }
    }
}
