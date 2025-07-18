function centerPane(pane, targetWidth) {
  const canvasGroup = pane.getElementById("canvasGroup");
  const svgWidth = pane.clientWidth;
  const svgHeight = pane.clientHeight;

  const scale = svgWidth / targetWidth;

  // Center the canvasGroup at the middle of the screen
  const offsetX = svgWidth / 2;
  const offsetY = svgHeight / 2;

  canvasGroup.setAttribute(
    "transform",
    `translate(${offsetX},${offsetY}) scale(${scale})`,
  );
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
    //updateAllEdges();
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

    const cursorpt = pt.matrixTransform(pane.getScreenCTM().inverse());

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
    const labels = document.querySelectorAll("tspan.module-label");
    labels.forEach((label) => {
      const fontScale = 1.0 / newScale;

      // Scale inversely so labels shrink as you zoom in, grow as you zoom out
      label.setAttribute("transform", `scale(${fontScale})`);
    });
  });
}

// -- Pane Selector --
function setPane(paneid) {
  // deactivate all
  const panes = document.querySelectorAll(".pane");
  panes.forEach((pane) => (pane.style.display = "none"));

  let currentPaneId = localStorage.getItem("current-pane");
  if (playing) {
    pausePlayback(currentPaneId);
  }
  playing = false;
  currentFrameIndex = 0;

  // activate current
  currentPanes = document.querySelectorAll("." + paneid);
  //if (currentPane) currentPane.style.display = 'block';
  currentPanes.forEach((pane, i) => {
    pane.style.display = "block";
  });

  document
    .getElementById(`${paneid}-play-pause-button`)
    .addEventListener("click", () => {
      if (playing) {
        pausePlayback(paneid);
      } else {
        startPlayback(paneid);
      }
    });

  document
    .getElementById(`${paneid}-frame-slider`)
    .addEventListener("input", () => {
      const sliderMax = parseInt(
        document.getElementById(`${paneid}-frame-slider`).max,
      );
      const n_frames = sliderMax - 1;
      const sliderValue = parseInt(
        document.getElementById(`${paneid}-frame-slider`).value,
      );
      currentFrameIndex = sliderValue - 1;
      updateAnim(paneid);

      if (playing) {
        pausePlayback(paneid);
      }
      document.getElementById(`${paneid}-play-pause-button`).textContent = "⏵";
    });

  localStorage.setItem("current-pane", paneid);
}

document.addEventListener("DOMContentLoaded", function () {
  curpane = document.getElementById("search-main");
  //centerPane(curpane, document.targetWidth);
  setupEventListenersForPane(curpane);

  //document.getElementById("paneSelector").value = "morphism-base";
  //document.getElementById("paneSelector").addEventListener("change", function () {
  //  setPane(this.value);
  //});
});

function updatePaneSelector() {
  let v = document.getElementById("paneSelector").value;

  if (v === "morphbase") {
    document.getElementById("search-toolbar").style.display = "none";
    document.getElementById("morphbase-toolbar").style.display = "inline";
  }

  if (v === "morphgraph") {
    document.getElementById("search-toolbar").style.display = "inline";
    document.getElementById("morphbase-toolbar").style.display = "none";
  }
}
