
use {
    laddertypes::{
        context::{ContextPtr},
        morphism::{Morphism, MorphismType},
    }
};

#[derive(Clone, Debug)]
pub struct LdmcPrimMorph {
    pub symbol: String,
    pub ty: MorphismType,
    pub c_source: String
}

impl PartialEq for LdmcPrimMorph {
    fn eq(&self, other: &Self) -> bool {
        self.symbol == other.symbol
    }
}

impl Morphism for LdmcPrimMorph {
    fn get_type(&self) -> MorphismType {
        self.ty.clone()
    }

    fn get_name(&self) -> String {
        self.symbol.clone()
    }
}
