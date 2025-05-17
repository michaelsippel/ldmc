use std::path::PathBuf;

use laddertypes::TypeDict;

use crate::{basename_without_extension, viz::Visualization};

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

fn generate_css_theme(identifiers: Vec<String>) -> String {
    let total = identifiers.len();
    let mut css = String::new();

    for (i, ident) in identifiers.iter().enumerate() {
        let color = generate_color(i, total);
        css.push_str(&format!(r##"
            rect.module-{} {{
                stroke: {};
            }}
            text.module-{} {{
                fill: {};
                stroke-width: 0.5;
            }}
            body.dark text.module-{} {{
                stroke: #ddd;
            }}
            body.light text.module-{} {{
                stroke: #555;
            }}
            circle.module-bg-{} {{
                fill: {};
                opacity: 0.2;
            }}
        "##, ident, color, ident, color, ident, ident, ident, color));
    }

    css
}


impl Visualization {
    pub fn into_html(self, dict: &mut impl TypeDict,
        position_files: Vec<PathBuf>
    ) -> String {


        let mut position_file_dropdown_options = String::new();

        for path in position_files {
            let name = basename_without_extension(&path).unwrap();
            position_file_dropdown_options.push_str(&format!(r##"
                <option value="{}" data-src="{}">{}</option>
                "##, name, path.to_str().unwrap(), name));
        }

        let module_colors = generate_css_theme(self.modules.keys().cloned().collect());
        format!(r##"
<!doctype html>
<html lang="en">
    <head>
        <meta charset="UTF-8" />
        <title>Morphism Base</title>
        <style>
            /* Page */
            body {{
                margin: 0;
                overflow: hidden;
                transition: background 0.3s ease;
            }}

            #themeToggle {{
              display: flex;
              align-items: center;
              gap: 5px;
              font-size: 18px;
              cursor: pointer;
            }}

            #themeToggle input {{
              margin: 0;
            }}

            /* Light Theme */
            body.light {{
              background: #f2f2f2;
            }}

            body.light svg {{
              background-color: #ffffff;
            }}

            body.light #toolbar {{
              background-color: #e0e0e0;
            }}

            body.light select {{
              background-color: #fff;
              color: #000;
            }}

            body.light button {{
              background-color: #007acc;
              color: white;
            }}

            body.light button:hover {{
              background-color: #005fa3;
            }}

            /* Dark Theme */
            body.dark {{
              background: #121212;
            }}

            body.dark svg {{
              background-color: #353535;
            }}

            body.dark #toolbar {{
              background-color: #2b2b2b;
            }}

            body.dark select {{
              background-color: #444;
              color: #fff;
            }}

            body.dark button {{
              background-color: #569cd6;
              color: white;
            }}

            body.dark button:hover {{
              background-color: #4a90c2;
            }}


            /* SVG */
            svg {{
                width: 100vw;
                height: 100vh;
                cursor: grab;
                user-select: none;
                transition: background 0.3s ease;
            }}
            text {{
                font-family: sans-serif;
                font-size: 12px;
                pointer-events: none;
            }}

            /* Nodes */
            .node-box {{
                fill: #444;
                stroke: #333;
                stroke-width: 1.5;
                rx: 6;
                ry: 6;
                pointer-events: all;
                opacity: 0.8;
            }}

            body.light .node-box {{
                fill: #eee;
            }}

            .draggable {{
                cursor: grab;
                transition: transform 0.5s ease-in-out;
            }}
            .draggable:active {{
                transition: none !important;
            }}
            .edge-label {{
                font-size: 10px;
                fill: darkblue;
                pointer-events: none;
            }}
            .module-label {{
                font-weight: bold;
                font-size: 48px;
                fill: #222;
                pointer-events: none;
            }}
            line.arrow {{
                stroke: #777;
                stroke-width: 2;
                marker-end: url(#arrowhead);
                pointer-events: none;
            }}

            /* Types */
            .morph-name {{
                font-family: monospace;
                font-size: 18px;
            }}
            .infix, .bracket {{
                fill: #754000;
                font-size: 20px;
            }}
            .type {{
                fill: cadetblue;
                font-size: 14px;
            }}
            .typevar {{
                fill: #9cdcfe;
                font-size: 14px;
                font-style: smallcaps;
                fill: #bbb;
            }}
            .value {{
                fill: green;
                font-size: 14px;
                font-family: monospace;
            }}

            /* Toolbar */
            #toolbar {{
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
            }}

            #toolbar select,
            #toolbar button,
            #toolbar label {{
                font-size: 14px;
                padding: 6px 10px;
                border: none;
                border-radius: 4px;
                outline: none;
                transition: background 0.3s ease, color 0.3s ease;
            }}

            #toolbar select {{
                background-color: #444;
                color: #fff;
            }}

            #toolbar button {{
              background-color: #569cd6;
              color: white;
              cursor: pointer;
            }}

            #toolbar button:hover {{
              background-color: #4a90c2;
            }}

            #themeToggle {{
                background: #333;
            }}

            {}

        </style>
    </head>
    <body>
        <div id="toolbar">
          <select id="layoutSelector">
            <option value="" disabled selected>Choose layout…</option>
            {}
            <option value="browse">Browse local file…</option>
          </select>

          <button id="saveCsvBtn">💾 Save</button>

          <label id="themeToggle">
            <input type="checkbox" id="themeCheckbox" />
            🌙
          </label>
        </div>
        <input type="file" id="csvInput" accept=".csv" style="display:none;" />

        {}

        <script>
            const svg = document.getElementById("svg");
            const canvasGroup = document.getElementById("canvasGroup");

            let selectedNode = null;
            let dragStartScreen = null;
            let nodeStartPos = null;
            let panStart = null;

            // --- Helpers ---
            function parseTranslate(transform) {{
              const match = /translate\(\s*([-\d.]+)\s*,\s*([-\d.]+)\s*\)/.exec(transform);
              if (!match) return {{ x: 0, y: 0 }};  // fallback if transform is malformed or missing
              return {{
                x: parseFloat(match[1]),
                y: parseFloat(match[2])
              }};
            }}
            function getNodePosition(node) {{
                const match = /translate\(([^,]+),([^)]+)\)/.exec(
                    node.getAttribute("transform"),
                );
                return {{ x: parseFloat(match[1]), y: parseFloat(match[2]) }};
            }}
            function setNodePosition(node, x, y) {{
                node.setAttribute("transform", `translate(${{x}},${{y}})`);
            }}
            function getCanvasTransform() {{
                const match =
                    /translate\(([^,]+),([^)]+)\)\s*scale\(([^)]+)\)/.exec(
                        canvasGroup.getAttribute("transform"),
                    );
                return {{
                    tx: parseFloat(match[1]),
                    ty: parseFloat(match[2]),
                    scale: parseFloat(match[3]),
                }};
            }}
            function getCanvasScale() {{
                return getCanvasTransform().scale;
            }}

            // --- Dragging Nodes ---

            function onMouseDown(e) {{
                const node = e.target.closest(".draggable");
                if (node) {{
                    selectedNode = node;
                    dragStartScreen = {{ x: e.clientX, y: e.clientY }};
                    nodeStartPos = getNodePosition(selectedNode);

                    svg.style.cursor = "grabbing";
                    window.addEventListener("mousemove", onMouseMoveNode);
                    window.addEventListener("mouseup", onMouseUpNode);
                }} else {{
                    panStart = {{ x: e.clientX, y: e.clientY }};
                    svg.style.cursor = "grabbing";
                    window.addEventListener("mousemove", onPanMove);
                    window.addEventListener("mouseup", endPan);
                }}
            }}

            function onMouseMoveNode(e) {{
                if (!selectedNode) return;

                const dx = e.clientX - dragStartScreen.x;
                const dy = e.clientY - dragStartScreen.y;
                const scale = getCanvasScale();

                const newX = nodeStartPos.x + dx / scale;
                const newY = nodeStartPos.y + dy / scale;

                setNodePosition(selectedNode, newX, newY);
                updateAllEdges();
            }}

            function onMouseUpNode() {{
                svg.style.cursor = "grab";
                window.removeEventListener("mousemove", onMouseMoveNode);
                window.removeEventListener("mouseup", onMouseUpNode);
                selectedNode = null;
            }}

            // --- Zoom ---

            svg.addEventListener("wheel", (e) => {{
                e.preventDefault();

                const zoomIntensity = 0.1;
                const {{ tx, ty, scale }} = getCanvasTransform();

                const pt = svg.createSVGPoint();
                pt.x = e.clientX;
                pt.y = e.clientY;

                const cursorpt = pt.matrixTransform(
                    svg.getScreenCTM().inverse(),
                );

                const direction = e.deltaY > 0 ? -1 : 1;
                const factor = 1 + direction * zoomIntensity;
                const newScale = scale * factor;

                const dx = cursorpt.x - tx;
                const dy = cursorpt.y - ty;

                const newTx = cursorpt.x - dx * factor;
                const newTy = cursorpt.y - dy * factor;

                canvasGroup.setAttribute(
                    "transform",
                    `translate(${{newTx}},${{newTy}}) scale(${{newScale}})`,
                );


                // Adjust module-label font sizes
                 const labels = document.querySelectorAll('tspan.module-label');
                 labels.forEach(label => {{
                    const fontScale = 1.0/ newScale;

                   // Scale inversely so labels shrink as you zoom in, grow as you zoom out
                   label.setAttribute("transform",
                   `scale(${{fontScale}})`,
               );

                 }});
            }});

            // --- Panning ---

            function onPanMove(e) {{
                const dx = e.clientX - panStart.x;
                const dy = e.clientY - panStart.y;
                const {{ tx, ty, scale }} = getCanvasTransform();
                canvasGroup.setAttribute(
                    "transform",
                    `translate(${{tx + dx}},${{ty + dy}}) scale(${{scale}})`,
                );
                panStart = {{ x: e.clientX, y: e.clientY }};
            }}

            function endPan() {{
                svg.style.cursor = "grab";
                window.removeEventListener("mousemove", onPanMove);
                window.removeEventListener("mouseup", endPan);
            }}

            // --- Update Edges and Labels ---
            function updateAllEdges() {{
              const edges = document.querySelectorAll('line.arrow');
              const labels = document.querySelectorAll('text.edge-label');

              edges.forEach(line => {{
                const sourceId = line.getAttribute('data-source');
                const targetId = line.getAttribute('data-target');
                const source = document.getElementById(sourceId);
                const target = document.getElementById(targetId);

                if (!source || !target) return;

                const sourceParentPos = parseTranslate(source.parentNode.getAttribute('transform'));
                const targetParentPos = parseTranslate(target.parentNode.getAttribute('transform'));
                const sourcePos = parseTranslate(source.getAttribute('transform'));
                const targetPos = parseTranslate(target.getAttribute('transform'));

                const offsetX = 200;
                const offsetY = 60;

                const x1 = sourceParentPos.x + sourcePos.x + 390;
                const y1 = sourceParentPos.y + sourcePos.y + 80;
                const x2 = targetParentPos.x + targetPos.x + 10;
                const y2 = targetParentPos.y + targetPos.y + 50;

                // Set edge line position
                line.setAttribute('x1', x1);
                line.setAttribute('y1', y1);
                line.setAttribute('x2', x2);
                line.setAttribute('y2', y2);

                // Update matching label
                const label = findLabel(labels, sourceId, targetId);
                if (label) {{
                  const midX = (x1 + x2) / 2;
                  const midY = (y1 + y2) / 2;
                  label.setAttribute('x', midX);
                  label.setAttribute('y', midY);
                }}
              }});
            }}

            // Find label by matching source and target
            function findLabel(labelElements, sourceId, targetId) {{
              return Array.from(labelElements).find(label =>
                label.getAttribute('data-source') === sourceId &&
                label.getAttribute('data-target') === targetId
              );
            }}

            // -- Load Positions --
            function updatePositionsFromCSV(csvText) {{
              const lines = csvText.trim().split('\n');
              const [header, ...rows] = lines;

              const [idHeader, xHeader, yHeader] = header.split(',').map(h => h.trim());

              if (idHeader !== 'id' || xHeader !== 'x' || yHeader !== 'y') {{
                console.warn('CSV header must be: id,x,y');
                return;
              }}

              rows.forEach(row => {{
                const [id, xStr, yStr] = row.split(',').map(s => s.trim());
                const x = parseFloat(xStr);
                const y = parseFloat(yStr);

                if (!id || isNaN(x) || isNaN(y)) {{
                  console.warn(`Skipping invalid row: "${{row}}"`);
                  return;
                }}

                const node = document.getElementById(id);
                if (node) {{
                  node.setAttribute('transform', `translate(${{x}},${{y}})`);
                }} else {{
                  console.warn(`Node not found: ${{id}}`);
                }}
              }});
            }}

            const layoutSelector = document.getElementById('layoutSelector');
            const fileInput = document.getElementById('csvInput');

            layoutSelector.addEventListener('input', (e) => {{
              const selected = e.target.selectedOptions[0];
              const value = selected.value;

              if (value === 'browse') {{
                fileInput.click(); // Open file picker
                layoutSelector.selectedIndex = 0; // Reset to "Choose layout..."
                return;
              }}

              const src = selected.getAttribute('data-src');
              if (src) {{
                fetch(src)
                  .then(response => {{
                    if (!response.ok) throw new Error(`Failed to fetch: ${{src}}`);
                    return response.text();
                  }})
                  .then(csvText => {{
                    updatePositionsFromCSV(csvText);
                    updateAllEdges();
                    layoutSelector.selectedIndex = 0; // Reset to placeholder
                  }})
                  .catch(err => {{
                    alert('Could not load layout: ' + err.message);
                    console.error(err);
                    layoutSelector.selectedIndex = 0;
                  }});
              }}
            }});

            // Also reset after loading a local file
            fileInput.addEventListener('change', function (event) {{
              const file = event.target.files[0];
              if (!file) return;

              const reader = new FileReader();
              reader.onload = function (e) {{
                updatePositionsFromCSV(e.target.result);
                updateAllEdges();
                layoutSelector.selectedIndex = 0; // Reset dropdown after use
              }};
              reader.readAsText(file);
            }});

            // -- Save Positions --
            document.getElementById('saveCsvBtn').addEventListener('click', function () {{
                const draggableNodes = document.querySelectorAll('g.draggable');
                let csvContent = 'id,x,y\n';

                draggableNodes.forEach(node => {{
                    const id = node.id;
                    const transform = node.getAttribute('transform');
                    const match = /translate\(([-\d.]+),\s*([-\d.]+)\)/.exec(transform);
                    if (match) {{
                        const x = parseFloat(match[1]);
                        const y = parseFloat(match[2]);
                        csvContent += `${{id}},${{x}},${{y}}\n`;
                    }}
                }});

                // Trigger download
                const blob = new Blob([csvContent], {{ type: 'text/csv' }});
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = 'morphgraph-layout.csv';
                document.body.appendChild(a);
                a.click();
                document.body.removeChild(a);
                URL.revokeObjectURL(url);
            }});

            // -- Theme --
            const themeCheckbox = document.getElementById('themeCheckbox');
            function setTheme(mode) {{
              document.body.classList.remove('light', 'dark');
              document.body.classList.add(mode);
              themeCheckbox.checked = (mode === 'dark');
              localStorage.setItem('theme', mode);
            }}

            // --- Init ---
            // Load saved theme or default to dark
            //

            // center canvas
            window.addEventListener('load', () => {{
              const svg = document.getElementById('svg');
              const canvasGroup = document.getElementById('canvasGroup');

              const svgWidth = svg.clientWidth;
              const svgHeight = svg.clientHeight;

              const targetWidth = 8000; // Virtual width of content in SVG space
              const scale = svgWidth / targetWidth;

              // Center the canvasGroup at the middle of the screen
              const offsetX = svgWidth / 2;
              const offsetY = svgHeight / 2;

              canvasGroup.setAttribute('transform', `translate(${{offsetX}},${{offsetY}}) scale(${{scale}})`);
            }});

            // Determine initial theme
            const savedTheme = localStorage.getItem('theme');
            if (savedTheme) {{
              setTheme(savedTheme);
            }} else {{
              const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
              setTheme(prefersDark ? 'dark' : 'light', false);
            }}

            themeCheckbox.addEventListener('change', () => {{
              setTheme(themeCheckbox.checked ? 'dark' : 'light');
            }});

            updateAllEdges();
            svg.addEventListener("mousedown", onMouseDown);
        </script>
    </body>
</html>
"##,
        module_colors,
        position_file_dropdown_options,
        self.into_svg(dict))
    }
}
