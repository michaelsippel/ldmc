

function getCanvasTransform(canvasGroup) {
  const match = /translate\(([^,]+),([^)]+)\)\s*scale\(([^)]+)\)/.exec(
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


class Pane {

  constructor(parent_element) {

    console.log("setup Pane...");
    console.log(`parent = ${parent_element}`)
    this.parent_element = parent_element;

    this.svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    this.canvasGroup = document.createElementNS("http://www.w3.org/2000/svg", "g");
    this.canvasGroup.setAttribute("transform", "translate(0.0,0.0) scale(1.0)");

    this.svg.appendChild(this.canvasGroup);

    this.parent_element.replaceChildren();
    this.parent_element.appendChild(this.svg);
  }
 
  center(targetWidth) {
    const svgWidth = this.svg.clientWidth;
    const svgHeight = this.svg.clientHeight;

    const scale = svgWidth / targetWidth;

    // Center the canvasGroup at the middle of the screen
    const offsetX = svgWidth / 2;
    const offsetY = svgHeight / 2;

    this.canvasGroup.setAttribute(
      "transform",
      `translate(${offsetX},${offsetY}) scale(${scale})`,
    );
  }

  setup_event_handlers(evt_grab, evt_drag, evt_drop) {

    let selectedNode = null;
    let dragStartScreen = null;
    let nodeStartPos = null;
    let panStart = null;

    let pane_wrap = this.parent_element;
    let canvasGroup = this.canvasGroup;

    // --- Dragging Nodes ---
    function onMouseDown(e) {
        const node = e.target.closest(".draggable");
        if (node) {
            dragStartScreen = { x: e.clientX, y: e.clientY };
            evt_grab( node );

            window.addEventListener("mousemove", onMouseMoveNode);
            window.addEventListener("mouseup", onMouseUpNode);
        } else {
            panStart = { x: e.clientX, y: e.clientY };
            pane_wrap.style.cursor = "grabbing";
            window.addEventListener("mousemove", onPanMove);
            window.addEventListener("mouseup", endPan);
        }
    }

    function onMouseMoveNode(e) {
      const diff = new Vec2( e.clientX - dragStartScreen.x, e.clientY - dragStartScreen.y );
      const scale = getCanvasScale(canvasGroup);
      evt_drag( diff.mul(1.0 / scale) );
    }

    function onMouseUpNode(e) {
      evt_drop();
      window.removeEventListener("mousemove", onMouseMoveNode);
      window.removeEventListener("mouseup", onMouseUpNode);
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
      pane_wrap.style.cursor = "grab";
      window.removeEventListener("mousemove", onPanMove);
      window.removeEventListener("mouseup", endPan);
    }

    this.svg.addEventListener("mousedown", onMouseDown);


    
    // --- Zoom ---
    let svg = this.svg;
    this.svg.addEventListener("wheel", (e) => {
      e.preventDefault();

      const zoomIntensity = 0.1;
      const { tx, ty, scale } = getCanvasTransform(canvasGroup);

      const pt = svg.createSVGPoint();
      pt.x = e.clientX;
      pt.y = e.clientY;

      const cursorpt = pt.matrixTransform(this.svg.getScreenCTM().inverse());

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
    });

  }
}
