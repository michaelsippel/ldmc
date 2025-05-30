use {
    crate::{
        c_gen::types::{
            encode_morph_type_to_symbol, encode_type_to_value, get_c_repr_definition, get_c_repr_kind, get_c_repr_type
        },
        morphism::LdmcPrimMorph
    },
    laddertypes::{
        parser::*, Context, HashMapSubst, LayeredContext, Morphism, MorphismInstance, MorphismType, Substitution, SubstitutionMut, TypeDict, TypeID, TypeKind, TypeTerm
    }, std::{collections::HashMap, ops::Deref, sync::{Arc, RwLock}}
};

pub struct LdmcCTargetMorph {
    header_blocks: Vec< String >,
    header_dependencies: HashMap< MorphismType, usize >,
    active_headers: Vec< usize >,
    active_types: Vec< TypeTerm >,
    active_morphisms: Vec< LdmcPrimMorph >,
    active_lenpfx_types: Vec< (TypeTerm, TypeTerm) >,
    typedefs: Vec< String >,
    macro_calls: Vec< String >
}

impl LdmcCTargetMorph {
    pub fn add_required_header_block(&mut self, block: String) {
        let i = self.header_blocks.len();
        self.active_headers.push(i);
        self.header_blocks.push(block);
    }

    pub fn new(
        include_blocks: Vec< String >,
        include_dependencies: HashMap< MorphismType, usize >
    ) -> Self {
        let mut m = LdmcCTargetMorph {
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

    pub fn add_type(&mut self, mut ctx: Arc<RwLock<Context>>, ty: TypeTerm) {
        let ty = ty.strip();
        if ! self.active_types.contains(&ty) {
            eprintln!("add type {}", ty.pretty(&mut ctx,0));

            let (ht,ft) = ty.get_floor_type();
            if ht.is_empty() {

                match &ft {
                    TypeTerm::Seq { seq_repr, items } => {
                        let item_type = items.first().unwrap().clone();
                        self.add_type(ctx.clone(), item_type.clone());

                        if let Some(seq_repr) = seq_repr {
                            let mut ctx = ctx.scope();
                            ctx.add_variable("LengthType", TypeKind::Type);
                            if let Ok(σ) =
                                laddertypes::constraint_system::unify(
                                    seq_repr.as_ref(),
                                    &ctx.parse_desugared("<LengthPrefix LengthType>").expect("").sugar(&mut ctx)
                                )
                            {
                                let length_type = σ.get(&ctx.get_varid("LengthType").expect("")).expect("cant get Length type");
                                self.add_type(ctx.clone(), length_type.clone());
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

                self.active_types.push(ty.clone());
                if let Some(type_def) = get_c_repr_definition(ctx.clone(), ft, false) {
                    let type_name = get_c_repr_type(&ctx, &ty);
                    self.typedefs.push(format!("typedef {} {};\n", type_def, type_name));
                } else {
                    eprintln!("cant get c-repr type for type '{}'", ty.pretty(&mut ctx,0));
                }
            } else {
                let type_name = get_c_repr_type(&ctx, &ty);
                let type_def = get_c_repr_type(&ctx, &ft);
                self.add_type(ctx, ft);
                self.typedefs.push(format!("typedef {} {};\n", type_def, type_name));
            }
        }
    }

    pub fn add_instantiation(
        &mut self,
        ctx: Arc<RwLock<Context>>,
        morph: MorphismInstance<LdmcPrimMorph>,
    ) -> Result<LdmcPrimMorph, ()> {
        let mut σ = HashMap::new();
        let new_inst = self.bake_morphism(ctx.clone(), TypeTerm::unit(), &mut σ, morph)?;
        if ! self.active_morphisms.contains(&new_inst) {
            self.active_morphisms.push(new_inst.clone());
        }

        let ty = new_inst.get_type().strip_common_rungs();
        self.add_type(ctx.clone(), ty.src_type);
        self.add_type(ctx, ty.dst_type);

        Ok(new_inst)
    }

    pub fn into_c_source(mut self, ctx: Arc<RwLock<Context>>) -> String {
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

        for m in self.active_morphisms {
            source.push_str(&m.generate_instantiation(ctx.clone(), &HashMap::new()).expect("cant create function"));
        }
        source
    }

    pub fn bake_morphism(
        &mut self,
        ctx: Arc<RwLock<Context>>,
        mut ψ: TypeTerm,
        σ: &mut HashMapSubst,
        morph_inst: MorphismInstance<LdmcPrimMorph>,
    ) -> Result<LdmcPrimMorph, ()> {
        let ty = morph_inst.get_type();
        let symbol = encode_morph_type_to_symbol(&ctx, &ty);

        match &morph_inst {
            MorphismInstance::Id { τ } => {
                self.add_required_header_block("#include <string.h>".into());
                Ok(LdmcPrimMorph {
                    symbol,
                    type_args: Vec::new(),
                    ty: MorphismType { bounds: Vec::new(), src_type: τ.clone(), dst_type: τ.clone() },
                    c_source: String::from("memcpy(dst, src, sizeof(*src));")
                })
            }
            MorphismInstance::Sub { ψ:ψ1, m } => {
                ψ = TypeTerm::Ladder(vec![ ψ1.clone(), ψ.clone() ]).normalize();
                self.bake_morphism(ctx, ψ, σ, m.deref().clone())
            }
            MorphismInstance::Specialize { σ:σ1, m } => {
                σ.append(&σ1);
                self.bake_morphism(ctx, ψ, σ, m.deref().clone())
            }
            MorphismInstance::Primitive { m: morph } => {
                if let Some(i) = self.header_dependencies.get(&morph.get_type()) {
                    self.active_headers.push(*i);
                }

                let mut c_source = String::new();
                for (v, kind) in morph.type_args.iter() {
                        if let Some(val) = σ.get(v) {
                            let type_var_value =
                                if kind == "Type" {
                                    get_c_repr_type(&ctx, val)
                                } else {
                                    encode_type_to_value(&ctx, val)
                                };
                            c_source.push_str(&format!("    #define {} {}\n", ctx.get_varname(*v).unwrap(), type_var_value));
                        }
                }
                c_source.push_str(&morph.c_source);
                for (v, kind) in morph.type_args.iter() {
                    c_source.push_str(&format!("\n    #undef {}", ctx.get_varname(*v).unwrap()));
                }

                Ok(LdmcPrimMorph{
                    symbol: morph.instantiated_symbol_name(&ctx, σ),
                    type_args: Vec::new(),
                    ty: morph_inst.get_type().apply_subst(σ).strip_common_rungs(),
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
                    if let Ok(inst) = self.add_instantiation(ctx.clone(), morph.clone()) {
                        let morph_symbol = inst.instantiated_symbol_name(&ctx, &morph.get_subst());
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
            MorphismInstance::MapSeq { seq_repr, item_morph } => {
                if let Ok(item_morph_inst) = self.add_instantiation(ctx.clone(), item_morph.as_ref().clone()) {
                    if let Some(seq_repr) = seq_repr {
                        let mut ctx = ctx.scope();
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
                                    let item_morph_symbol = item_morph_inst.instantiated_symbol_name(&ctx, &HashMap::new());

                                    self.add_type( ctx.clone(), morph_inst.get_type().strip_common_rungs().src_type );
                                    self.add_type( ctx.clone(), morph_inst.get_type().strip_common_rungs().dst_type );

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
                            let item_morph_symbol = item_morph_inst.instantiated_symbol_name(&ctx, &HashMap::new());

                            self.add_type( ctx.clone(), morph_inst.get_type().strip_common_rungs().src_type );
                            self.add_type( ctx.clone(), morph_inst.get_type().strip_common_rungs().dst_type );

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
                            &ctx.parse_desugared("<ValueTerminated TerminatorValue>").expect("parse type template").sugar(&mut ctx),
                            seq_repr.as_ref()
                        ) {
                            let terminator_value = γ.get(&ctx.get_varid("TerminatorValue").expect("")).expect("cant get TerminatorValue");
                            let item_morph_symbol = item_morph_inst.instantiated_symbol_name(&ctx, &HashMap::new());
                            let terminator = encode_type_to_value(&ctx, terminator_value);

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
            MorphismInstance::MapStruct { src_struct_repr, dst_struct_repr, member_morph } => {

                let mut c_source = String::new();

                for (name, morph) in member_morph.iter() {
                    if let Ok(inst) = self.add_instantiation(ctx.clone(), morph.clone()) {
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

                Ok(LdmcPrimMorph{
                    symbol, type_args: Vec::new(), ty,
                    c_source
                })
            }
            MorphismInstance::MapEnum { enum_repr, variant_morph } => {
                todo!();
            }
        }
    }
}
