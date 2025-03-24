use {
    crate::{morphism::{LdmcMorphism, LdmcPrimCMorphism}, struct_layout::{get_type_size, ObjectSize, StructLayout}},
    laddertypes::{morphism::{Morphism, MorphismInstance}, parser::*, unparser::*, TypeDict, TypeTerm},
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
pub fn get_c_repr_type(dict: &mut impl TypeDict, t: laddertypes::TypeTerm, skip_pointer: bool) -> Option<String> {
    let lnf = t.normalize().decurry().get_lnf_vec();

    match lnf.last() {
        Some(t) => {
            if t == &dict.parse("Byte").expect("parse")
            || t == &dict.parse("native.UInt8").expect("parse")
            || t == &dict.parse("<StaticLength 8 Bit>").expect("parse")
            {
                Some("uint8_t".into())
            } else if t == &dict.parse("native.UInt16").expect("parse") {
                Some("uint16_t".into())
            } else if t == &dict.parse("native.UInt32").expect("parse") {
                Some("uint32_t".into())
            } else if t == &dict.parse("native.UInt64").expect("parse") {
                Some("uint64_t".into())
            } else if t == &dict.parse("native.Float").expect("parse") {
                Some("float".into())
            } else if t == &dict.parse("native.Double").expect("parse") {
                Some("double".into())
            } else {
                match t {
                    laddertypes::TypeTerm::App(args) => {
                        if args[0] == laddertypes::TypeTerm::TypeID(dict.get_typeid(&"LengthPrefix".into()).unwrap())
                        {
                            let length_c_type : String = get_c_repr_type(dict, args[1].clone(), false)?;
                            let item_c_type : String = get_c_repr_type(dict, args[2].clone(), false)?;

                            match length_c_type.as_str() {
                                "uint8_t" |
                                "uint16_t" |
                                "uint32_t" |
                                "uint64_t" => {}
                                _ => {
                                    eprintln!("invalid length type!");
                                    return None;
                                }
                            }
                            match item_c_type.as_str() {
                                "uint8_t" |
                                "uint16_t" |
                                "uint32_t" |
                                "uint64_t" => {}
                                _ => {
                                    eprintln!("invalid item type!");
                                    return None;
                                }
                            }

                            Some(format!("LengthPrefix_{}_Array_{}", length_c_type, item_c_type))
                        }
                        else if args[0] == laddertypes::TypeTerm::TypeID(dict.get_typeid(&"ValueTerminated".into()).unwrap())
                        {
                            let _delim_val = args[1].clone();
                            let c_type = get_c_repr_type(dict, args[2].clone(), false)?;
                            if skip_pointer {
                                Some(c_type)
                            } else {
                                Some(format!("{} *", c_type))
                            }
                        }
                        else if args[0] == laddertypes::TypeTerm::TypeID(dict.get_typeid(&"MsbCont".into()).unwrap())
                        {
                            let c_type = get_c_repr_type(dict, args[1].clone(), false)?;
                            if skip_pointer {
                                Some(c_type)
                            } else {
                                Some(format!("{} *", c_type))
                            }
                        }
                        else {

                            if let Some(layout) = StructLayout::parse(dict, t.clone()) {
                                let mut c_type = String::from("struct {\n");

                                for (field_name, field_type) in layout.members.iter() {
                                    let field_c_type = get_c_repr_type(dict, field_type.clone(), false).expect("");
                                    c_type.push_str(&format!("    {} {};\n",
                                        field_c_type,
                                        field_name
                                    ));
                                }

                                c_type.push_str("}");
                                Some(c_type)
                            } else {
                                None
                            }
                        }
                    }

                    _ => None
                }
            }
        }
        None => None
    }
}


pub fn encode_type_to_symbol(dict: &mut impl TypeDict, t: &laddertypes::TypeTerm)-> String {
    match t {
        laddertypes::TypeTerm::Char(c) => {
            match c {
                '.' => format!("_dot_"),
                _ =>
                format!("{}", (*c as u64))
            }
        },
        laddertypes::TypeTerm::Num(n) => {
            format!("{}", n)
        }
        laddertypes::TypeTerm::TypeID(ty_id) => {
            if let Some(name) = dict.get_typename(ty_id) {
                format!("{}", name.replace(".", "_dot_"))
            } else {
                format!("")
            }
        }
        laddertypes::TypeTerm::Ladder(rs) |
        laddertypes::TypeTerm::App(rs) => {
            let mut s = String::new();
            for r in rs {
                s.push('_');
                s.push_str(&encode_type_to_symbol(dict, r));
            }
            s
        }
    }
}

pub fn encode_type_to_value(dict: &mut impl TypeDict, t: &laddertypes::TypeTerm) -> String {
    dict.unparse(t)
}


pub fn generate_main(type_dict: &mut impl TypeDict, path: Vec<MorphismInstance<LdmcMorphism>>, src_type: TypeTerm, dst_type: TypeTerm) {
    let mut i = 0;

    /* todo: collect include files from morphism base */
    println!(r#"
#include <stdio.h>
#include <unistd.h>
#include <string.h>
#include <stdint.h>
#include <stdbool.h>
"#);

    let mut existing_instantiations = Vec::new();
    for morph_inst in path.iter() {
        match &morph_inst.m {
            LdmcMorphism::Primitive( item_morph ) => {
                let name = item_morph.instantiated_symbol_name(type_dict, &morph_inst.σ);
                if ! existing_instantiations.contains(&name) {
                    if let Some(s) = item_morph.generate_instantiation(type_dict, &morph_inst.σ) {
                        println!("{}", s);
                    } else {
                        eprintln!("couldnt generate instance {}", name);
                    }
                    existing_instantiations.push( name );
                }
            }
            LdmcMorphism::LengthPrefixMap { length_prefix_type, item_morph } => {
                let name = item_morph.instantiated_symbol_name(type_dict, &morph_inst.σ);
                if ! existing_instantiations.contains(&name) {
                    if let Some(s) = item_morph.generate_instantiation(type_dict, &morph_inst.σ) {
                        println!("{}", s);
                    } else {
                        eprintln!("couldnt generate instance {}", name);
                    }

                    existing_instantiations.push( name );
                }
            }
            _ => {}
        }
    }

    println!(r#"
int main() {{
uint8_t bufA[128];
uint8_t bufB[128];

memset(bufA, 0, sizeof(bufA));
memset(bufB, 0, sizeof(bufB));

char in_str[] = "read :: {} \n";
char out_str[]= "write:: {} \n";
write(2, in_str, strlen(in_str));
write(2, out_str, strlen(out_str));

int l = read(0, bufA, sizeof(bufA));
//fprintf(stderr, "read  %d bytes\n", l);

        "#,
        type_dict.unparse(&src_type).replace("\\", "\\\\"),
        type_dict.unparse(&dst_type).replace("\\", "\\\\") );

    for morph_inst in path.iter() {
        println!(r#"
/* morph to {}

...with
morph {}
---> {},
subst σ = {:?},
halo  Ψ = {}
*/
{}
"#,
            type_dict.unparse(&morph_inst.get_type().dst_type.param_normalize().decurry()),
            type_dict.unparse(&morph_inst.m.get_type().src_type),
            type_dict.unparse(&morph_inst.m.get_type().dst_type),
            morph_inst.σ,
            type_dict.unparse(&morph_inst.halo),
            morph_inst.m.generate_call(type_dict, &morph_inst.σ, i)
        );

        i += 1;
    }

    let out_buf = if i%2==0 { "bufA" } else { "bufB" };

    let is_string = false;
    if let Ok((halo, σ)) = laddertypes::subtype_unify(
        &dst_type,
        &type_dict.parse("<Seq~<ValueTerminated 0> native.UInt8>").unwrap()
    ) {
        println!(r#"
printf("%s\n", {});"#, out_buf);
    } else if let Ok((halo, σ)) = laddertypes::subtype_unify(
        &dst_type,
        &type_dict.parse("<Seq~<LengthPrefix native.UInt64> native.UInt8>").unwrap()
    ) {
        println!(r#"
        /* write output
         */
        {{
            LengthPrefix_uint64_t_Array_uint8_t * buf = (void*){};
            write(1, {}, sizeof(uint64_t) + buf->len);
        }}"#, out_buf, out_buf);
    } else {
        println!(r#"
write(1, {}, sizeof({}));"#,
            out_buf,
            out_buf
        );
    }


    println!(r#"
return 0;
}}
    "#);

    eprintln!("Success: generated C code");
}

impl LdmcPrimCMorphism {
    pub fn instantiated_symbol_name(&self, dict: &mut impl TypeDict,
        σ: &std::collections::HashMap<laddertypes::TypeID, laddertypes::TypeTerm>) -> String {
        let mut s = self.symbol.clone();
        for (k_id,v) in self.type_args.iter() {
            if let Some(val_trm) = σ.get(k_id) {
                if let laddertypes::TypeID::Var(var_id) = k_id {
                    let name = dict.get_varname(*var_id).unwrap();
                    let val_str = encode_type_to_symbol(dict, val_trm);
                    s.push_str(&format!("_{}_{}", name, val_str));
                }
            } else {
                if let laddertypes::TypeID::Var(var_id) = k_id {
                    let k = dict.get_varname(*var_id).unwrap();
                    s.push_str(&format!("_{:?}_MISSING", k));
                    eprintln!("INCOMPLETE MORPHISM INSTANTIATION, missing {} ({})", k, var_id);
                }
            }
        }
        s
    }

    pub fn expected_c_type_signature(&self, dict: &mut impl TypeDict,
        σ: &std::collections::HashMap<laddertypes::TypeID, laddertypes::TypeTerm>) -> String {
        format!("int {} ({} const * restrict src, {} * restrict dst);",
            self.instantiated_symbol_name(dict, σ),
            get_c_repr_type(dict, self.src_type.clone(), true).expect("cant get c-repr type for src type"),
            get_c_repr_type(dict, self.dst_type.clone(), true).expect("cant get c-repr type for dst type"))
    }

    pub fn generate_instantiation(&self, dict: &mut impl TypeDict, σ: &std::collections::HashMap<laddertypes::TypeID, laddertypes::TypeTerm>) -> Option<String> {
        let mut s = String::new();

        s.push_str(&format!(r#"
int {} ( {} const * restrict src, {} * restrict dst ) {{
"#,
            self.instantiated_symbol_name(dict, &σ),
            get_c_repr_type(dict, self.src_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone(), true).expect("cant get c-repr-type"),
            get_c_repr_type(dict, self.dst_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone(), true).expect("cant get c-repr-type"),
        ));
        for (ty_id, kind) in self.type_args.iter() {
            if let Some(val) = σ.get(ty_id) {
                eprintln!("val = {}", dict.unparse(&val));

                let type_var_value =
                    if let Some(c_repr_type) = get_c_repr_type(dict, val.clone(), true) {
                        c_repr_type
                    } else {
                        encode_type_to_value(dict, val)
                    };

                s.push_str(&format!("    #define {} {}\n", dict.get_typename(&ty_id).unwrap(), type_var_value));
            }
        }

        s.push_str(&self.c_source);

        for (ty_id, kind) in self.type_args.iter() {
            s.push_str(&format!("\n    #undef {}", dict.get_typename(&ty_id).unwrap()));
        }

        s.push_str(&format!(r#"
}}
"#));
        Some(s)
    }
}

impl LdmcMorphism {
    pub fn into_prim_c_morphism(self, dict: &mut impl laddertypes::TypeDict, symbol: String, σ: &std::collections::HashMap<laddertypes::TypeID, laddertypes::TypeTerm>) -> LdmcPrimCMorphism {

        let src_type = self.get_type().src_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone();
        let dst_type = self.get_type().dst_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone();

        let src_c_type = get_c_repr_type(dict, src_type.clone(), true).expect("cant get c-repr type for src type");
        let dst_c_type = get_c_repr_type(dict, dst_type.clone(), true).expect("cant get c-repr type for src type");

        let c_source =
            format!("
typedef {} {}_src_t;

typedef {} {}_dst_t;

int {} ( {}_src_t const * restrict src, {}_dst_t * restrict dst )
{{
{}
    return 0;
}}
                ",
                src_c_type, symbol,
                dst_c_type, symbol,
                symbol, symbol, symbol,
                self.generate_call(dict, σ, 0)
            );

        LdmcPrimCMorphism {
            symbol,
            type_args: Vec::new(),
            src_type,
            dst_type,
            c_source
        }
    }

    pub fn generate_call(&self, dict: &mut impl TypeDict, σ: &std::collections::HashMap<laddertypes::TypeID, laddertypes::TypeTerm>, i: u64) -> String {
        match self {
            LdmcMorphism::Primitive(prim_morph) => {
                let src_c_type = get_c_repr_type(dict, prim_morph.src_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone(), true).expect("cant get c-repr type for src type");
                let dst_c_type = get_c_repr_type(dict, prim_morph.dst_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone(), true).expect("cant get c-repr type for dst type");

                let src_buf = if i%2 == 0 { "bufA" } else { "bufB" };
                let dst_buf = if i%2 == 0 { "bufB" } else { "bufA" };

                format!(r#"
    {{
            {} const * restrict src = (void*) {};
            {} * restrict dst = (void*) {};
            {} ( src, dst );
    }}"#,
                    src_c_type, src_buf,
                    dst_c_type, dst_buf,
                    prim_morph.instantiated_symbol_name(dict, σ),
                )
            }
            LdmcMorphism::LengthPrefixMap { length_prefix_type, item_morph } => {
                let src_type = self.get_type().src_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone();
                let dst_type = self.get_type().dst_type.clone().apply_substitution(&|k| σ.get(k).cloned()).clone();

                eprintln!("length prefix type ={:?}", length_prefix_type);
                eprintln!("src_type ={:?}", src_type);
                eprintln!("dst_type = {:?}", dst_type);

                dict.add_varname("S".into());

                let γ_src = laddertypes::unify(
                    &dict.parse("<Seq~<LengthPrefix S> T>").expect("parse template"),
                    &src_type
                ).expect("cant get src item type");

                let γ_dst = laddertypes::unify(
                    &dict.parse("<Seq~<LengthPrefix S> T>").expect("parse template"),
                    &dst_type
                ).expect("cant get dst item type");

                let src_length_type = γ_src.get(&dict.get_typeid(&"S".into()).unwrap()).expect("cant get src-length type").clone();
                let dst_length_type = γ_src.get(&dict.get_typeid(&"S".into()).unwrap()).expect("cant get dst-length type").clone();

                let length_type = src_length_type;

                let src_item_type = γ_src.get(&dict.get_typeid(&"T".into()).unwrap()).expect("cant get src-item type").clone();
                let dst_item_type = γ_dst.get(&dict.get_typeid(&"T".into()).unwrap()).expect("cant get src-item type").clone();

                let length_c_type = get_c_repr_type(dict, length_type, true).expect("cant c-repr type for array length");
                let src_item_c_type = get_c_repr_type(dict, src_item_type, true).expect("cant c-repr type for src item");
                let dst_item_c_type = get_c_repr_type(dict, dst_item_type, true).expect("cant c-repr type for dst item");
                let src_c_type = get_c_repr_type(dict, src_type, true).expect("cant get c-repr type for src type");
                let dst_c_type = get_c_repr_type(dict, dst_type, true).expect("cant get c-repr type for dst type");

                let map_fn = format!("length_prefix_{}_array_map_{}_to_{}",
                    length_c_type, src_item_c_type, dst_item_c_type
                );

                let src_buf = if i%2 == 0 { "bufA" } else { "bufB" };
                let dst_buf = if i%2 == 0 { "bufB" } else { "bufA" };
                format!(r#"
    {{
            {} const * restrict src = (void*) {};
            {} * restrict dst = (void*) {};
            {} ( {}, src, dst );
    }}"#,
                    src_c_type, src_buf,
                    dst_c_type, dst_buf,
                    map_fn,
                    item_morph.instantiated_symbol_name(dict, σ),
                )
            }
            LdmcMorphism::ValueDelimMap { delim, item_morph } => {
                let src_c_type = get_c_repr_type(dict, item_morph.src_type.clone(), false).expect("cant get c-repr type for src type");
                let dst_c_type = get_c_repr_type(dict, item_morph.dst_type.clone(), false).expect("cant get c-repr type for dst type");

                let src_buf = if i%2 == 0 { "bufA" } else { "bufB" };
                let dst_buf = if i%2 == 0 { "bufB" } else { "bufA" };
                format!(r#"
    {{
            {} const * restrict src = (void*) {};
            {} * restrict dst = (void*) {};
            value_delim_array_map_8_to_64( {}, src, dst );
    }}"#,
                    src_c_type, src_buf,
                    dst_c_type, dst_buf,
                    item_morph.instantiated_symbol_name(dict, σ)
                )
            },

            LdmcMorphism::StructMap { src_struct, dst_struct, member_morphisms } => {
                let mut output = String::new();
                for member_morph in member_morphisms.iter() {
                    if let Some(m) = member_morph.item_morph.as_ref() {
                        //let src_c_type = get_c_repr_type(dict, m.src_type.clone(), false).expect("cant get c-repr type for field member");
                        //let dst_c_type = get_c_repr_type(dict, m.dst_type.clone(), false).expect("cant get c-repr type for field member");

                        output.push_str(&format!("    {} ( &src->{}, &dst->{} );\n",
                            m.instantiated_symbol_name(dict, σ),
                            member_morph.field_name,
                            member_morph.field_name
                        ));
                    } else {
                        let mut field_type = None;
                        for (field_name, ft) in src_struct.members.iter() {
                            if field_name == &member_morph.field_name {
                                field_type = Some(ft);
                            }
                        }

                        let field_type = field_type.expect("cant get field member type");
                        //if let Some(field_c_type) = get_c_repr_type(dict, field_type.clone(), false).expect("cat get c-repr type for field member");

                        match  get_type_size(dict, field_type.clone()) {
                            ObjectSize::Static(size) => {
                                output.push_str(&format!("    memcpy( &dst->{}, &src->{}, sizeof(dst->{}) );\n",
                                    member_morph.field_name, member_morph.field_name, member_morph.field_name
                                ));
                            }
                            _ => {
                                eprintln!("cant assign field of unknown size!");
                            }
                        }
                    }
                }
                output
            }
        }
    }
}
