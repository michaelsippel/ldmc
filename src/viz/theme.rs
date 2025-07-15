use crate::viz::Visualization;

fn generate_color(index: usize, total: usize) -> String {
    let hue = (360.0 * (index as f32 / total as f32)) as u16;
    let saturation = 60;

    // Base lightness
    let mut lightness = 50;

    // Increase lightness for violet hues (260° - 320°)
    if (260..=320).contains(&hue) {
        lightness = 65; // lighter for better contrast on dark bg
    }

    format!("hsl({}, {}%, {}%)", hue, saturation, lightness)
}

fn generate_css_theme(identifiers: &Vec<String>) -> String {
    let total = identifiers.len();
    let mut css = String::new();

    for (i, ident) in identifiers.iter().enumerate() {
        let color = generate_color(i, total);
        css.push_str(&format!(r##"
            rect.module-bg-{ident}, circle.module-bg-{ident} {{
                stroke: {color};
                fill: {color};
                opacity: 0.4;
                filter: saturate(10%) blur(50px);
            }}
            text.module-{ident} {{
                fill: {color};
                stroke-width: 0.5;
            }}
            #mod-{ident} path {{
                stroke: {color};
                pointer-events: none;
            }}
            #mod-{ident} rect.struct-bg {{
                opacity: 0.5;
                fill: {color};
                filter: brightness(85%) saturate(20%) blur(150px);
            }}
            body.dark text.module-{ident} {{
                stroke: #ddd;
            }}
            body.light text.module-{ident} {{
                stroke: #555;
            }}
        "##));
    }

    css
}


impl Visualization {

    pub fn style(&self) -> String {
        let mut css = String::new();

        css.push_str(r##"<style>
            /* Page */
            body {
                margin: 0;
                overflow: hidden;
                transition: background 0.3s ease;
            }

            #themeToggle {
              display: flex;
              align-items: center;
              gap: 5px;
              font-size: 18px;
              cursor: pointer;
            }

            #themeToggle input {
              margin: 0;
            }

            /* Light Theme */
            body.light {
              background: #f2f2f2;
            }

            body.light svg {
              background-color: #ffffff;
            }

