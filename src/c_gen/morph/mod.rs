pub mod target_morph;

use {
    crate::{
        c_gen::types::{
            get_c_repr_arg_type,
            get_c_repr_definition,
            get_c_repr_type
        },
        morphism::LdmcPrimMorph
    },
    laddertypes::{unparser::UnparseLadderType, ContextPtr, HashMapSubst, Morphism, Substitution, TypeDict},
};

impl LdmcPrimMorph {
    pub fn instantiated_symbol_name(&self, Γ: &ContextPtr, σs: &HashMapSubst) -> String {
        let mut s = self.symbol.clone();
        for (i,entry) in self.Γ.0.read().unwrap().γ.iter().enumerate() {
            if let Some(mut t) = σs.get(&(i as u64)).cloned() {
                t.apply_subst(Γ);
                let val_str = get_c_repr_type(&Γ, &t);
                s.push_str(&format!("_{}_{}", entry.symbol, val_str));
            }
        }
        s
    }

    pub fn expected_c_type_signature(&self, Γ: &ContextPtr, σs: &HashMapSubst) -> String {
        let ty = self.get_type().apply_subst(σs).apply_subst(Γ);
        format!("int {} ({} const * restrict src, {} * restrict dst);",
            self.instantiated_symbol_name(Γ, σs),
            get_c_repr_definition(Γ.clone(), ty.src_type, true).expect("cant get c-repr type for src type"),
            get_c_repr_definition(Γ.clone(), ty.dst_type, true).expect("cant get c-repr type for dst type"))
    }

    pub fn generate_instantiation(&mut self, Γ: &ContextPtr, σs: &HashMapSubst) -> Option<String> {
        let mut s = String::new();
        let symbol = self.instantiated_symbol_name(Γ, σs);

        eprintln!("generate instantiation:");
        let ty = self.ty.clone().apply_subst(Γ);
        eprintln!("full type: {}   ---->    {}", ty.src_type.pretty(&mut Γ.clone(), 0),  ty.dst_type.pretty(&mut Γ.clone(),0));
        //let ty = ty.strip_common_rungs();
        //eprintln!("stripped type:  {}   ---->    {}", ty.src_type.pretty(&mut Γ.clone(), 0),  ty.dst_type.pretty(&mut Γ.clone(),0));

        let src_c_symbol = get_c_repr_arg_type(Γ.clone(), &ty.src_type);
        let dst_c_symbol = get_c_repr_arg_type(Γ.clone(), &ty.dst_type);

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
