use std::collections::HashMap;
use std::f32::consts::TAU;
use std::ops::Deref;

use laddertypes::search_node::SearchNodeExt;
use laddertypes::{unparser::*, AddressingMode, Context, ContextPtr, EnumVariant, GraphSearch, HashMapSubst, LayeredContext, Morphism, MorphismInstance, StructMember, TypeDict, TypeTerm};

use crate::morphism::LdmcPrimMorph;
use crate::viz::{type_to_svg, unparse_type_to_svg, VisualizationPane};

pub struct Edge {
    src_id: String,
    dst_id: String,
    label: String,
    width: f32,
    height: f32,
    anim_frame: u64,
}

pub struct Node {
    id_str: String,
    pos: (f32, f32),
    ctx: ContextPtr,
    ψ: TypeTerm,
    τ: TypeTerm,

    anim_frame: u64,
}

pub struct SearchPane {
    ctx: ContextPtr,
    name: String,//todo: displayname + ID
    svg: Option< String >,
    extent: Extent,

    subnames: Vec<String>,
}

impl SearchPane {
    pub fn new( ctx: ContextPtr, name: String ) -> Self {
        SearchPane { name, ctx, svg: None, subnames: vec![ ], extent: Extent::empty() }
    }

    pub fn get_subnames(&self) -> Vec<String> {
        self.subnames.clone()
    }

    pub fn get_extent(&self) -> Extent {
        self.extent.clone()
    }

