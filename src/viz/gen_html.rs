use std::path::PathBuf;

use laddertypes::TypeDict;

use crate::{viz::Visualization};

impl Visualization {
    pub fn into_html(
        self,
        dict: &mut impl TypeDict,
        position_files: Vec<PathBuf>
    ) -> String {
        let mut position_file_dropdown_options = String::new();
        for path in position_files {
            let name = path.file_stem().expect("cant get basename").to_str().unwrap();
            position_file_dropdown_options.push_str(&format!(r##"
                <option value="{}" data-src="{}">{}</option>
                "##, name,
                path.to_str().unwrap(),
                name
            ));
        }

        let mut html = String::new();
        html.push_str(
            r##"
            <!doctype html>
            <html lang="en">
                <head>
                    <meta charset="UTF-8" />
                    <title>Morphism Base</title>
            "##
        );

        html.push_str(&self.style());

        html.push_str(
            r##"
            </head>
            <body>
            "##
        );

        html.push_str(&self.toolbar());
        for pane in self.panes.iter() {
            html.push_str(&pane.svg());
        }

        html.push_str(&self.script());
        html.push_str(
        r##"
            </body>
        </html>
        "##);

        html
    }

    pub fn pane_selector( &self ) -> String {
        let mut html = String::new();
        html.push_str(r##"<select id="paneSelector">"##);
        for (i, pane) in self.panes.iter().enumerate() {
            if i == 0 {
                html.push_str(&format!(r##"<option value="{}" selected>{}</option>"##,
                pane.id(),
                pane.display_name()));
            } else {
                html.push_str(&format!(r##"<option value="{}">{}</option>"##,
                pane.id(),
                pane.display_name()));
            }
        }
        html.push_str(r##"</select>"##);
        html
    }

    pub fn toolbar(&self) -> String {
        format!(r##"
            <div id="toolbar">
              <select id="layoutSelector">
                <option value="" disabled selected>Choose layout…</option>
                <option value="browse">Browse local file…</option>
              </select>

              <button id="saveCsvBtn">💾 Save</button>

              <label id="themeToggle">
                <input type="checkbox" id="themeCheckbox" />
                🌙
              </label>

              {}

            </div>
            <input type="file" id="csvInput" accept=".csv" style="display:none;" />
        "##,
            self.pane_selector()
        )
    }

    pub fn script(&self) -> String {

        let mut js = String::new();

        js.push_str(r##"
            <script>
                // --- Helpers ---
                function parseTranslate(transform) {
                  const match = /translate\(\s*([-\d.]+)\s*,\s*([-\d.]+)\s*\)/.exec(transform);
                  if (!match) return { x: 0, y: 0 };  // fallback if transform is malformed or missing
                  return {
                    x: parseFloat(match[1]),
                    y: parseFloat(match[2])
                  };
                }
                function getNodePosition(node) {
                    const match = /translate\(([^,]+),([^)]+)\)/.exec(
                        node.getAttribute("transform"),
                    );
                    return { x: parseFloat(match[1]), y: parseFloat(match[2]) };
                }
                function setNodePosition(node, x, y) {
                    node.setAttribute("transform", `translate(${x},${y})`);
                }
                function getCanvasTransform(canvasGroup) {
                    const match =
                        /translate\(([^,]+),([^)]+)\)\s*scale\(([^)]+)\)/.exec(
                            canvasGroup.getAttribute("transform"),
                        );
                    return {
                        tx: parseFloat(match[1]),
                        ty: parseFloat(match[2]),
                        scale: parseFloat(match[3]),
                    };
                }
                function getCanvasScale(canvasGroup) {
                    return getCanvasTransform(canvasGroup).scale;
                }


                // --- Update Edges and Labels ---
                function updateAllEdges() {
                  const edges = document.querySelectorAll('line.arrow');
                  const labels = document.querySelectorAll('.edge-label');

                  edges.forEach(line => {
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
                    if (label) {
                      const midX = (x1 + x2) / 2;
                      const midY = (y1 + y2) / 2;
                      label.setAttribute('transform', `translate(${midX}, ${midY})`);
                    }
                  });
                }

                // Find label by matching source and target
                function findLabel(labelElements, sourceId, targetId) {
                  return Array.from(labelElements).find(label =>
                    label.getAttribute('data-source') === sourceId &&
                    label.getAttribute('data-target') === targetId
                  );
                }

                function centerPane(pane, targetWidth) {
                  const canvasGroup = pane.getElementById("canvasGroup");
                  const svgWidth = pane.clientWidth;
                  const svgHeight = pane.clientHeight;

                  const scale = svgWidth / targetWidth;

                  // Center the canvasGroup at the middle of the screen
                  const offsetX = svgWidth / 2;
                  const offsetY = svgHeight / 2;

                  canvasGroup.setAttribute('transform', `translate(${offsetX},${offsetY}) scale(${scale})`);
                }


                //-- Event Listener Setup --
                function setupEventListenersForPane(pane) {
                    let selectedNode = null;
                    let dragStartScreen = null;
                    let nodeStartPos = null;
                    let panStart = null;

                    const canvasGroup = pane.getElementById("canvasGroup");

                    // --- Dragging Nodes ---

                    function onMouseDown(e) {
                        const node = e.target.closest(".draggable");
                        if (node) {
                            selectedNode = node;
                            dragStartScreen = { x: e.clientX, y: e.clientY };
                            nodeStartPos = getNodePosition(selectedNode);

                            pane.style.cursor = "grabbing";
                            window.addEventListener("mousemove", onMouseMoveNode);
                            window.addEventListener("mouseup", onMouseUpNode);
                        } else {
                            panStart = { x: e.clientX, y: e.clientY };
                            pane.style.cursor = "grabbing";
                            window.addEventListener("mousemove", onPanMove);
                            window.addEventListener("mouseup", endPan);
                        }
                    }

                    function onMouseMoveNode(e) {
                        if (!selectedNode) return;

                        const dx = e.clientX - dragStartScreen.x;
                        const dy = e.clientY - dragStartScreen.y;
                        const scale = getCanvasScale(canvasGroup);

                        const newX = nodeStartPos.x + dx / scale;
                        const newY = nodeStartPos.y + dy / scale;

                        setNodePosition(selectedNode, newX, newY);
                        updateAllEdges();
                    }

                    function onMouseUpNode(e) {
                        pane.style.cursor = "grab";
                        window.removeEventListener("mousemove", onMouseMoveNode);
                        window.removeEventListener("mouseup", onMouseUpNode);
                        selectedNode = null;
                    }




                    // --- Panning ---

                    function onPanMove(e) {
                        const dx = e.clientX - panStart.x;
                        const dy = e.clientY - panStart.y;
                        const { tx, ty, scale } = getCanvasTransform(canvasGroup);
                        canvasGroup.setAttribute(
                            "transform",
                            `translate(${tx + dx},${ty + dy}) scale(${scale})`,
                        );
                        panStart = { x: e.clientX, y: e.clientY };
                    }

                    function endPan(e) {
                        pane.style.cursor = "grab";
                        window.removeEventListener("mousemove", onPanMove);
                        window.removeEventListener("mouseup", endPan);
                    }



                    // -- Dragging --
                    pane.addEventListener("mousedown", onMouseDown);

                    // --- Zoom ---
                    pane.addEventListener("wheel", (e) => {
                        e.preventDefault();

                        const zoomIntensity = 0.1;
                        const { tx, ty, scale } = getCanvasTransform(canvasGroup);

                        const pt = pane.createSVGPoint();
                        pt.x = e.clientX;
                        pt.y = e.clientY;

                        const cursorpt = pt.matrixTransform(
                            pane.getScreenCTM().inverse(),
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
                            `translate(${newTx},${newTy}) scale(${newScale})`,
                        );


                        // Adjust module-label font sizes
                        const labels = document.querySelectorAll('tspan.module-label');
                        labels.forEach(label => {
                            const fontScale = 1.0/ newScale;

                        // Scale inversely so labels shrink as you zoom in, grow as you zoom out
                        label.setAttribute("transform",
                        `scale(${fontScale})`,
                    );

                        });
                    });

                }

                // -- Load Positions --
                function updatePositionsFromCSV(csvText) {
                  const lines = csvText.trim().split('\n');
                  const [header, ...rows] = lines;

                  const [idHeader, xHeader, yHeader] = header.split(',').map(h => h.trim());

                  if (idHeader !== 'id' || xHeader !== 'x' || yHeader !== 'y') {
                    console.warn('CSV header must be: id,x,y');
                    return;
                  }

                  rows.forEach(row => {
                    const [id, xStr, yStr] = row.split(',').map(s => s.trim());
                    const x = parseFloat(xStr);
                    const y = parseFloat(yStr);

                    if (!id || isNaN(x) || isNaN(y)) {
                      console.warn(`Skipping invalid row: "${row}"`);
                      return;
                    }

                    const node = document.getElementById(id);
                    if (node) {
                      node.setAttribute('transform', `translate(${x},${y})`);
                    } else {
                      console.warn(`Node not found: ${id}`);
                    }
                  });
                }

                const layoutSelector = document.getElementById('layoutSelector');
                const fileInput = document.getElementById('csvInput');

                layoutSelector.addEventListener('input', (e) => {
                  const selected = e.target.selectedOptions[0];
                  const value = selected.value;

                  if (value === 'browse') {
                    fileInput.click(); // Open file picker
                    layoutSelector.selectedIndex = 0; // Reset to "Choose layout..."
                    return;
                  }

                  const src = selected.getAttribute('data-src');
                  if (src) {
                    fetch(src)
                      .then(response => {
                        if (!response.ok) throw new Error(`Failed to fetch: ${src}`);
                        return response.text();
                      })
                      .then(csvText => {
                        updatePositionsFromCSV(csvText);
                        updateAllEdges();
                        layoutSelector.selectedIndex = 0; // Reset to placeholder
                      })
                      .catch(err => {
                        alert('Could not load layout: ' + err.message);
                        console.error(err);
                        layoutSelector.selectedIndex = 0;
                      });
                  }
                });

                // Also reset after loading a local file
                fileInput.addEventListener('change', function (event) {
                  const file = event.target.files[0];
                  if (!file) return;

                  const reader = new FileReader();
                  reader.onload = function (e) {
                    updatePositionsFromCSV(e.target.result);
                    updateAllEdges();
                    layoutSelector.selectedIndex = 0; // Reset dropdown after use
                  };
                  reader.readAsText(file);
                });

                // -- Save Positions --
                document.getElementById('saveCsvBtn').addEventListener('click', function () {
                    const draggableNodes = document.querySelectorAll('g.draggable');
                    let csvContent = 'id,x,y\n';

                    draggableNodes.forEach(node => {
                        const id = node.id;
                        const transform = node.getAttribute('transform');
                        const match = /translate\(([-\d.]+),\s*([-\d.]+)\)/.exec(transform);
                        if (match) {
                            const x = parseFloat(match[1]);
                            const y = parseFloat(match[2]);
                            csvContent += `${id},${x},${y}\n`;
                        }
                    });

                    // Trigger download
                    const blob = new Blob([csvContent], { type: 'text/csv' });
                    const url = URL.createObjectURL(blob);
                    const a = document.createElement('a');
                    a.href = url;
                    a.download = 'morphgraph-layout.csv';
                    document.body.appendChild(a);
                    a.click();
                    document.body.removeChild(a);
                    URL.revokeObjectURL(url);
                });

                // -- Theme --
                const themeCheckbox = document.getElementById('themeCheckbox');
                function setTheme(mode) {
                  document.body.classList.remove('light', 'dark');
                  document.body.classList.add(mode);
                  themeCheckbox.checked = (mode === 'dark');
                  localStorage.setItem('theme', mode);
                }

                // Load saved theme or default to dark
                const savedTheme = localStorage.getItem('theme');
                if (savedTheme) {
                  setTheme(savedTheme);
                } else {
                  const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
                  setTheme(prefersDark ? 'dark' : 'light', false);
                }

                themeCheckbox.addEventListener('change', () => {
                  setTheme(themeCheckbox.checked ? 'dark' : 'light');
                });




                // -- Pane Selector --
                function setPane(paneid) {

                    // deactivate all
                    const panes = document.querySelectorAll('.pane');
                    panes.forEach(pane => pane.style.display = 'none');

                    let currentPaneId = localStorage.getItem('current-pane');
                    if(playing){ pausePlayback(currentPaneId); }
                    playing = false;
                    currentFrameIndex = 0;


                    // activate current
                    currentPanes = document.querySelectorAll('.' + paneid);
                    //if (currentPane) currentPane.style.display = 'block';
                    currentPanes.forEach((pane,i) => {
                        pane.style.display = 'block';
                    });


                    document.getElementById(`${paneid}-play-pause-button`).addEventListener('click', () => {
                        if (playing) {
                            pausePlayback(paneid);
                        } else {
                            startPlayback(paneid);
                        }
                    });

                    document.getElementById(`${paneid}-frame-slider`).addEventListener('input', () => {
                        const sliderMax = parseInt(document.getElementById(`${paneid}-frame-slider`).max);
                        const n_frames = sliderMax-1;
                        const sliderValue = parseInt(document.getElementById(`${paneid}-frame-slider`).value);
                        currentFrameIndex = sliderValue - 1;
                        updateAnim(paneid);

                        if(playing){ pausePlayback(paneid); }
                        document.getElementById(`${paneid}-play-pause-button`).textContent = '⏵';
                    });

                    localStorage.setItem('current-pane', paneid);
                }

                document.getElementById('paneSelector').value = 'morphism-base';
                document.getElementById('paneSelector').addEventListener('change', function() {
                    setPane(this.value);
                });

                // Load saved pane selection
                //const savedPaneId = localStorage.getItem('current-pane');
                //if( savedPaneId ) {
                //    let selector = document.getElementById('paneSelector');
                //    selector.value = savedPaneId;
                //    setPane(savedPaneId);
                //} else {
                //    setPane('morphism-base');
                //}
"##);

        for pane in self.panes.iter() {
            let target_width = 4000;
            js.push_str(&format!(r##"
                pane = document.getElementById('{}');
                centerPane( pane, {} );
                setupEventListenersForPane( pane );
            "##, pane.id(), target_width));
        }

        js.push_str(r##"

            // --- Search Animation ---

            let currentFrameIndex = 0;
            let playing = false;

            function updateAnim(paneid) {
                const animFrames = document.querySelectorAll('.anim-frame');
                const arrows = document.querySelectorAll('line.arrow');

                // compute all nodes of the current best path
                // show/hide nodes
                animFrames.forEach((frame, i) => {
                    frame.classList.remove("solution");
                    idx = frame.getAttribute("data-anim-frame");
                    if (idx <= currentFrameIndex) {
                        frame.style.display = 'block';
                    } else {
                        frame.style.display = 'none';
                    }
                });

                let n = currentFrameIndex;

                // highlight current solution
                while( n ) {
                    animFrames.forEach((frame,i) => {
                        idx = parseInt(frame.getAttribute("data-anim-frame"));
                        if(idx == n) {
                            frame.classList.add("solution");
                        }
                    });

                    let old_n = n;
                    n = null;
                    for ( let arrow of arrows ) {
                        idx = parseInt(arrow.getAttribute("data-anim-frame"));
                        if(idx == old_n) {
                            let sourceId = arrow.getAttribute("data-source");
                            let source = document.getElementById(sourceId);
                            if (source) {
                                n = source.getAttribute("data-anim-frame");
                            }
                            break;
                        }
                    }
                }

                document.getElementById(`${paneid}-frame-slider`).value = currentFrameIndex + 1;
            }

            function startPlayback(paneid) {
                const sliderMax = parseInt(document.getElementById(`${paneid}-frame-slider`).max);
                const n_frames = sliderMax-1;

                playing = true;
                playIntervalId = setInterval(() => {
                    currentFrameIndex = currentFrameIndex + 1;

                    if( currentFrameIndex < sliderMax ) {
                        updateAnim(paneid);
                    } else {
                        pausePlayback(paneid);
                    }
                }, 1000 / 16);

                document.getElementById(`${paneid}-play-pause-button`).textContent = '⏸';
            }

            function pausePlayback(paneid) {
                playing = false;
                clearInterval(playIntervalId);
                document.getElementById(`${paneid}-play-pause-button`).textContent = '⏵';
            }
        "##);

        js.push_str(r##"
                updateAllEdges();

            </script>
        "##);

        js
    }
}
