use std::ops::Deref;

use laddertypes::{unparser::*, Morphism, MorphismInstance, TypeDict, TypeTerm};

use crate::morphism::LdmcPrimMorph;
use crate::viz::{unparse_type_to_svg, VisualizationPane};

pub struct Edge {
    src_id: String,
    dst_id: String,
    label: String,
    width: f32,
    height: f32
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
    extent: Extent,

    subnames: Vec<String>,
}

impl MorphinstVizPane {
    pub fn new( name: String, inst: MorphismInstance<LdmcPrimMorph>) -> Self {
        MorphinstVizPane { name, inst, svg: None, subnames: vec![ ], extent: Extent::empty() }
    }

    pub fn get_subnames(&self) -> Vec<String> {
        self.subnames.clone()
    }

    pub fn get_extent(&self) -> Extent {
        self.extent.clone()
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
        self.extent = layout.extent.clone();
        // add some padding
        self.extent.begin.0 -= 100.0;
        self.extent.begin.1 -= 100.0;
        self.extent.end.0 += 100.0;
        self.extent.end.1 += 100.0;

        svg.push_str(&format!(r##"
            <g id="mod-{}" class="draggable" transform="translate({}, {})">
                <rect x="{}" y="{}" width="{}" height="{}" class="module-bg-{}" />

                <!-- Module Label -->
                <text
                    class="module-label module-{}"
                    id="module-{}"
                    text-anchor="left"
                >
                {}
                </text>

                <!-- Nodes in module Group -->

                "##, self.name, pos.0, pos.1,
                self.extent.begin.0, self.extent.begin.1,
                self.extent.end.0 - self.extent.begin.0, self.extent.end.1 - self.extent.begin.1,
                self.name, self.name, self.name, self.display_name()));

        for n in nodes.iter() {
            svg.push_str(&format!(r##"<g id="{}" class="draggable type-node" transform="translate({},{})" width=200 height=100 >"##,
                n.id,
                n.pos.0,
                n.pos.1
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


        for e in edges.iter() {
            svg.push_str(&format!(r##"
                <line class="arrow arrow2" data-source="{}" data-target="{}" />

                <g class="edge-label" data-source="{}" data-target="{}">
                    <g class="draggable" transform="translate({},{})" >
                    {}
                    </g>
                </g>
            "##, e.src_id, e.dst_id, e.src_id, e.dst_id, 0., -e.height/2., e.label));
        }

    }

    pub fn build_svg(&mut self, dict: &mut impl TypeDict) {
        let mut svg = String::new();
        svg.push_str(&format!(r##"
            <svg class="pane {}" id="{}">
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
            "##, self.id(), self.id()));

        svg.push_str(r##"<g id="canvasGroup" transform="translate(400,200) scale(1)">"##);
        self.build_module_group(&mut svg, dict, (0.0, 0.0));

        svg.push_str(r##"</g>"##);
        svg.push_str(r##"</svg>"##);

        self.svg = Some(svg);
    }
}

#[derive(Clone)]
pub struct Extent {
    begin: (f32, f32),
    end: (f32, f32)
}

impl Extent {
    fn empty() -> Self {
        Extent {
            begin: (0.,0.),
            end: (0.,0.)
        }
    }
    fn max(e1: &Extent, e2: &Extent) -> Self {
        Extent {
            begin: (f32::min(e1.begin.0, e2.begin.0), f32::min(e1.begin.1, e2.begin.1)),
            end: (f32::max(e1.end.0, e2.end.0), f32::max(e1.end.1, e2.end.1))
        }
    }
    fn offset(&self, offset: (f32, f32)) -> Self {
        Extent {
            begin: (self.begin.0 + offset.0, self.begin.1 + offset.1),
            end: (self.end.0 + offset.0, self.end.1 + offset.1),
        }
    }
}

pub struct Layout {
    i: u32,
    pos: (f32, f32),
    nameprefix: String,

    extent: Extent
}

impl Layout {
    pub fn new(nameprefix: String) -> Self {
        Layout {
            i: 0,
            pos: (50.0, 400.0),
            nameprefix,
            extent: Extent::empty()
        }
    }

    pub fn add_type(&mut self,
        nodes: &mut Vec<Node>,
        ψ: TypeTerm, τ: TypeTerm)
    {
        nodes.push(Node {
            id: format!("type-{}-{}", self.nameprefix, self.i),
            pos: self.pos,
            ψ, τ
        });

        self.extent = Extent::max(&self.extent, &Extent { begin: (0., 0.), end: (600.0, 400.0) }.offset(self.pos));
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
                <text y="-80" class="halo" text-anchor="center">{}</text>
                <text y="0" class="morph-name" text-anchor="center" >{}</text>
                <text y="80" class="Γ" text-anchor="center">{}</text>
                "##, ψ_str, morphname, σ_str),
            width: 0.0,
            height: 0.,
        });

        self.i += 1;
        self.pos.0 += 850.0;
        self.pos.1 += if self.pos.1 < 0. { 400.0} else {-400.0};

        self.extent.begin.0 = f32::min( self.extent.begin.0, self.pos.0 );
        self.extent.begin.1 = f32::min( self.extent.begin.1, self.pos.1 );
        self.extent.end.0 = f32::max( self.extent.end.0, self.pos.0 );
        self.extent.end.1 = f32::max( self.extent.end.1, self.pos.1 );
        self.add_type(nodes, ψ, τ);
    }

    pub fn sub_layout(&self, pfx: String, yoff: f32) -> Self {
        Layout {
            i: 0,
            nameprefix: format!("{}-{}", self.nameprefix, pfx),
            pos: (
                self.pos.0 + 600.0,
                self.pos.1 + yoff
            ),
            extent: Extent::empty()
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
                let name = format!("{}-{}-SeqItem", self.nameprefix, self.i);

                let mut pane = MorphinstVizPane::new( name.clone(), item_morph.deref().clone() );
                pane.build_module_group(&mut map_group_svg, dict, (200.0, 200.0) );
                subnames.append(&mut pane.get_subnames());
                subnames.push(name);

                let height = pane.get_extent().end.1 - pane.get_extent().begin.1 + 200.0;
                map_group_svg.push_str(&format!(r##"
                        <path d="M0,0 C0,{} -50,{} 50,{}
                                M0,0 C0,{} -50,{} 50,{}"
                            fill="none" stroke-width="18"  transform="translate(0,{})"/>


                    "##,

                    -height/4.,
                    -height/2.,
                    -height/2.,

                    height/4.,
                    height/2.,
                    height/2.,

                    pane.get_extent().begin.1 + height/2. + 100.0
                ));

                map_group_svg.insert_str(0, &format!(r##"<g class="map-group" transform="translate({},{})">"##,
                    0,
                    0
                ));
                map_group_svg.push_str(r##"</g>"##);

                edges.push(Edge {
                    src_id: format!("type-{}-{}", &self.nameprefix, self.i),
                    dst_id: format!("type-{}-{}", &self.nameprefix, self.i+1),
                    label: map_group_svg,
                    width: pane.get_extent().end.0 - pane.get_extent().begin.0,
                    height: pane.get_extent().end.1 - pane.get_extent().begin.1
                });

                self.i += 1;

                self.extent = Extent::max(&self.extent, &pane.get_extent());
                self.pos.0 += 400.0;
                self.pos.1 += pane.get_extent().end.1 - pane.get_extent().begin.1 + 500.0;

                self.add_type(nodes, ψ.clone(), inst.get_type().dst_type);

                self.pos.0 += ( pane.get_extent().end.0 - pane.get_extent().begin.0 );
            },
            MorphismInstance::MapStruct { ψ, src_struct_repr, dst_struct_repr, member_morph } => {
                let mut map_group_svg = String::new();

                map_group_svg.push_str(&format!(r##"<g class="map-group" transform="translate({},{})">"##, self.pos.0, self.pos.1 ));

                let mut members_extent = Extent::empty();
                let mut local_pos = (0.,0.);
                for (i,m) in member_morph.iter().enumerate() {
                    let name = format!("{}-{}-{}", self.nameprefix, self.i, m.0);
                    let mut pane = MorphinstVizPane::new( name.clone(), m.1.clone() );

                    pane.build_module_group( &mut map_group_svg, dict, local_pos );
                    subnames.append(&mut pane.get_subnames());
                    subnames.push(name.clone());

                    members_extent = Extent::max(&members_extent, &pane.get_extent().offset(local_pos));
                    local_pos.1 += pane.get_extent().end.1 - pane.get_extent().begin.1;
                    local_pos.1 += 200.0; // padding
                }

                let height = members_extent.end.1 - members_extent.begin.1 + 100.0;
                map_group_svg.push_str(&format!(r##"
                        <path d="M0,-50 C0,{} -50,{} 50,{}
                                M0,-50 C0,0 -100,-25 -100,0
                                M0,50 C0,0 -100,25 -100,0
                                M0,50 C0,{} -50,{} 50,{}"
                            fill="none" stroke-width="18" transform="translate(0,{})"/>


                    "##,
                    -height/4.,
                    -height/2. -30.,
                    -height/2. -15.,

                    height/4.,
                    height/2. - 30.,
                    height/2. - 15.,

                    height/2.
                ));

                map_group_svg.push_str(r##"</g>"##);

                edges.push(Edge {
                    src_id: format!("type-{}-{}", &self.nameprefix, self.i),
                    dst_id: format!("type-{}-{}", &self.nameprefix, self.i+1),
                    label: map_group_svg,
                    width: members_extent.end.0 - members_extent.begin.0,
                    height: members_extent.end.1 - members_extent.begin.1
                });

                self.i += 1;
                self.extent = Extent::max(&self.extent, &members_extent.offset(self.pos));

                self.pos.0 += 400.;
                self.pos.1 += members_extent.end.1 - members_extent.begin.1 + 500.;

                self.add_type(nodes, ψ.clone(), inst.get_type().dst_type);

                self.pos.0 += ( members_extent.end.0 - members_extent.begin.0 );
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
