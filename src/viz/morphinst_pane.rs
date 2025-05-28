use std::ops::Deref;

use laddertypes::{unparser::*, Morphism, MorphismInstance, TypeDict, TypeTerm};

use crate::morphism::LdmcPrimMorph;
use crate::viz::{unparse_type_to_svg, VisualizationPane};

pub struct Edge {
    src_id: String,
    dst_id: String,
    label: String
}

pub struct Node {
    id: String,
    pos: (f32, f32),
    ψ: TypeTerm,
    τ: TypeTerm,
}

pub struct MorphinstVizPane {
    name: String,//todo: displayname + ID
    inst: MorphismInstance<LdmcPrimMorph>,
    svg: Option< String >,

    subnames: Vec<String>,
}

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
                <rect x="-200" y="-200" width="2000" height="600" class="module-bg-{}" />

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
                <line class="arrow arrow2" data-source="{}" data-target="{}" />

                <g class="edge-label" data-source="{}" data-target="{}">
                    {}
                </g>
            "##, e.src_id, e.dst_id, e.src_id, e.dst_id, e.label));
        }

        for n in nodes.iter() {
            svg.push_str(&format!(r##"<g id="{}" class="draggable type-node" transform="translate({},{})" width=200 height=100 >"##,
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
            <defs>
                <marker
                    id="arrowhead2"
                    markerWidth="10"
                    markerHeight="7"
                    refX="10"
                    refY="3.5"
                    orient="auto"
                    markerUnits="strokeWidth"
                >
                    <polygon points="0 0, 10 3.5, 0 7" fill="#555" />
                </marker>
            </defs>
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
            pos: (200.0, 0.0),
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
                self.pos.1 + if self.i % 2 == 0 { 200.0 } else { -200.0 }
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
                let mut map_group_svg = String::new();
                let name = format!("{}-SeqItem", self.nameprefix);
                map_group_svg.push_str(&format!(r##"<g class="map-group" transform="translate({},{})">"##, self.pos.0, self.pos.1 ));

{
                let height = 700.0;
                map_group_svg.push_str(&format!(r##"
                      <rect class="struct-bg" x="-800" y="{}" width="2000" height="{}" />
                      <path d="M0,0 C0,{} -50,{} 50,{}
                               M0,0 C0,{} -50,{} 50,{}"
                            fill="none" stroke-width="18" transform="translate(-800,0)"/>


                    "##,

                    -height/2.,
                    height,

                    -height/4.,
                    -height/2.,
                    -height/2.,

                    height/4.,
                    height/2.,
                    height/2.,
                ));
}


                    let mut pane = MorphinstVizPane::new( name.clone(), item_morph.deref().clone() );
                    pane.build_module_group(&mut map_group_svg, dict, (-500.0, 0.0) );
                    subnames.append(&mut pane.get_subnames());
                    subnames.push(name);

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
            MorphismInstance::MapStruct { ψ, src_struct_repr, dst_struct_repr, member_morph } => {
                let height = member_morph.len();
                let mut map_group_svg = String::new();

                map_group_svg.push_str(&format!(r##"<g class="map-group" transform="translate({},{})">"##, self.pos.0, self.pos.1 ));

{
                let height = height as f32 * 700.0;
                map_group_svg.push_str(&format!(r##"
                      <!-- <rect class="struct-bg" x="-800" y="{}" width="2000" height="{}" /> -->
                      <path d="M0,-50 C0,{} -50,{} 50,{}
                               M0,-50 C0,0 -100,-25 -100,0
                               M0,50 C0,0 -100,25 -100,0
                               M0,50 C0,{} -50,{} 50,{}"
                            fill="none" stroke-width="18" transform="translate(-800,0)"/>


                    "##,

                    -height/2. -30.,
                    height  +60.,

                    -height/4.,
                    -height/2. -30.,
                    -height/2. -15.,

                    height/4.,
                    height/2. - 30.,
                    height/2. - 15.,

                ));
}

                for (i,m) in member_morph.iter().enumerate() {
                    let name = format!("{}-{}", self.nameprefix, m.0);
                    let mut pane = MorphinstVizPane::new( name.clone(), m.1.clone() );
                    pane.build_module_group(&mut map_group_svg, dict, (-500.0, 300.+ (i as f32 - member_morph.len() as f32/2.0) * 700.0) );
                    subnames.append(&mut pane.get_subnames());
                    subnames.push(name.clone());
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
