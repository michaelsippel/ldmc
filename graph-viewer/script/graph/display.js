
class NodeFactory {
  constructor(g) {
    this.current_graph = g;
    this.next_node_id = 0;
    this.layout_info = [];
  }

  make_node(pos, predId, node_contents, direction, mass, expansion_info) {
    let nodeId = this.next_node_id;
    this.next_node_id += 1;

    this.layout_info[nodeId] = direction;

    let nod = new GraphNode(nodeId, new Vec2(pos.x, pos.y));
    nod.mass = mass;

    const groupElement = document.createElementNS(
      "http://www.w3.org/2000/svg",
      "g",
    );
    //groupElement.setAttribute("id", `node-${nodeId}`);
    groupElement.classList.add("node");
    groupElement.classList.add("draggable");
    groupElement.setAttribute("node-id", nodeId);

    node_contents.forEach((c) => {
      groupElement.appendChild(c);
    });

    console.log(expansion_info);
    if (expansion_info != "Explore") {
      groupElement.classList.add("canceled-node");
    }

    nod.dom_element = groupElement;
    nod.update_dom_position();

    return nod;
  }

  make_type_node (pos, predId, base, target_dim, target, expansion_info) {
    let contents = [];
    let y = Math.sqrt(target_dim.width * target_dim.height);
    let mass = 6.0 * sigmoid(y / 100.0);

    let direction = null;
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
      direction = this.layout_info[predId];
    }

    const target_node = document.createElementNS(
      "http://www.w3.org/2000/svg",
      "g",
    );
    target_node.innerHTML = target;
    target_node.setAttribute(
      "transform",
      ` scale(5.0) translate(0, ${0.5 * target_dim.height})`,
    );

    contents.push(target_node);

    return this.make_node(pos, predId, contents, direction, mass, expansion_info);
  }

  make_morph_node(
    pos,
    predId,
    morphname,
    weight,
    sigma,
    psi,
    expansion_info,
  ) {
    let contents = [];
    let direction = this.layout_info[predId];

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
      contents.push(psiText);
    }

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

    return this.make_node(pos, predId, contents, direction, mass, expansion_info);
  }


  make_type_and_morph(
    pred_vizId,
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
    if (pred_vizId != null) {
      let predPos = this.current_graph.nodes[pred_vizId].position;
      let dist = 200.0;

      let path_depth = 0;
/*
      {
        // count path length
        let cnid = pred_vizId;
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
*/
      console.log(`path len = ${path_depth}`);

      let angle_width = (2.0 * Math.PI) / (0.5 * (2 + path_depth));
      let angle = this.layout_info[pred_vizId] - 0.5 * angle_width;
      this.layout_info[pred_vizId] += angle_width / expansion_size;
      let morph_pos = {
        x: predPos.x + dist * Math.cos(angle),
        y: predPos.y + dist * Math.sin(angle),
      };
      let target_pos = {
        x: predPos.x + 2 * dist * Math.cos(angle),
        y: predPos.y + 2 * dist * Math.sin(angle),
      };

      let m_nod = this.make_morph_node(
        morph_pos,
        pred_vizId,
        morphname,
        weight,
        sigma,
        psi,
        expansion_info,
      );
      this.layout_info[m_nod.id] = angle;

      this.current_graph.add_node(m_nod);
      this.current_graph.add_edge(pred_vizId, m_nod.id);
      
      let t_nod = this.make_type_node(
        target_pos,
        m_nod.id,
        base,
        target_dim,
        target,
        expansion_info,
      );

      this.current_graph.add_node(t_nod);
      this.current_graph.add_edge(m_nod.id, t_nod.id);

    } else {
      let s_nod = this.make_type_node(
        { x: 0, y: 0 },
        null,
        base,
        target_dim,
        target,
        expansion_info,
      );

      this.current_graph.add_node(s_nod);
    }
  }

  expand_node(parent_id, expand) {
    for (let j = 0; j < expand.children.length; j++) {
      let c = expand.children[j];

      this.make_type_and_morph(
        parent_id,
        c.morphname,
        c.weight,
        c.base,
        c.target_dim,
        c.target,
        c.sigma,
        c.psi,
        expand.children.length,
        c.expand_info,
      );
    }
  }
}
