
pub mod type_to_svg;
pub mod layout;
pub mod morphbase_pane;
pub mod morphinst_pane;
pub mod search_pane;
pub mod theme;
pub mod gen_html;

pub use type_to_svg::unparse_type_to_svg;
pub use layout::PaneLayout;
pub use morphbase_pane::MorphbaseVisualizationPane;
pub use morphinst_pane::MorphinstVizPane;
pub use search_pane::SearchPane;

use std::collections::HashMap;
use laddertypes::{unparser::*, ContextPtr, GraphSearch, Morphism, MorphismInstance, StructMember, TypeDict, TypeID, TypeTerm};

use crate::morphism::LdmcPrimMorph;

pub struct Visualization {
    pub modules: Vec< String >,
    pub panes: Vec< Box<dyn VisualizationPane> >
}

pub trait VisualizationPane {
    fn id(&self) -> String;
    fn display_name(&self) -> String;
    fn svg(&self) -> String;
}

impl Visualization {
    pub fn new() -> Visualization {
        Visualization {
            modules: Vec::new(),
            panes: Vec::new(),
        }
    }

    pub fn add_module(&mut self, modname: String) {
        self.modules.push(modname);
    }

    pub fn add_pane(&mut self, pane: impl VisualizationPane + 'static) {
        self.panes.push(Box::new(pane));
    }

    pub fn add_morph_inst(&mut self, name: String, morph: MorphismInstance<LdmcPrimMorph>, dict: &mut impl TypeDict) {
        let mut morph_pane = MorphinstVizPane::new(name, morph);
        morph_pane.build_svg(dict);
        self.modules.append( &mut morph_pane.get_subnames() );
        self.add_pane( morph_pane );
    }

    pub fn add_search_graph(&mut self, ctx: ContextPtr, name: String, graph: &GraphSearch<LdmcPrimMorph>) {
        let mut search_pane = SearchPane::new(ctx, name);
        search_pane.build_svg(graph);
        self.modules.append( &mut search_pane.get_subnames() );
        self.add_pane( search_pane );
    }
}
