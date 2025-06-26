use {
    super::types::get_c_repr_arg_type, crate::{c_gen::LdmcCTargetMorph, LdmcPrimMorph},
    laddertypes::{morphism::MorphismInstance, parser::*, Context, ContextPtr, LayeredContext, MorphismType, TypeDict},
    std::{collections::HashMap, sync::{Arc, RwLock}}
};

pub fn generate_lib(
    ctx: &ContextPtr,
    include_blocks: Vec< String >,
    include_dependencies: HashMap< MorphismType, usize >,
    morphisms: Vec< (String, MorphismInstance<LdmcPrimMorph>) >
) -> Result<String, ()> {
    let mut root_ctx = ctx.scope(laddertypes::AddressingMode::StackUp);
    let mut target = LdmcCTargetMorph::new( root_ctx.clone(), include_blocks, include_dependencies );
    let mut wrappers = String::new();

    for (name, morph) in morphisms {
        match target.add_instantiation(HashMap::new(), morph) {
            Ok((σs, inst)) => {
                if name == "main" {
                    let mut c_source = String::new();
                    c_source.push_str(&format!(r#"
                #include <unistd.h>

                int main() {{
                    uint8_t bufIn[4096];
                    uint8_t bufOut[4096];"#));

                    if let Ok(_) = laddertypes::subtype_unify(
                        &inst.ty.apply_subst(&σs).src_type,
                        &root_ctx.parse("[~<ValueTerminated '\\n'> Char~Ascii~native.UInt8]").expect("")
                    ) {
                        c_source.push_str("scanf(\"%s\", bufIn);\n");
                    } else {
                        c_source.push_str("read(0, bufIn, sizeof(bufIn));\n");
                    }

                    c_source.push_str(
                        &format!(r#"FUSE( {}, (void const*)bufIn, (void*)bufOut );
"#,
                        inst.instantiated_symbol_name(&root_ctx, &σs)
                    ));

                    if let Ok(ψ) = laddertypes::subtype_unify(
                        &inst.ty.dst_type,
                        &root_ctx.parse("[~<ValueTerminated 0> native.UInt8]").expect("")
                    ) {
                        c_source.push_str("printf(\"%s\\n\", bufOut);\n");
                    } else {
                        c_source.push_str("write(1, bufOut, sizeof(bufOut));\n");
                    }
                    c_source.push_str("
                    return 0;
                }");
                    wrappers.push_str(&c_source);
                } else {
                    target.add_type(inst.ty.src_type.clone());
                    target.add_type(inst.ty.dst_type.clone());

                    wrappers.push_str(&format!("
                        int {} (
                            {} const * restrict src,
                            {} * restrict dst
                        ) {{
                            return {}( (void*)src, (void*)dst );
                        }}
                    ", name,
                        get_c_repr_arg_type(root_ctx.clone(), &inst.ty.src_type),
                        get_c_repr_arg_type(root_ctx.clone(), &inst.ty.dst_type),
                        inst.instantiated_symbol_name(&root_ctx, &σs)
                    ));
                }
            }
            Err(_err) => {
                eprintln!("failed to create morphism instatiation");
                return Err(());
            }
        }
    }

    let mut c_source = target.into_c_source();
    c_source.push_str(&wrappers);

    Ok(c_source)
}
