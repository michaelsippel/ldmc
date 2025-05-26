use laddertypes::{unparser::*, Morphism, MorphismInstance, TypeDict, TypeTerm};

use crate::morphism::LdmcPrimMorph;
use crate::viz::{unparse_type_to_svg, VisualizationPane};



struct Node {
    id: String,
    pos: (f32, f32),
    ψ: TypeTerm,
    τ: TypeTerm,
}

pub struct MorphinstVizPane {
    name: String,
    inst: MorphismInstance<LdmcPrimMorph>,
    svg: Option< String >,
}

impl MorphinstVizPane {
    pub fn new( name: String, inst: MorphismInstance<LdmcPrimMorph>) -> Self {
        MorphinstVizPane { name, inst, svg: None }
    }

    pub fn build_svg(&mut self, dict: &mut impl TypeDict) {
        let mut layout = Layout { i: 0 };

        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        layout.add_type(&mut nodes, TypeTerm::unit(), self.inst.get_type().src_type);
        layout.add_morph_inst(&mut nodes, &mut edges, &self.inst, dict);

        let mut svg = String::new();
        svg.push_str(&format!(r##"
            <svg id="{}">
                <defs>
                    <marker
                        id="arrowhead"
                        markerWidth="10"
                        markerHeight="7"
                        refX="10"
                        refY="3.5"
                        orient="auto"
                        markerUnits="strokeWidth"
                    >
                        <polygon points="0 0, 10 3.5, 0 7" fill="#555" />
                    </marker>
                    <defs>
                        <filter id="blur">
                            <feGaussianBlur stdDeviation="50" />
                        </filter>
                    </defs>
                </defs>

            "##, self.id()));

        svg.push_str(r##"<g id="canvasGroup" transform="translate(400,200) scale(1)">"##);

        svg.push_str(&format!(r##"
            <g id="mod-{}" class="draggable" transform="translate({}, {})">
                <circle r="300" class="module-bg-{}" filter="url(#blur)" />

                <!-- Module Label -->
                <text
                    class="module-label module-{}"
                    id="module-{}"
                    text-anchor="middle"
                >
                {}
                </text>

                <!-- Nodes in module Group -->

                "##, self.name, 0, 0, self.name, self.name, self.name, self.display_name()));

        for n in nodes.iter() {

            svg.push_str(&format!(r##"<g id="{}" class="draggable type-node" transform="translate({},{})" width=200 height=100 fill=#111>"##,
                n.id, n.pos.0 - layout.i as f32*600.0 / 2.0, n.pos.1 + 20.0
            ));

            svg.push_str(r##"<rect x="0" y="0" width=400 height=200 stroke=#111 />"##);
            svg.push_str(r##"<text x="50" y="80">"##);
            svg.push_str(&unparse_type_to_svg(dict, &n.ψ));
            svg.push_str(r##"</text>"##);

            svg.push_str(r##"<text x="50" y="150">"##);
            if !n.ψ.is_empty() {
                svg.push_str(r##"<tspan class="infix">~</tspan>"##);
            }
            svg.push_str(&unparse_type_to_svg(dict, &n.τ));

            svg.push_str(r##"</text>"##);
            svg.push_str(r##"</g>"##);
        }
        svg.push_str(r##"</g>"##);

        for (src_id,dst_id) in edges.iter() {
            let text = format!("TODO");

            svg.push_str(&format!(r##"
                <line class="arrow" data-source="{}" data-target="{}" />

                <text class="edge-label" data-source="{}" data-target="{}">
                  {}
                </text>
            "##, src_id, dst_id, src_id, dst_id, text));
        }

        svg.push_str(r##"</g>"##);

        svg.push_str(r##"</svg>"##);

        self.svg = Some(svg);
    }
}

pub struct Layout {
    i: u32,
}

impl Layout {
    pub fn add_type(&self,
        nodes: &mut Vec<Node>,
        ψ: TypeTerm, τ: TypeTerm) {
        nodes.push(Node {
            id: format!("type-{}", self.i),
            pos: (self.i as f32 * 600.0, 0.0),
            ψ, τ
        });
    }

    pub fn add_chained_type(
        &mut self,
        nodes: &mut Vec<Node>,
        edges: &mut Vec<(String, String)>,
        ψ: TypeTerm, τ: TypeTerm
    ) {
        edges.push((
            format!("type-{}", self.i),
            format!("type-{}", self.i+1)
        ));
        self.i += 1;
        self.add_type(nodes, ψ, τ);
    }

    pub fn add_morph_inst(&mut self, nodes: &mut Vec<Node>, edges: &mut Vec<(String,String)>, inst: &MorphismInstance<LdmcPrimMorph>, dict: &mut impl TypeDict) {
        match inst {
            MorphismInstance::Id { ψ } => {

            }
            MorphismInstance::Primitive { ψ, σ, morph } => {
                self.add_chained_type(nodes, edges, ψ.clone(), morph.get_type().dst_type);
            },
            MorphismInstance::Chain { path } => {
                for m in path.iter() {
                    self.add_morph_inst(nodes, edges, m, dict);
                }
            },
            MorphismInstance::MapSeq { ψ, seq_repr, item_morph } => {
                todo!()
            },
            MorphismInstance::MapStruct { ψ, src_struct_repr, dst_struct_repr, member_morph } => {
                todo!()
            },
            MorphismInstance::MapEnum { ψ, enum_repr, variant_morph } => {
                todo!()
            },
        }
    }
}


impl VisualizationPane for MorphinstVizPane {
    fn id(&self) -> String {
        format!("morph-{}", self.name.clone())
    }

    fn display_name(&self) -> String {
        self.name.clone()
    }

    fn svg(&self) -> String {
        self.svg.clone().unwrap_or(String::new())
    }
}