            body.light #toolbar {
              background-color: #e0e0e0;
            }

            body.light select {
              background-color: #fff;
              color: #000;
            }

            body.light button {
              background-color: #007acc;
              color: white;
            }

            body.light button:hover {
              background-color: #005fa3;
            }

            /* Dark Theme */
            body.dark {
              background: #121212;
            }

            body.dark svg {
              background-color: #353535;
            }

            body.dark #toolbar {
              background-color: #2b2b2b;
            }

            body.dark select {
              background-color: #444;
              color: #fff;
            }

            body.dark button {
              background-color: #569cd6;
              color: white;
            }

            body.dark button:hover {
              background-color: #4a90c2;
            }


            /* SVG */
            svg {
                width: 100vw;
                height: 100vh;
                cursor: grab;
                user-select: none;
                transition: background 0.3s ease;
            }
            text {
                font-family: sans-serif;
                font-size: 12px;
                pointer-events: none;
            }

            line.arrow {
                stroke: #111;
                stroke-width: 4;
                marker-end: url(#arrowhead);
                pointer-events: none;
            }
            line.arrow2 {
                stroke-width: 8;
                marker-end: url(#arrowhead2);
                pointer-events: none;
            }
            line.arrow3 {
                stroke-width: 8;
                marker-end: url(#arrowhead3);
                pointer-events: none;
            }

            /* Nodes */
            .node-box {
                fill: #444;
                stroke: #333;
                stroke-width: 1.5;
                rx: 6;
                ry: 6;
                pointer-events: all;
                opacity: 0.8;
            }
            .solution .node-box {
                stroke: #3e6;
                stroke-width: 8;
            }

            body.light .node-box {
                fill: #eee;
            }

            .draggable {
                cursor: grab;
                transition: transform 0.5s ease-in-out;
            }
            .draggable:active {
                transition: none !important;
            }
            .edge-label {
                font-size: 32px;
                fill: darkblue;
                pointer-events: none;
            }
            .module-label {
                font-weight: bold;
                font-size: 80px;
                fill: #222;
                pointer-events: none;
            }
            line.arrow {
                stroke: #777;
                stroke-width: 2;
                marker-end: url(#arrowhead);
                pointer-events: none;
            }

            .morph-edge-label {
                font-size: 32px;
                font-family: monospace;
                fill: darkblue;
                pointer-events: none;
            }

            /* Types */
            .morph-name {
                font-family: monospace;
                font-size: 48px;
            }
            .infix, .bracket {
                fill: #754000;
                font-size: 42px;
            }
            .type {
                fill: cadetblue;
                font-size: 18px;
            }
            .typevar {
                fill: #9cdcfe;
                font-size: 18px;
                font-style: smallcaps;
                fill: #bbb;
            }
            .value {
                fill: green;
                font-size: 14px;
                font-family: monospace;
            }

            .complex-opening {
            font-size: 200px;
            }


            .type-box {
                stroke: #777;
            }

            .type-node .type {
                font-size: 32px;
            }
            .type-node .typevar {
                font-size: 32px;
                font-family: monospace;
            }
            .type-node .infix,
            .type-node .bracket {
                font-size: 42px;
                font-weight: bold;
            }

            .cost-stat {
                font-size: 48px;
                fill: #9cdcfe;
            }

            /* Toolbar */
            #toolbar {
                position: absolute;
                top: 10px;
                left: 10px;
                z-index: 1000;
                border-radius: 8px;
                padding: 8px 12px;
                display: flex;
                gap: 10px;
                align-items: center;
                box-shadow: 0 2px 6px rgba(0, 0, 0, 0.2);
                transition: background 0.3s ease;
            }

            #toolbar select,
            #toolbar button,
            #toolbar label {
                font-size: 14px;
                padding: 6px 10px;
                border: none;
                border-radius: 4px;
                outline: none;
                transition: background 0.3s ease, color 0.3s ease;
            }

            #toolbar select {
                background-color: #444;
                color: #fff;
            }

            #toolbar button {
              background-color: #569cd6;
              color: white;
              cursor: pointer;
            }

            #toolbar button:hover {
              background-color: #4a90c2;
            }

            #themeToggle {
                background: #333;
            }
            .slidecontainer {
              width: 100%; /* Width of the outside container */
            }

            /* The slider itself */
            .slider {
              -webkit-appearance: none;  /* Override default CSS styles */
              appearance: none;
              width: 100%; /* Full-width */
              height: 25px; /* Specified height */
              background: #d3d3d3; /* Grey background */
              outline: none; /* Remove outline */
              opacity: 0.7; /* Set transparency (for mouse-over effects on hover) */
              -webkit-transition: .2s; /* 0.2 seconds transition on hover */
              transition: opacity .2s;
            }

            /* Mouse-over effects */
            .slider:hover {
              opacity: 1; /* Fully shown on mouse-over */
            }

            /* The slider handle (use -webkit- (Chrome, Opera, Safari, Edge) and -moz- (Firefox) to override default look) */
            .slider::-webkit-slider-thumb {
              -webkit-appearance: none; /* Override default look */
              appearance: none;
              width: 25px; /* Set a specific slider handle width */
              height: 25px; /* Slider handle height */
              background: #04AA6D; /* Green background */
              cursor: pointer; /* Cursor on hover */
            }

            .slider::-moz-range-thumb {
              width: 25px; /* Set a specific slider handle width */
              height: 25px; /* Slider handle height */
              background: #04AA6D; /* Green background */
              cursor: pointer; /* Cursor on hover */
            }
        "##);

        css.push_str(&generate_css_theme(&self.modules));
        css.push_str(r##"</style>"##);
        css
    }
}
