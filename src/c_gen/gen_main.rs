use {
    laddertypes::{TypeDict, morphism::MorphismInstance, parser::*},
    crate::LdmcPrimMorph,
    crate::c_gen::LdmcCTargetMorph,
    std::collections::HashMap,
};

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
