
use laddertypes::{morphism_path::ShortestPathProblem, morphism::{Morphism, MorphismType}, StructMember};
use crate::{c_gen_types::get_c_repr_type, struct_layout::StructLayout};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LdmcPrimMorph {
    pub symbol: String,
    pub type_args: Vec<(laddertypes::TypeID, String)>,
    pub ty: MorphismType,
    pub c_source: String
}

impl Morphism for LdmcPrimMorph {
    fn get_type(&self) -> MorphismType {
        self.ty.clone()
    }
}
