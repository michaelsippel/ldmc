// recalculate edges according to node positions
function updateAllEdges() {
  const edges = document.querySelectorAll(".edge");
  edges.forEach((line) => {
    const sourceId = line.getAttribute("data-source");
    const targetId = line.getAttribute("data-target");
    const source = document.getElementById(`node-${sourceId}`);
    const target = document.getElementById(`node-${targetId}`);

    if (!source || !target) return;

    const sourceParentPos = parseTranslate(
      source.parentNode.getAttribute("transform"),
    );
    const targetParentPos = parseTranslate(
      target.parentNode.getAttribute("transform"),
    );
    const sourcePos = parseTranslate(source.getAttribute("transform"));
    const targetPos = parseTranslate(target.getAttribute("transform"));

    const offsetX = 200;
    const offsetY = 60;

    const x1 = sourceParentPos.x + sourcePos.x; // + 390;
    const y1 = sourceParentPos.y + sourcePos.y; // + 80;
    const x2 = targetParentPos.x + targetPos.x; // + 10;
    const y2 = targetParentPos.y + targetPos.y; // + 50;

    // Set edge line position
    line.setAttribute("x1", x1);
    line.setAttribute("y1", y1);
    line.setAttribute("x2", x2);
    line.setAttribute("y2", y2);
  });
}
/*
// --- Search Animation ---

let currentFrameIndex = 0;
let playing = false;

function updateAnim(paneid) {
  const animFrames = document.querySelectorAll(".anim-frame");
  const arrows = document.querySelectorAll("line.arrow");

  // compute all nodes of the current best path
  // show/hide nodes
  animFrames.forEach((frame, i) => {
    frame.classList.remove("solution");
    idx = frame.getAttribute("data-anim-frame");
    if (idx <= currentFrameIndex) {
      frame.style.display = "block";
    } else {
      frame.style.display = "none";
    }
  });

  let n = currentFrameIndex;

  // highlight current solution
  while (n) {
    animFrames.forEach((frame, i) => {
      idx = parseInt(frame.getAttribute("data-anim-frame"));
      if (idx == n) {
        frame.classList.add("solution");
      }
    });

    let old_n = n;
    n = null;
    for (let arrow of arrows) {
      idx = parseInt(arrow.getAttribute("data-anim-frame"));
      if (idx == old_n) {
        let sourceId = arrow.getAttribute("data-source");
        let source = document.getElementById(sourceId);
        if (source) {
          n = source.getAttribute("data-anim-frame");
        }
        break;
      }
    }
  }

  document.getElementById(`${paneid}-frame-slider`).value =
    currentFrameIndex + 1;
}

function startPlayback(paneid) {
  const sliderMax = parseInt(
    document.getElementById(`${paneid}-frame-slider`).max,
  );
  const n_frames = sliderMax - 1;

  playing = true;
  playIntervalId = setInterval(() => {
    currentFrameIndex = currentFrameIndex + 1;

    if (currentFrameIndex < sliderMax) {
      updateAnim(paneid);
    } else {
      pausePlayback(paneid);
    }
  }, 1000 / 16);

  document.getElementById(`${paneid}-play-pause-button`).textContent = "⏸";
}

function pausePlayback(paneid) {
  playing = false;
  clearInterval(playIntervalId);
  document.getElementById(`${paneid}-play-pause-button`).textContent = "⏵";
}
*/

function add_type_and_morph(
  predId,
  morphname,
  weight,
  base,
  target,
  sigma,
  psi,
) {
  if (predId != null) {
    predId = 2 * parseInt(predId);
    let predPos = node_data[predId].pos;

    let dist = 250.0;
    let angle = layout_info[predId];
    layout_info[predId] += (2 * Math.PI * 30.0) / 360.0;
    let morph_pos = {
      x: predPos.x + dist * Math.cos(angle),
      y: predPos.y + dist * Math.sin(angle),
    };
    let target_pos = {
      x: predPos.x + 2 * dist * Math.cos(angle),
      y: predPos.y + 2 * dist * Math.sin(angle),
    };

    let mId = add_morph_node(morph_pos, predId, morphname, weight, sigma, psi);
    return add_type_node(target_pos, mId, base, target);
  } else {
    return add_type_node({ x: 0, y: 0 }, null, base, target);
  }
}

function add_type_node(pos, predId, base, target, prev_angle) {
  contents = [];

  const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  rect.setAttribute("width", 600);
  rect.setAttribute("height", 300);
  rect.classList.add("node-bg");
  rect.classList.add(`node-base-${base}`);
  rect.setAttribute("transform", "translate(-300.0, -150.0)");

  if (predId == null) {
    rect.classList.add("start-node");

    const start_bg = document.createElementNS(
      "http://www.w3.org/2000/svg",
      "rect",
    );
    start_bg.setAttribute("width", 700);
    start_bg.setAttribute("height", 400);
    start_bg.classList.add("node-bg");
    start_bg.classList.add(`node-base-${base}`);
    start_bg.setAttribute("transform", "translate(-350.0, -200.0)");
    contents.push(start_bg);
  }

  contents.push(rect);

  const target_node = document.createElementNS(
    "http://www.w3.org/2000/svg",
    "text",
  );
  target_node.innerHTML = target;
  target_node.setAttribute("dominant-baseline", "middle");
  target_node.setAttribute("text-anchor", "middle");

  contents.push(target_node);

  return add_node(pos, predId, contents);
}

