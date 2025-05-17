
pub mod gen_html;

use std::collections::HashMap;

use laddertypes::{unparser::*, Morphism, StructMember, TypeDict, TypeID, TypeTerm};

use crate::morphism::LdmcPrimMorph;

pub struct VizNode {
    pub module: String,
    pub morph: LdmcPrimMorph
}

pub struct ModulePos {
    pub x: f64,
    pub y: f64,
    pub max_morphisms: u32,
    pub next_pos_count: u32,
}

pub struct Visualization {
    pub nodes: Vec< VizNode >,
    pub modules: HashMap< String, ModulePos >,
}

pub fn unparse_type_to_svg(
    dict: &mut impl TypeDict,
    t: &TypeTerm
) -> String {
    match t {
        TypeTerm::Char(c) => {
            format!(r##"
                <tspan class="value">&apos;{}&apos;</tspan>
            "##, c)
        }
        TypeTerm::Num(n) => {
            format!(r##"
                <tspan class="value">{}</tspan>
            "##, n)
        }
        TypeTerm::TypeID(TypeID::Fun(fun_id)) => {
            format!(r##"
                <tspan class="type">{}</tspan>
            "##, dict.get_typename(&TypeID::Fun(*fun_id)).unwrap())
        }
        TypeTerm::TypeID(TypeID::Var(var_id)) => {
            format!(r##"
                <tspan class="typevar">{}</tspan>
            "##, dict.get_typename(&TypeID::Var(*var_id)).unwrap())
        }
        TypeTerm::Spec(args) => {
            let mut s = String::new();

            s.push_str(&r##"<tspan class="bracket">⟨</tspan>"##);

            for a in args.iter() {
                s.push_str(&unparse_type_to_svg(dict, a));
                s.push_str(" ");
            }

            s.push_str(&r##"<tspan class="bracket">⟩</tspan>"##);

            s
        }
        TypeTerm::Func(args) => {
            let mut s = String::new();

            for (i,a) in args.iter().enumerate() {
                s.push_str(&unparse_type_to_svg(dict, a));

                if i+1 != args.len() {
                    s.push_str(&r##"<tspan class="arrow">⟶</tspan>"##);
                }
            }

            s
        }
        TypeTerm::Seq { seq_repr, items } => {
            let mut s = String::new();
            s.push_str(&r##"<tspan class="bracket">[</tspan>"##);

            if let Some(r) = seq_repr {
                s.push_str(&r##"<tspan class="infix">~</tspan>"##);
                s.push_str(&unparse_type_to_svg(dict, r));
            }

            for a in items.iter() {
                s.push_str(&unparse_type_to_svg(dict, a));
            }

            s.push_str(&r##"<tspan class="bracket">]</tspan>"##);
            s
        }
        TypeTerm::Struct { struct_repr, members } => {
            let mut s = String::new();
            s.push_str(&r##"<tspan class="bracket">{</tspan>"##);

            if let Some(r) = struct_repr {
                s.push_str(&r##"<tspan class="infix">~</tspan>"##);
                s.push_str(&unparse_type_to_svg(dict, r));
            }

            for m in members.iter() {
                s.push_str(&format!(r##"
                        <tspan class="typevar">{}</tspan>
                        <tspan class="infix">:</tspan>
                        {}
                        <tspan class="">;</tspan>
                    "##,
                    m.symbol,
                    unparse_type_to_svg(dict, &m.ty)
                ));
            }

            s.push_str(&r##"<tspan class="bracket">}</tspan>"##);
            s
        }

        TypeTerm::Ladder(rungs) => {
            let mut s = String::new();

            for (i,a) in rungs.iter().enumerate() {
                s.push_str(&unparse_type_to_svg(dict, a));

                if i+1 != rungs.len() {
                    s.push_str(&r##"<tspan class="infix">~</tspan>"##);
                }
            }

            s
        }
        _ => { "".into() }
    }
}

impl Visualization {
    pub fn get_edges(&self) -> Vec<(String, String, String)> {
        let mut edges = vec![
            ("morph_energy_as_joule_to_wh".into(), "morph_energy_as_wh_to_joule".into(), "sigma psi".into())
        ];

        for n1 in self.nodes.iter() {
            for n2 in self.nodes.iter() {
                if let Ok((σ,ψ)) = laddertypes::subtype_unify(&n1.morph.ty.dst_type, &n2.morph.ty.src_type) {
                    edges.push((
                        n1.morph.symbol.clone(),
                        n2.morph.symbol.clone(),
                        format!(r##"
                            &leq;
                        "##)
                    ));
                }
            }
        }

        edges
    }
    pub fn into_svg(mut self, dict: &mut impl TypeDict) -> String {
        let mut s = String::new();

        s.push_str(r##"
            <svg id="svg">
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

            "##);

        s.push_str(r##"<g id="canvasGroup" transform="translate(800,500) scale(0.4)">"##);

        for edge in self.get_edges() {
            let srcid = edge.0;
            let dstid = edge.1;
            let text = edge.2;
            s.push_str(&format!(r##"
                <line class="arrow" data-source="{}" data-target="{}" />

                <text class="edge-label" data-source="{}" data-target="{}">
                  {}
                </text>
            "##, srcid, dstid, srcid, dstid, text));
        }

        for (modname, modpos) in self.modules.iter_mut() {
            s.push_str(&format!(r##"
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

"##, modname, modpos.x as i32, modpos.y as i32, modname, modname, modname, modname));


            for node in self.nodes.iter().filter(|n| &n.module == modname) {
                let mut radius = 400.0 + (modpos.max_morphisms as f64)*10.0;
                let rot = 6.283 * (modpos.next_pos_count as f64 / modpos.max_morphisms as f64);
                modpos.next_pos_count += 1;
                radius = radius + 50.0*(rot*modpos.max_morphisms as f64 / 3.0).sin();
                let posx = radius * rot.cos() - 200.0;
                let posy = radius * rot.sin() - 100.0;

                s.push_str(&format!(r##"<g class="draggable" id="{}" transform="translate({},{})">"##,
                    node.morph.symbol,
                    posx as i32,
                    posy as i32
                ));

                s.push_str(&format!(r##"
                    <rect
                        class="node-box module-{}"
                        width="400"
                        height="120"
                    />
                    <text
                        class="morph-name module-{}"
                        x="60"
                        y="25"
                        text-anchor="left"
                    > {} </text>
                    <text x="50" y="50"> {} </text>
                    <text x="10" y="80"> <tspan class="arrow">⟶</tspan> </text>
                    <text x="50" y="80"> {} </text>
                "##,

                node.module,
                node.module,
                node.morph.symbol,
                unparse_type_to_svg(dict, &node.morph.ty.src_type),
                unparse_type_to_svg(dict, &node.morph.ty.dst_type)
                ));

                s.push_str(r##"</g>"##);
            }
            s.push_str(r##"</g>"##);
        }

        s.push_str(r##"</g>"##);

        s.push_str(r##"</svg>"##);

        s
    }
}
