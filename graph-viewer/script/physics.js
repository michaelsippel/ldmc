let node_data = [];
let layout_info = [];

function init_node_data_from_pane(pane) {
  let nodes = pane.querySelectorAll(".node");
  nodes.forEach((node) => {
    node_data.push({
      pos: getNodePosition(node),
      acc: {
        x: parseFloat(node.getAttribute("data-acc-x")),
        y: parseFloat(node.getAttribute("data-acc-y")),
      },
    });
  });
}

function updatePhysics(pane, delta_t) {
  const nodes = pane.querySelectorAll(".node");
  const edges = pane.querySelectorAll(".edge");

  // attracting force from edges
  edges.forEach((line) => {
    const sourceId = line.getAttribute("data-source");
    const targetId = line.getAttribute("data-target");
    const source = document.getElementById(`node-${sourceId}`);
    const target = document.getElementById(`node-${targetId}`);

    if (!source || !target) return;

    const sourceParentPos = getNodePosition(source.parentNode);
    const targetParentPos = getNodePosition(target.parentNode);
    const sourcePos = getNodePosition(source);
    const targetPos = getNodePosition(target);

    const x1 = sourceParentPos.x + sourcePos.x;
    const y1 = sourceParentPos.y + sourcePos.y;
    const x2 = targetParentPos.x + targetPos.x;
    const y2 = targetParentPos.y + targetPos.y;

    let diff = {
      x: x1 - x2,
      y: y1 - y2,
    };
    let dist_sq = diff.x * diff.x + diff.y * diff.y;
    let dist = Math.sqrt(dist_sq);

    let direction = {
      x: diff.x / dist,
      y: diff.y / dist,
    };

    if (dist_sq != 0.0) {
      let force_abs = (dist_sq - 1.0e4) / 200.0;
      let force = {
        x: force_abs * direction.x,
        y: force_abs * direction.y,
      };

      node_data[sourceId].acc.x -= force.x * delta_t;
      node_data[sourceId].acc.y -= force.y * delta_t;
      node_data[targetId].acc.x += force.x * delta_t;
      node_data[targetId].acc.y += force.y * delta_t;
    }
  });

  // repelling force between nodes
  for (let i = 0; i < node_data.length; i++) {
    let force = { x: 0, y: 0 };
    for (let j = 0; j < node_data.length; j++) {
      if (i != j) {
        let diff = {
          x: node_data[i].pos.x - node_data[j].pos.x,
          y: node_data[i].pos.y - node_data[j].pos.y,
        };
        let dist_sq = diff.x * diff.x + diff.y * diff.y;
        if (dist_sq < 2000000) {
          let dist = Math.sqrt(dist_sq);
          let direction = {
            x: diff.x / dist,
            y: diff.y / dist,
          };

          if (dist_sq != 0.0) {
            let force_abs = 2.0e9 / dist_sq;
            force.x += force_abs * direction.x;
            force.y += force_abs * direction.y;
          }
        }
      }
    }

    node_data[i].pos.x += node_data[i].acc.x * delta_t;
    node_data[i].pos.y += node_data[i].acc.y * delta_t;

    node_data[i].acc.x += force.x * delta_t;
    node_data[i].acc.y += force.y * delta_t;

    let damping2 = 12.0;
    node_data[i].acc.x -= node_data[i].acc.x * damping2 * delta_t;
    node_data[i].acc.y -= node_data[i].acc.y * damping2 * delta_t;

    // limit acceleration to avoid glitches
    node_data[i].acc.x = Math.min(
      Math.max(node_data[i].acc.x, -100000.0),
      100000.0,
    );
    node_data[i].acc.y = Math.min(
      Math.max(node_data[i].acc.y, -100000.0),
      100000.0,
    );

    nodes[i].setAttribute("data-acc-x", node_data[i].acc.x);
    nodes[i].setAttribute("data-acc-y", node_data[i].acc.y);
    setNodePosition(nodes[i], node_data[i].pos.x, node_data[i].pos.y);
  }
}
function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function setSearchState(graph) {
  if (graph.result === "Success") {
    enable_codegen();
    status = '<div class="checkmark">✔</div> found morphism path';
  }
  if (graph.result === "Aborted") {
    status = '<div class="aborted" style="font-weight:bold;">🗙</div> Aborted';
  }
  if (graph.result === "Failed") {
    status =
      '<div class="aborted" style="font-weight:bold;">🗙</div> no morphism path found';
  }
  if (graph.result === "Searching") {
    status =
      '<div class="loader status"></div>\
      <form method="post" action="/cancel">\
        <button name="cancel">Abort</button>\
      </form>';
  }
  document.getElementById("text-search-result").innerHTML = status;
}

document.addEventListener("DOMContentLoaded", async function () {
  document
    .getElementById("base-refresh-button")
    .addEventListener("click", function () {
      console.log("Request Morphism Base Refresh ...");
      var xhr = new XMLHttpRequest();
      xhr.open("POST", "/refresh-morphismbase", true);
      xhr.setRequestHeader("Content-Type", "application/json");
      xhr.send();
    });

  console.log("start physics loop..");

  elapsed_since = performance.now();
  curpane = document.getElementById("search-main");

  init_node_data_from_pane(curpane);
  disable_codegen();

  document.getElementById("morphdecl").addEventListener("change", function () {
    disable_codegen();
  });

  setInterval(function () {
    let now = performance.now();
    let delta_t = (now - elapsed_since) / 1000.0;
    //console.log(delta_t);
    elapsed_since = now;

    updatePhysics(curpane, delta_t);
    updateAllEdges();
  }, 16);

  //add_type_node({ x: 0.0, y: 0.0 }, null);
  let i = 0;

  let graph = await fetch("/graph.json").then((response) => response.json());
  setSearchState(graph);
  let search_history = graph.edges;
  document.getElementById("morphdecl").innerHTML = graph.morph_decl;

  centerPane(curpane, 10000.0);

  while (search_history.length < 1000 && i < search_history.length) {
    while (i < search_history.length) {
      if (i % 15 == 0 && search_history.length < 1000) {
        graph = await fetch("/graph.json").then((response) => response.json());
        search_history = graph.edges;
        setSearchState(graph);
      }

      if (search_history.length >= 1000) {
        document.getElementById("text-search-result").innerHTML =
          '<div class="aborted" style="font-weight:bold;">🗙</div> — retrieval stopped, graph too large\
          <form method="post" action="/cancel">\
            <button name="cancel">Abort</button>\
          </form>';
      }

      let n = search_history[i++];

      if (n.Expand) {
        for (var j in n.Expand.children) {
          let c = n.Expand.children[j];
          let nodeId = add_type_and_morph(
            n.Expand.predId,
            c.morphname,
            c.weight,
            c.base,
            c.target,
            c.sigma,
            c.psi,
          );
        }
      }

      if (n.Visit) {
        highlight_path_from(2 * parseInt(n.Visit));
      }

      document.getElementById("text-anim-count").innerHTML =
        `Time: ${i}/${search_history.length}`;

      await sleep(250);
    }

    await sleep(250);
    graph = await fetch("/graph.json").then((response) => response.json());
    search_history = graph.edges;
    setSearchState(graph);
  }
});

function disable_codegen() {
  document.getElementById("code-gen").classList.add("greyed-out");
  document.getElementById("get-code-button").setAttribute("disabled", "true");
}

function enable_codegen() {
  document.getElementById("code-gen").classList.remove("greyed-out");
  document.getElementById("get-code-button").removeAttribute("disabled");
}
