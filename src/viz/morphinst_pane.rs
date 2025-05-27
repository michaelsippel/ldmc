use laddertypes::{unparser::*, Morphism, MorphismInstance, TypeDict, TypeTerm};

use crate::morphism::LdmcPrimMorph;
use crate::viz::{unparse_type_to_svg, VisualizationPane};

enum EdgeLabel {
    Prim{
        morphname: String
    },
    Complex{
        name: String,
        opening: String,
        svgtext: String,
    }
}

struct Edge {
    src_id: String,
    dst_id: String,
    label: String
}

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

    subnames: Vec<String>,
}
/*
impl EdgeLabel {
    fn svgtext(&self) -> String {
        match self {
            EdgeLabel::Prim { morphname } => morphname.clone(),
            EdgeLabel::Complex { name, opening, nodes } => {
                let mut svg = String::new();

                svg.push_str(r##"<g class="" >"##);

                svg.push_str(r##"</g>"##);

                svg
            },
        }
    }
}
*/
impl MorphinstVizPane {
    pub fn new( name: String, inst: MorphismInstance<LdmcPrimMorph>) -> Self {
        MorphinstVizPane { name, inst, svg: None, subnames: vec![ ] }
    }

    pub fn get_subnames(&self) -> Vec<String> {
        self.subnames.clone()
    }

    pub fn build_module_group(&mut self,
        svg: &mut String,
        dict: &mut impl TypeDict,
        pos: (f32, f32)
    ) {
        let mut layout = Layout::new(self.name.clone());
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        layout.add_type(&mut nodes, TypeTerm::unit(), self.inst.get_type().src_type);
        layout.add_morph_inst(&mut nodes, &mut edges, &self.inst, dict, &mut self.subnames);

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

                "##, self.name, pos.0, pos.1, self.name, self.name, self.name, self.display_name()));

        for e in edges.iter() {
            svg.push_str(&format!(r##"
                <line class="arrow" data-source="{}" data-target="{}" />

                <g class="edge-label" data-source="{}" data-target="{}">
                    {}
                </g>
            "##, e.src_id, e.dst_id, e.src_id, e.dst_id, e.label));
        }

        for n in nodes.iter() {
            svg.push_str(&format!(r##"<g id="{}" class="draggable type-node" transform="translate({},{})" width=200 height=100 fill=#111>"##,
                n.id, n.pos.0 - layout.i as f32*600.0 / 2.0, n.pos.1 + 20.0
            ));

            svg.push_str(&format!(r##"<rect class="node-box module-{}" x="0" y="0" width=800 height=200 />"##, self.name));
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
    }

    pub fn build_svg(&mut self, dict: &mut impl TypeDict) {
        let mut svg = String::new();
        svg.push_str(&format!(r##"
            <svg id="{}">
            "##, self.id()));

        svg.push_str(r##"<g id="canvasGroup" transform="translate(400,200) scale(1)">"##);
        self.build_module_group(&mut svg, dict, (0.0, 0.0));

        svg.push_str(r##"</g>"##);
        svg.push_str(r##"</svg>"##);

        self.svg = Some(svg);
    }
}

pub struct Layout {
    i: u32,
    pos: (f32, f32),
    nameprefix: String
}

impl Layout {
    pub fn new(nameprefix: String) -> Self {
        Layout {
            i: 0,
            pos: (200.0, 400.0),
            nameprefix
        }
    }

    pub fn add_type(&self,
        nodes: &mut Vec<Node>,
        ψ: TypeTerm, τ: TypeTerm) {
        nodes.push(Node {
            id: format!("type-{}-{}", self.nameprefix, self.i),
            pos: (
                self.pos.0,
                self.pos.1 + if self.i % 2 == 0 { -200.0 } else { 200.0 }
            ),
            ψ, τ
        });
    }

    pub fn add_chained_type(
        &mut self,
        nodes: &mut Vec<Node>,
        edges: &mut Vec<Edge>,
        ψ: TypeTerm, τ: TypeTerm,
        morphname: String,
    ) {
        edges.push(Edge {
            src_id: format!("type-{}-{}", &self.nameprefix, self.i),
            dst_id: format!("type-{}-{}", &self.nameprefix, self.i+1),
            label:  format!(r##"
                <text class="morph-name">{}</text>
                "##, morphname)
        });
        self.i += 1;
        self.pos.0 += 800.0;
        self.add_type(nodes, ψ, τ);
    }

    pub fn sub_layout(&self, pfx: String, yoff: f32) -> Self {
        Layout {
            i: 0,
            nameprefix: format!("{}-{}", self.nameprefix, pfx),
            pos: (
                self.pos.0 + 600.0,
                self.pos.1 + yoff
            )
        }
    }

    pub fn add_morph_inst(
        &mut self,
        nodes: &mut Vec<Node>,
        edges: &mut Vec<Edge>,
        inst: &MorphismInstance<LdmcPrimMorph>,
        dict: &mut impl TypeDict,

        subnames: &mut Vec<String>,
    ) {
        match inst {
            MorphismInstance::Id { ψ } => {

            }
            MorphismInstance::Primitive { ψ, σ, morph } => {
                subnames.push( morph.symbol.clone() );
                self.add_chained_type(nodes, edges, ψ.clone(), morph.get_type().dst_type, morph.symbol.clone());
            },
            MorphismInstance::Chain { path } => {
                for m in path.iter() {
                    self.add_morph_inst(nodes, edges, m, dict, subnames);
                }
            },
            MorphismInstance::MapSeq { ψ, seq_repr, item_morph } => {
                todo!()
            },
            MorphismInstance::MapStruct { ψ, src_struct_repr, dst_struct_repr, member_morph } => {
                let height = member_morph.len();
                let mut map_group_svg = String::new();

                map_group_svg.push_str(&format!(r##"<g class="draggable map-group" transform="translate({},{})">"##, self.pos.0, self.pos.1 ));

                for (i,m) in member_morph.iter().enumerate() {
                    let mut pane = MorphinstVizPane::new( m.0.clone(), m.1.clone() );
                    pane.build_module_group(&mut map_group_svg, dict, (-1000.0, i as f32 * 800.0) );
                    subnames.append(&mut pane.get_subnames());
                    subnames.push(m.0.clone());
                }
                map_group_svg.push_str(r##"</g>"##);

                edges.push(Edge {
                    src_id: format!("type-{}-{}", &self.nameprefix, self.i),
                    dst_id: format!("type-{}-{}", &self.nameprefix, self.i+1),
                    label: map_group_svg
                });

                self.i += 1;
                self.pos.0 += 3000.0;
                self.add_type(nodes, ψ.clone(), inst.get_type().dst_type);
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
