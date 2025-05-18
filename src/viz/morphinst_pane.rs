use laddertypes::MorphismInstance;

use crate::morphism::LdmcPrimMorph;
use crate::viz::{unparse_type_to_svg, VisualizationPane};

pub struct MorphinstVizPane {
    name: String,
    inst: MorphismInstance<LdmcPrimMorph>
}

impl MorphinstVizPane {
    pub fn new( name: String, inst: MorphismInstance<LdmcPrimMorph> ) -> Self {
        MorphinstVizPane { name, inst }
    }
}

impl VisualizationPane for MorphinstVizPane {
    fn id(&self) -> String {
        format!("morph-{}", self.name.clone())
    }

    fn display_name(&self) -> String {
        format!("{} : τ ->morph τ'",
            self.name
        )
    }

    fn svg(&self) -> String {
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

        svg.push_str(r##"<g id="canvasGroup" transform="translate(800,500) scale(10)">"##);

        svg.push_str(r##"<rect x=-400 y=-200 width=800 height=400 fill=#111 />"##);
        svg.push_str(r##"<text x="0" y="0"><tspan fill=#fff>
            TODO
            </tspan></text>"##);

        svg.push_str(r##"</g>"##);
        svg.push_str(r##"</svg>"##);
        svg
    }
}
