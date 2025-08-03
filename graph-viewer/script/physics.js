let node_data = [];
let layout_info = [];

let base_url = "/ldmc/ji0taPhi";

function reset_graph() {
  document.getElementById("nodes").innerHTML = "";
  document.getElementById("edges").innerHTML = "";

  node_data = [];
  layout_info = [];

  graphAnimPaused = true;
  chunkId = 0;
  stepId = 0;
  chunkOff = 0;

  fetchGraphStatus(currentRequestId);

  document.getElementById("play-pause-button").innerHTML = "⏵";
  document.getElementById("play-pause-button").classList.remove("clicked");
}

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

    let m1 = node_data[sourceId].mass;
    let m2 = node_data[targetId].mass;

    let direction = {
      x: diff.x / dist,
      y: diff.y / dist,
    };

    if (dist_sq != 0.0) {
      let force_abs = (dist_sq - 1.0e4) / (sigmoid(0.3 * (m1 + m2)) * 100.0);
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
        if (dist_sq < 20000000) {
          let dist = Math.sqrt(dist_sq);
          let direction = {
            x: diff.x / dist,
            y: diff.y / dist,
          };

          let m1 = node_data[i].mass;
          let m2 = node_data[j].mass;
          if (dist_sq != 0.0) {
            let force_abs = (sigmoid(0.7 * m1 * m2) * 6.0e9) / dist_sq;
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
      Math.max(node_data[i].acc.x, -10000.0),
      10000.0,
    );
    node_data[i].acc.y = Math.min(
      Math.max(node_data[i].acc.y, -10000.0),
      10000.0,
    );

    nodes[i].setAttribute("data-acc-x", node_data[i].acc.x);
    nodes[i].setAttribute("data-acc-y", node_data[i].acc.y);
    setNodePosition(nodes[i], node_data[i].pos.x, node_data[i].pos.y);
  }
}

let currentSearchState = null;

let last_result = null;

function setSearchState(graph) {
  currentSearchState = graph;

  let status = "unknown status";
  if (graph == null) {
    status = "Click ◎ to search for morphism path...";
    document.getElementById("text-search-result").classList.add("suggestion");
    document.getElementById("text-search-result").innerHTML = status;
    last_result = "waitForRequest";

    graphAnimPaused = true;

    document.getElementById("text-anim-count").innerHTML = `Time: --/--`;
  } else {
    document
      .getElementById("text-search-result")
      .classList.remove("suggestion");
    if (graph.result != last_result) {
      if (graph.result === "Success") {
        enable_codegen();
        status = '<div class="checkmark">✔</div> found morphism path';
      }
      if (graph.result === "Aborted") {
        status =
          '<div class="aborted" style="font-weight:bold;">🗙</div> aborted';
      }
      if (graph.result === "Timeout") {
        status =
          '<div class="aborted" style="font-weight:bold;">🗙</div> timeout reached';
      }
      if (graph.result === "Failed") {
        status =
          '<div class="aborted" style="font-weight:bold;">🗙</div> no morphism path found';
      }
      if (graph.result === "Searching") {
        status =
          '<div class="loader status"></div>\
      <button name="cancel" onclick="abortRequest(currentRequestId);">Abort</button>';
      }
      last_result = graph.result;
      document.getElementById("text-search-result").innerHTML = status;
    }

    document.getElementById("text-anim-count").innerHTML =
      `Time: ${stepId}/${graph.n_steps + 1}`;
  }
}

async function fetchGraphStatus(reqId) {
  if (reqId) {
    graphStatus = await fetch(`${base_url}/morphism-graph/${reqId}`).then(
      (response) => response.json(),
    );
    setSearchState(graphStatus);
    return graphStatus;
  }
}

let graphAnimPaused = false;
let chunkId = 0;
let stepId = 0;
let chunkOff = 0;

