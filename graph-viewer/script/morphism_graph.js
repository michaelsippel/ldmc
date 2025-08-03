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
    const sourcePos = node_data[sourceId].pos;
    const targetPos = node_data[targetId].pos;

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

function add_type_and_morph(
  predId,
  morphname,
  weight,
  base,
  target_dim,
  target,
  sigma,
  psi,
  expansion_size,
  expansion_info,
) {
  if (predId != null) {
    predId = 2 * parseInt(predId);
    let predPos = node_data[predId].pos;

    let dist = 200.0;

    let path_depth = 0;

    {
      // count path length
      let cnid = predId;
      let edges = document.querySelectorAll(".edge");
      while (cnid != null && path_depth < 7) {
        let found = false;
        for (let i = 0; i < edges.length; i++) {
          let sourceId = parseInt(edges[i].getAttribute("data-source"));
          let targetId = parseInt(edges[i].getAttribute("data-target"));
          if (targetId === cnid) {
            path_depth += 1;

            found = true;
            cnid = sourceId;
            // read out current angle
            let angle = 0.0;
            if (node_data[targetId].x == node_data[sourceId].x) {
              if (node_data[targetId].y > node_data[sourceId].y) {
                angle = 0.5 * Math.PI;
              } else {
                angle = -0.5 * Math.PI;
              }
            } else {
              angle = Math.atan(
                (node_data[targetId].y - node_data[sourceId].y) /
                  (node_data[targetId].x - node_data[sourceId].x),
              );
            }
            layout_info[cnid] = angle;
            break;
          }
        }

        if (!found) {
          break;
        }
      }
    }

    console.log(`path len = ${path_depth}`);

    let angle_width = (2.0 * Math.PI) / (0.5 * (2 + path_depth));
    let angle = layout_info[predId] - 0.5 * angle_width;
    layout_info[predId] += angle_width / expansion_size;
    let morph_pos = {
      x: predPos.x + dist * Math.cos(angle),
      y: predPos.y + dist * Math.sin(angle),
    };
    let target_pos = {
      x: predPos.x + 2 * dist * Math.cos(angle),
      y: predPos.y + 2 * dist * Math.sin(angle),
    };

    let mId = add_morph_node(
      morph_pos,
      predId,
      morphname,
      weight,
      sigma,
      psi,
      expansion_info,
    );
    layout_info[mId] = angle;
    return add_type_node(
      target_pos,
      mId,
      base,
      target_dim,
      target,
      expansion_info,
    );
  } else {
    return add_type_node(
      { x: 0, y: 0 },
      null,
      base,
      target_dim,
      target,
      expansion_info,
    );
  }
}

function add_type_node(pos, predId, base, target_dim, target, expansion_info) {
  contents = [];
  let y = Math.sqrt(target_dim.width * target_dim.height);
  let mass = 6.0 * sigmoid(y / 100.0);

  direction = null;
  if (predId == null) {
    direction = 3.5;
    let bg_width = target_dim.width + 10;
    let bg_height = target_dim.height + 10;

    let xoff = -0.5 * bg_width;
    let yoff = -0.5 * bg_height;

    const start_bg = document.createElementNS(
      "http://www.w3.org/2000/svg",
      "rect",
    );
    start_bg.setAttribute("width", bg_width);
    start_bg.setAttribute("height", bg_height);
    start_bg.classList.add("node-bg");
    start_bg.classList.add("start-node");
    start_bg.classList.add(`node-base-${base}`);
    start_bg.setAttribute(
      "transform",
      `scale(5.0) translate(${xoff}, ${yoff})`,
    );
    contents.push(start_bg);
  } else {
    direction = layout_info[predId];
  }
  /*
  const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  rect.setAttribute("width", 600);
  rect.setAttribute("height", 300);
  rect.classList.add("node-bg");
  rect.classList.add(`node-base-${base}`);
  rect.setAttribute("transform", "translate(-300.0, -150.0)");
  contents.push(rect);
  */

  const target_node = document.createElementNS(
    "http://www.w3.org/2000/svg",
    "g",
  );
  target_node.innerHTML = target;
  target_node.setAttribute(
    "transform",
    `scale(5.0) translate(0, ${0.5 * target_dim.height})`,
  );
  /*
  target_node.setAttribute("dominant-baseline", "middle");
  target_node.setAttribute("text-anchor", "middle");
  */

  contents.push(target_node);

  return add_node(pos, predId, contents, direction, mass, expansion_info);
}

function add_morph_node(
  pos,
  predId,
  morphname,
  weight,
  sigma,
  psi,
  expansion_info,
) {
  let contents = [];

  let direction = layout_info[predId];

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

  if (psi != null && psi != "") {
    const psiText = document.createElementNS("http://www.w3.org/2000/svg", "g");
    psiText.innerHTML = psi;
    psiText.setAttribute("transform", "translate(0.0, -250.0) scale(4.0)");
    psiText.classList.add("halo");
    /*
    psiText.setAttribute("dominant-baseline", "middle");
    psiText.setAttribute("text-anchor", "middle");
    */

    contents.push(psiText);
  }
  /*
  if (sigma != null && sigma != "") {
    const sigmaText = document.createElementNS(
      "http://www.w3.org/2000/svg",
      "text",
    );
    sigmaText.innerHTML = sigma;
    sigmaText.classList.add("cost-stat");
    sigmaText.setAttribute("transform", "translate(0.0, 300.0)");
    sigmaText.setAttribute("dominant-baseline", "middle");
    sigmaText.setAttribute("text-anchor", "middle");

    contents.push(sigmaText);
  }
*/
  const morphname_text = document.createElementNS(
    "http://www.w3.org/2000/svg",
    "text",
  );
  morphname_text.innerHTML = morphname;
  morphname_text.classList.add("morph-edge-label");
  morphname_text.setAttribute("transform", "translate(0.0, -150.0)");
  morphname_text.setAttribute("dominant-baseline", "middle");
  morphname_text.setAttribute("text-anchor", "middle");

  contents.push(morphname_text);

  let mass = 0.7;

  return add_node(pos, predId, contents, direction, mass, expansion_info);
}

function add_node(pos, predId, node_contents, direction, mass, expansion_info) {
  let nodeId = node_data.length;
  layout_info[nodeId] = direction;
  node_data.push({
    pos: pos,
    acc: { x: 0, y: 0 },
    mass: mass,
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

  console.log(expansion_info);
  if (expansion_info != "Explore") {
    groupElement.classList.add("canceled-node");
  }

  nodes.appendChild(groupElement);

  if (predId != null) {
    const line = document.createElementNS("http://www.w3.org/2000/svg", "line");
    line.classList.add("arrow");
    line.classList.add("edge");
    line.setAttribute("data-source", predId);
    line.setAttribute("data-target", nodeId);

    console.log(expansion_info);
    if (expansion_info != "Explore") {
      line.classList.add("canceled-node");
    }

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

      node_data[sourceId].mass += 0.5;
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
