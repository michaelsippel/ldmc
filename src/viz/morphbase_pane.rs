pub use {
    laddertypes::TypeDict,
    crate::morphism::LdmcPrimMorph,
    super::{VisualizationPane, PaneLayout, unparse_type_to_svg},
    std::collections::HashMap,
};


pub struct MorphbaseVisualizationPane {
    n_modules: usize,
    nodes: Vec< VizNode >,
    layout: PaneLayout,
    svg: Option< String >
}

pub struct VizNode {
    pub module: String,
    pub morph: LdmcPrimMorph
}

impl VisualizationPane for MorphbaseVisualizationPane {
    fn id(&self) -> String { "morphism-base".into() }
    fn display_name(&self) -> String { "Morphism Base".into() }
    fn svg(&self) -> String {
        self.svg.clone().unwrap_or(String::new())
    }
}

impl MorphbaseVisualizationPane {
    pub fn new(n_modules: usize) -> MorphbaseVisualizationPane {
        MorphbaseVisualizationPane {
            n_modules,
            nodes: Vec::new(),
            layout: PaneLayout { modules: HashMap::new() },
            svg: None
        }
    }

    pub fn add_module( &mut self, modname: String ) {
        let i = self.layout.modules.len();
        let rot = 6.283 *  (i as f64) / (self.n_modules as f64);

        let radius = 1000.0 + 500.0 * f64::sin(3.0*rot);
        let modpos = (2.0*radius*rot.cos(), radius*rot.sin());

        self.layout.modules.insert(
            modname,
            super::layout::ModulePos {
               x:  modpos.0,
               y:  modpos.1,
               max_morphisms: 0,
               next_pos_count: 0
           });
    }

    pub fn add_morphism(
        &mut self,
        modname: &String,
        m: &LdmcPrimMorph
    ) {
        self.nodes.push(VizNode{ module: modname.clone(), morph: m.clone() });
        if let Some(modpos) = self.layout.modules.get_mut(modname) {
            modpos.max_morphisms += 1;
        }
    }

    pub fn get_edges(&self) -> Vec<(String, String, String)> {
        let mut edges = vec![];

        for n1 in self.nodes.iter() {
            for n2 in self.nodes.iter() {
                if let Ok((σ,ψ)) = laddertypes::subtype_unify(&n1.morph.ty.dst_type, &n2.morph.ty.src_type) {
                    edges.push((
                        n1.morph.symbol.clone(),
                        n2.morph.symbol.clone(),
                        "".into()
                        /*
                        format!(r##"
                            &leq;
                        "##)
                        */
                    ));
                }
            }
        }

        edges
    }

    pub fn build_svg(&mut self, dict: &mut impl TypeDict) {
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
                    <filter id="blur">
                        <feGaussianBlur stdDeviation="50" />
                    </filter>
                </defs>

            "##, self.id()));

        svg.push_str(r##"<g id="canvasGroup" transform="translate(800,500) scale(0.4)">"##);

        for edge in self.get_edges() {
            let srcid = edge.0;
            let dstid = edge.1;
            let text = edge.2;
            svg.push_str(&format!(r##"
                <line class="arrow" data-source="{}" data-target="{}" />

                <text class="edge-label" data-source="{}" data-target="{}">
                  {}
                </text>
            "##, srcid, dstid, srcid, dstid, text));
        }

        for (modname, modpos) in self.layout.modules.iter_mut() {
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

"##, modname, modpos.x as i32, modpos.y as i32, modname, modname, modname, modname));

            for node in self.nodes.iter().filter(|n| &n.module == modname) {
                let mut radius = 400.0 + (modpos.max_morphisms as f64)*10.0;
                let rot = 6.283 * (modpos.next_pos_count as f64 / modpos.max_morphisms as f64);
                modpos.next_pos_count += 1;
                radius = radius + 50.0*(rot*modpos.max_morphisms as f64 / 3.0).sin();
                let posx = radius * rot.cos() - 200.0;
                let posy = radius * rot.sin() - 100.0;

                svg.push_str(&format!(r##"<g class="draggable" id="{}" transform="translate({},{})">"##,
                    node.morph.symbol,
                    posx as i32,
                    posy as i32
                ));

                svg.push_str(&format!(r##"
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

                svg.push_str(r##"</g>"##);
            }
            svg.push_str(r##"</g>"##);
        }

        svg.push_str(r##"</g>"##);

        svg.push_str(r##"</svg>"##);

        self.svg = Some(svg);
    }
}