function add_morph_node(pos, predId, morphname, weight, sigma, psi) {
  let contents = [];

  const circle = document.createElementNS(
    "http://www.w3.org/2000/svg",
    "circle",
  );
  circle.setAttribute("r", 20 + 600.0 * (1.0 - sigmoid(weight / 25.0)));
  if (morphname === "transfer") {
    circle.classList.add("node-bg-transfer");
  } else {
    circle.classList.add("node-bg-morph");
  }

  contents.push(circle);

  const weightText = document.createElementNS(
    "http://www.w3.org/2000/svg",
    "text",
  );
  weightText.innerHTML = `${weight}`;
  weightText.classList.add("cost-stat");
  weightText.setAttribute("dominant-baseline", "middle");
  weightText.setAttribute("text-anchor", "middle");

  contents.push(weightText);

  const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
  text.innerHTML = morphname;
  text.classList.add("morph-edge-label");
  text.setAttribute("transform", "translate(0.0, -150.0)");
  text.setAttribute("dominant-baseline", "middle");
  text.setAttribute("text-anchor", "middle");

  contents.push(text);

  if (psi != null && psi != "") {
    const psiText = document.createElementNS(
      "http://www.w3.org/2000/svg",
      "text",
    );
    psiText.innerHTML = psi;
    psiText.classList.add("cost-stat");
    psiText.setAttribute("transform", "translate(0.0, -250.0)");
    psiText.setAttribute("dominant-baseline", "middle");
    psiText.setAttribute("text-anchor", "middle");

    contents.push(psiText);
  }

  if (sigma != null && sigma != "") {
    const sigmaText = document.createElementNS(
      "http://www.w3.org/2000/svg",
      "text",
    );
    sigmaText.innerHTML = sigma;
    sigmaText.classList.add("cost-stat");
    sigmaText.setAttribute("transform", "translate(0.0, 200.0)");
    sigmaText.setAttribute("dominant-baseline", "middle");
    sigmaText.setAttribute("text-anchor", "middle");

    contents.push(sigmaText);
  }

  return add_node(pos, predId, contents, Math.PI);
}

function add_node(pos, predId, node_contents, direction) {
  let nodeId = node_data.length;
  layout_info[nodeId] = 0.0;
  node_data.push({
    pos: pos,
    acc: { x: 0, y: 0 },
  });

  let nodes = document.getElementById("nodes");
  let edges = document.getElementById("edges");

  const groupElement = document.createElementNS(
    "http://www.w3.org/2000/svg",
    "g",
  );
  groupElement.setAttribute("id", `node-${nodeId}`);
  groupElement.classList.add("node");
  groupElement.classList.add("draggable");
  groupElement.setAttribute("transform", `translate(${pos.x}, ${pos.y})`);
  groupElement.setAttribute("data-acc-x", 0);
  groupElement.setAttribute("data-acc-y", 0);
  node_contents.forEach((c) => {
    groupElement.appendChild(c);
  });

  nodes.appendChild(groupElement);

  if (predId != null) {
    const line = document.createElementNS("http://www.w3.org/2000/svg", "line");
    line.classList.add("arrow");
    line.classList.add("edge");
    line.setAttribute("data-source", predId);
    line.setAttribute("data-target", nodeId);

    edges.appendChild(line);
    updateAllEdges();
  }

  return nodeId;
}
function sigmoid(x) {
  return 1 / (1 + Math.exp(-x));
}
function highlight_path_from(nodeId) {
  const edges = document.querySelectorAll(".edge");

  edges.forEach((edge) => edge.classList.remove("solution"));

  // get predecessor
  let path = [];
  let cur_id = nodeId;
  while (cur_id != null) {
    path.push(cur_id);

    let found = false;
    for (let i = 0; i < edges.length; i++) {
      const sourceId = parseInt(edges[i].getAttribute("data-source"));
      const targetId = parseInt(edges[i].getAttribute("data-target"));
      if (targetId == cur_id) {
        cur_id = sourceId;

        edges[i].classList.add("solution");

        let w = edges[i].getAttribute("data-visitCount");
        if (w == null) {
          w = 1;
        } else {
          w = parseInt(w) + 1;
        }
        edges[i].setAttribute("data-visitCount", w);
        edges[i].style.strokeWidth = 52 * sigmoid(0.4 * w);

        found = true;
        break;
      }
    }
    if (!found) {
      cur_id = null;
    }
  }

  console.log("found path");
  console.log(path);

  document.querySelectorAll(".node").forEach((node) => {
    node.classList.remove("solution");
  });
  path.forEach((nodeId) => {
    document.getElementById(`node-${nodeId}`).classList.add("solution");
  });
}