    pub fn build_module_group(&mut self,
        svg: &mut String,
        pos: (f32, f32),
        graph_search: &GraphSearch<LdmcPrimMorph>,
        frame_count: &mut u64
    ) {
        let mut layout = Layout::new(self.name.clone());
        let mut nodes = Vec::new();
        let mut edges :Vec<Edge> = Vec::new();

        self.subnames.push(format!("module-{}",self.name.clone()));
        layout.add_graph_search(&mut nodes, &mut edges, &mut self.subnames, graph_search, frame_count);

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
            svg.push_str(&format!(r##"<g id="{}" class="anim-frame draggable type-node" data-anim-frame="{}" transform="translate({},{})" width=200 height=100 >"##,
                n.id_str,
                n.anim_frame,
                n.pos.0,
                n.pos.1
            ));

            svg.push_str(&format!(r##"<rect class="node-box module-{}" x="0" y="0" width=800 height=200 />"##, self.name));
            svg.push_str(r##"<text x="50" y="80">"##);
            svg.push_str(&unparse_type_to_svg(&mut n.ctx.clone(), &n.ψ.clone().apply_subst(&n.ctx).clone()));
            svg.push_str(r##"</text>"##);

            svg.push_str(r##"<text x="50" y="150">"##);
            if !n.ψ.is_empty() {
                svg.push_str(r##"<tspan class="infix">~</tspan>"##);
            }
            svg.push_str(&unparse_type_to_svg(&mut n.ctx.clone(), &n.τ.clone().apply_subst(&n.ctx).clone()));

            svg.push_str(r##"</text>"##);
            svg.push_str(r##"</g>"##);
        }

        svg.push_str(r##"</g>"##);


        for e in edges.iter() {
            svg.push_str(&format!(r##"
                <line class="arrow anim-frame arrow3" data-anim-frame="{}" data-source="{}" data-target="{}" />
                <g class="anim-frame edge-label" data-anim-frame="{}" data-source="{}" data-target="{}">
                    <g class="draggable" transform="translate({},{})" >
                    {}
                    </g>
                </g>
            "##, e.anim_frame, e.src_id, e.dst_id, e.anim_frame, e.src_id, e.dst_id, 0.0, -e.height/2., e.label));
        }

    }

    pub fn build_svg(&mut self, graph_search: &GraphSearch<LdmcPrimMorph>) {
        let mut svg = String::new();
        svg.push_str(&format!(r##"
            <div class="pane {}">

            <svg id="{}">
            <defs>
                <marker
                    id="arrowhead3"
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

        svg.push_str(r##"<g id="canvasGroup" transform="translate(0,0) scale(1)">"##);
        let mut frame_count = 0;
        self.build_module_group(&mut svg, (0.0, 0.0), graph_search, &mut frame_count);
        svg.push_str(r##"</g></svg>"##);

        svg.push_str(&format!(
           r##"
           <div style="position: absolute; top: 10px; right: 25px; padding: 25px; background: #333;">
               <div style="display:inline;">
                   <!-- Button to start/pause playback -->
                   <button id="{}-play-pause-button">⏵</button>
                   <!-- Slider to select the current frame -->
                   <div class="slidecontainer">
                    <input type="range" min="1" max="{}" value="1" class="slider" id="{}-frame-slider">
                   </div>
               </div>
           </div>
           "##,
           self.id(), frame_count, self.id()
        ));

        svg.push_str(r##"</div>"##);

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

pub struct LayoutNodeProperties {
    pos: (f32, f32),
    angle: f32,
    next_child_angle: f32
}

pub struct Layout {
    i: u32,
    positions: HashMap<u64, LayoutNodeProperties>,
    nameprefix: String,

    extent: Extent
}

impl Layout {
    pub fn new(nameprefix: String) -> Self {
        Layout {
            i: 0,
            positions: HashMap::new(),
            nameprefix,
            extent: Extent::empty()
        }
    }

    pub fn add_type(
        &mut self,
        nodes: &mut Vec<Node>,
        ctx: &ContextPtr,
        ψ: TypeTerm,
        mut τ: TypeTerm,
        id_str: String,
        pos: (f32, f32),
        anim_frame: u64,
    )
    {
        τ.apply_subst(ctx);
        nodes.push(Node {
            id_str,
            pos,
            ctx: ctx.clone(),
            ψ, τ,
            anim_frame
        });

        self.extent = Extent::max(&self.extent, &Extent { begin: (0., 0.), end: (600.0, 400.0) }.offset(pos));
    }

    pub fn sub_layout(&self, pfx: String, yoff: f32) -> Self {
        Layout {
            i: 0,
            nameprefix: format!("{}-{}", self.nameprefix, pfx),
            positions: HashMap::new(),
            extent: Extent::empty()
        }
    }

    pub fn add_graph_search(
        &mut self,
        nodes: &mut Vec<Node>,
        edges: &mut Vec<Edge>,
        subnames: &mut Vec<String>,
        search: &GraphSearch<LdmcPrimMorph>,

        fc: &mut u64
    ) -> ContextPtr {
        let mut angle = 0.0;
        for node in search.hist_creat.iter() {
            let frame_count = *fc;
            *fc += 1;

            let n = node.read().unwrap();

            let mut path_len = 0;
            {
                let mut cur_node = Some(node.clone());
                while let Some(n) = cur_node.clone() {
                    cur_node = n.read().unwrap().pred.clone();
                    path_len += 1;
                }
            }

            let pos =
                if let Some(parent) = n.pred.as_ref() {
                    let parent = parent.read().unwrap();
                    let parent_prop = self.positions.get_mut( &parent.id ).unwrap();
                    let angle = parent_prop.next_child_angle;
                    parent_prop.next_child_angle +=
                        0.35 *(1.5 / (path_len as f32)) * TAU;

                    let dist = (800.0 + 2000.0* (2.0/(1.0+2.0*path_len as f32))) + 600.0*f32::sin(angle/5.0);
                    (
                        parent_prop.pos.0 + dist*f32::cos(angle),
                        parent_prop.pos.1 + dist*f32::sin(angle),
                    )
                } else {
                    (0.0, 0.0)
                };

            self.extent.begin.0 = f32::min( self.extent.begin.0, pos.0 );
            self.extent.begin.1 = f32::min( self.extent.begin.1, pos.1 );
            self.extent.end.0 = f32::max( self.extent.end.0, pos.0 );
            self.extent.end.1 = f32::max( self.extent.end.1, pos.1 );

            self.positions.insert( n.id, LayoutNodeProperties { pos, angle, next_child_angle:angle } );

            let mut σ_str = "σ = {".to_string();

            for (v,t) in n.ctx.0.read().unwrap().σ.iter() {
                σ_str.push_str(&format!("{} -> {}",
                    n.ctx.get_varname(*v).unwrap_or("??".into()),
                    unparse_type_to_svg(&mut n.ctx.clone(), &t)));
            }

            σ_str.push_str("}");

            let ψ_str =
                if n.ψ.is_empty() {
                    "ψ = ε".into()
                } else {
                    let mut ψ = n.ψ.clone();
                    ψ.apply_subst(&n.ctx);
                    format!("ψ = {}", unparse_type_to_svg(&mut n.ctx.clone(), &ψ))
                };

            let node_id = format!("{}-{}", self.nameprefix, n.id);

            match &n.step {
                laddertypes::search_node::Step::Id { τ:_ } |
                laddertypes::search_node::Step::Prim { σs:_, m:_ } => {
                    self.add_type(
                        nodes,
                        &n.ctx,
                        n.ψ.clone(),
                        node.read().unwrap().ty.dst_type.clone(),
                        node_id.clone(),
                        pos,
                        frame_count,
                    );
                },
                laddertypes::search_node::Step::MapSeq { seq_repr, item } => {
                    self.add_type(
                        nodes,
                        &n.ctx,
                        n.ψ.clone(),
                        TypeTerm::Seq { seq_repr: seq_repr.clone(), item: Box::new(item.goal.dst_type.clone()) },
                        node_id.clone(),
                        pos,
                        frame_count
                    );
                },
                laddertypes::search_node::Step::MapStruct { struct_repr, members } => {
                    self.add_type(
                        nodes,
                        &n.ctx,
                        n.ψ.clone(),
                        TypeTerm::Struct {
                            struct_repr: struct_repr.clone(),
                            members: members.iter().map(|(symbol,search)|
                                StructMember{ symbol:symbol.clone(), ty: search.goal.dst_type.clone() }
                            ).collect()
                        },
                        node_id.clone(),
                        pos,
                        frame_count
                    );
                },
                laddertypes::search_node::Step::MapEnum { enum_repr, variants } => {
                    self.add_type(
                        nodes,
                        &n.ctx,
                        n.ψ.clone(),
                        TypeTerm::Enum {
                            enum_repr: enum_repr.clone(),
                            variants: variants.iter().map(|(symbol,search)|
                                EnumVariant{ symbol:symbol.clone(), ty: search.goal.dst_type.clone() }
                            ).collect()
                        },
                        node_id.clone(),
                        pos,
                        frame_count,
                    );
                },
            }

            if let Some(parent) = n.pred.as_ref() {

                let label = match &n.step {
                    laddertypes::search_node::Step::Id { τ } => "<text>Id</text>".into(),
                    laddertypes::search_node::Step::Prim { σs, m } => {
                        format!(r##"
                            <text y="-80" class="halo" text-anchor="center">{}</text>
                            <text y="0" class="morph-name" text-anchor="center" >{}</text>
                            <text y="80" class="Γ" text-anchor="center">{}</text>
                            <text y="200" class="cost-stat" text-anchor="center">
                                <tspan>weight: </tspan><tspan>+{}</tspan>(<tspan class="weight">{}</tspan>)
                            </text>
                            <text y="240" class="cost-stat" text-anchor="center">
                                <tspan>est. remain: </tspan><tspan class="weight">{}</tspan>
                            </text>
                            "##, ψ_str, m.symbol, σ_str, node.get_weight_step(), node.get_weight(), n.est_remain)
                    },
                    laddertypes::search_node::Step::MapSeq { seq_repr, item } => {
                        let label = format!("{}-MapSeq-{}-{}", self.nameprefix, parent.read().unwrap().id, n.id);
                        let mut map_pane = SearchPane::new(n.ctx.clone(), label.clone());
                        let mut svg = String::new();
                        subnames.push(label);
                        map_pane.build_module_group(&mut svg, (0.0, 0.0), item, fc);
                        subnames.append(&mut map_pane.get_subnames());
                        self.extent = Extent::max(&self.extent, &map_pane.get_extent().offset(pos));
                        svg
                    },
                    laddertypes::search_node::Step::MapStruct { struct_repr, members } => {
                        let mut svg = String::new();
                        let mut members_extent = Extent::empty();
                        let mut local_pos = (0.,0.);
                        for (symbol, search) in members.iter() {
                            let label = format!("{}-MapStruct-{}-{}-{}", self.nameprefix, symbol, parent.read().unwrap().id, n.id);
                            let mut member_pane = SearchPane::new(n.ctx.clone(), label.clone());
                            subnames.push(label);
                            member_pane.build_module_group(&mut svg, local_pos, search, fc);
                            subnames.append(&mut member_pane.get_subnames());

                            members_extent = Extent::max(&members_extent, &member_pane.get_extent().offset(local_pos));
                            local_pos.1 += member_pane.get_extent().end.1 - member_pane.get_extent().begin.1;
                            local_pos.1 += 200.0; // padding
                        }
                        self.extent = Extent::max(&self.extent, &members_extent.offset(pos));
                        svg
                    },
                    laddertypes::search_node::Step::MapEnum { enum_repr, variants } => {
                        let mut svg = String::new();
                        let mut variants_extent = Extent::empty();
                        let mut local_pos = (0.,0.);
                        for (symbol, search) in variants.iter() {
                            let label = format!("{}-MapEnum-{}-{}-{}", self.nameprefix, symbol, parent.read().unwrap().id, n.id);
                            let mut variant_pane = SearchPane::new(n.ctx.clone(), label.clone());
                            subnames.push(label);
                            variant_pane.build_module_group(&mut svg, local_pos, search, fc);
                            subnames.append(&mut variant_pane.get_subnames());

                            variants_extent = Extent::max(&variants_extent, &variant_pane.get_extent().offset(local_pos));
                            local_pos.1 += variant_pane.get_extent().end.1 - variant_pane.get_extent().begin.1;
                            local_pos.1 += 200.0; // padding
                        }
                        self.extent = Extent::max(&self.extent, &variants_extent.offset(pos));
                        svg
                    }
                };

                edges.push(Edge {
                    src_id: format!("{}-{}", self.nameprefix, parent.read().unwrap().id),
                    dst_id: node_id,
                    label,
                    width: 0.0,
                    height: 0.,
                    anim_frame: frame_count,
                });
            }
        }

        Context::new()
    }
}


impl VisualizationPane for SearchPane {
    fn id(&self) -> String {
        format!("search-{}", self.name.clone())
    }

    fn display_name(&self) -> String {
        self.name.clone()
    }

    fn svg(&self) -> String {
        self.svg.clone().unwrap_or(String::new())
    }
}