async function loadGraphFromRequest(reqId) {
  document.getElementById("play-pause-button").innerHTML = "⏸";
  document.getElementById("play-pause-button").classList.add("clicked");

  await sleep(250);
  graph = await fetchGraphStatus(reqId);

  graphAnimPaused = false;
  while (stepId < graph.n_steps || graph.result === "Searching") {
    console.log("try to get chunk ... ");

    if (chunkOff == 15) {
      chunkOff = 0;
      chunkId++;
    }

    if (chunkId < graph.n_chunks) {
      let chunk = await fetch(
        `${base_url}/morphism-graph/${reqId}/${chunkId}`,
      ).then((response) => response.json());

      if (!chunk) {
        // wait for chunk to be ready
        await sleep(250);
        continue;
      }

      console.log(`got chunk ${chunkId}..`);
      while (chunkOff < chunk.edges.length) {
        if (graphAnimPaused) {
          return;
        }

        console.log(`add step ${stepId}`);
        let n = chunk.edges[chunkOff];

        if (n.Expand) {
          for (let j = 0; j < n.Expand.children.length; j++) {
            let c = n.Expand.children[j];
            let nodeId = add_type_and_morph(
              n.Expand.predId,
              c.morphname,
              c.weight,
              c.base,
              c.target_dim,
              c.target,
              c.sigma,
              c.psi,
              n.Expand.children.length,
              c.expand_info,
            );

            node_info[nodeId] = c.ctx_info;
            document.getElementById(`node-${nodeId}`).onclick = function () {
              show_node_info(nodeId);
            };
          }
        }

        if (n.Visit) {
          highlight_path_from(2 * parseInt(n.Visit));
        }

        stepId++;
        chunkOff++;
        document.getElementById("text-anim-count").innerHTML =
          `Time: ${stepId}/${graph.n_steps + 1}`;

        await sleep(250);
      }
    } else {
      // wait for chunk to be ready
      await sleep(250);
    }

    graph = await fetchGraphStatus(reqId);
  }

  document.getElementById("play-pause-button").innerHTML = "⏵";
  document.getElementById("play-pause-button").classList.remove("clicked");
  graphAnimPaused = true;

  console.log("finished graph buildup sucessfully");
}

currentRequestId = null;

function abortRequest(reqId) {
  var xhr = new XMLHttpRequest();
  xhr.open("POST", `${base_url}/abort/${reqId}`);
  xhr.onload = function (event) {};
  var formData = new FormData(document.getElementById("morph-form"));

  xhr.send();

  fetchGraphStatus(reqId);
}

function submitSearchRequest() {
  reset_graph();
  centerPane(curpane, 16000.0);

  var xhr = new XMLHttpRequest();
  xhr.open("POST", `${base_url}/request-morphism`);
  xhr.onload = function (event) {
    currentRequestId = parseInt(event.target.response);
    console.log(`got request ${currentRequestId}`);
    loadGraphFromRequest(currentRequestId);
  };
  // or onerror, onabort
  var formData = new FormData(document.getElementById("morph-form"));
  xhr.send(formData);
}

document.addEventListener("DOMContentLoaded", async function () {
  document
    .getElementById("base-refresh-button")
    .addEventListener("click", function () {
      console.log("Request Morphism Base Refresh ...");
      var xhr = new XMLHttpRequest();
      xhr.open("POST", `${base_url}/refresh-morphismbase`, true);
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

    if (physicsActive) {
      updatePhysics(curpane, delta_t);
    }
    updateAllEdges();
  }, 16);
});

function disable_codegen() {
  document.getElementById("code-gen").classList.add("greyed-out");
  document.getElementById("get-code-button").setAttribute("disabled", "true");
}

function enable_codegen() {
  document.getElementById("code-gen").classList.remove("greyed-out");
  document.getElementById("get-code-button").removeAttribute("disabled");
}

function get_code() {
  var xhr = new XMLHttpRequest();
  xhr.open("GET", `${base_url}/get-code/${currentRequestId}`);
  xhr.onload = function (event) {
    document.getElementById("code-preview").style.display = "block";
    document.getElementById("code-content").innerHTML = event.target.response;
    document.getElementById("code-caption").innerHTML =
      currentSearchState.morph_decl;

    document.getElementById("code-content").dataset.highlighted = "";
    hljs.highlightAll();
  };
  xhr.send();
}
