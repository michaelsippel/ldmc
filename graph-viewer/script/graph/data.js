
class Vec2 {
    constructor(x,y) {
        this.x = x;
        this.y = y;
    }

    add(other) {
        return new Vec2(this.x + other.x, this.y + other.y);
    }

    sub(other) {
        return new Vec2(this.x - other.x, this.y - other.y);
    }

    mul(a) {
        return new Vec2(a * this.x, a * this.y);
    }
}

class GraphEdge {
    constructor(src,dst) {
        this.src = src;
        this.dst = dst;
        this.dom_element = document.createElementNS("http://www.w3.org/2000/svg", "line");
        this.dom_element.classList.add("arrow");
        this.dom_element.classList.add("edge");
        this.weight = 1;

        this.update_dom_position();
    }

    update_dom_position() {
        this.dom_element.setAttribute("x1", this.src.position.x);
        this.dom_element.setAttribute("y1", this.src.position.y);
        this.dom_element.setAttribute("x2", this.dst.position.x);
        this.dom_element.setAttribute("y2", this.dst.position.y);
        this.dom_element.style.strokeWidth = 52 * sigmoid(0.4 * this.weight);
    }
}

class GraphNode {
    constructor(id, pos) {
        this.id = id;
        this.position = pos;
        this.velocity = new Vec2(0.0, 0.0);
        this.mass = 30.0;
        this.neighbours = [];
        this.pred = null;
        this.dom_element = document.createElementNS("http://www.w3.org/2000/svg", "g");

        this.update_dom_position();
    }

    update_dom_position() {
        this.dom_element.setAttribute("transform", `translate(${this.position.x}, ${this.position.y})`);
    }

    expand(children) {

    }
}

class Graph {
    constructor(canvasGroup) {
        this.nodes = [];
        this.edges = [];
        this.is_playing = true;

        this.edges_dom = document.createElementNS("http://www.w3.org/2000/svg", "g");
        this.edges_dom.setAttribute("id", "edges");
        this.nodes_dom = document.createElementNS("http://www.w3.org/2000/svg", "g");
        this.nodes_dom.setAttribute("id", "nodes");

        canvasGroup.replaceChildren();
        canvasGroup.appendChild(this.edges_dom);
        canvasGroup.appendChild(this.nodes_dom);
        this.canvasGroup = canvasGroup;

        this.physics = new GraphPhysics(this);

        this.elapsed_since = performance.now();
        let g = this;
        requestAnimationFrame(function() { g.animate(); });
    }

    add_node(node) {
        this.nodes[node.id] = node;

        // add dom node to canvas
        this.nodes_dom.appendChild(node.dom_element);
    }

    add_edge(src_id, dst_id) {
        let edge = new GraphEdge(this.nodes[src_id], this.nodes[dst_id]);
        this.edges.push(edge);

        this.nodes[dst_id].pred = src_id;
        this.nodes[src_id].neighbours.push(dst_id);
        this.nodes[dst_id].neighbours.push(src_id);

        // add dom node to canvas
        this.edges_dom.appendChild(edge.dom_element);
    }

    move_node_to( nodeid, new_x, new_y ) {
        this.nodes[ nodeid ].position = new Vec2( new_x, new_y );
    }

    grab_node(node_id) {
        this.canvasGroup.style.cursor = "grabbing";
        this.grab = {
            start_pos: this.nodes[node_id].position,
            node_id: node_id
        };
    }

    drag_node( diff ) {
        if( this.grab != null ) {
            let n = this.nodes[ this.grab.node_id ];
            n.position = this.grab.start_pos.add(diff);

            if( ! this.is_playing ) {
                this.update_dom_positions();
            }
        }
    }

    drop_node() {
        this.grab = null;
        this.canvasGroup.style.cursor = "grab";
    }

    highlight_from( node_id ) {

        // clear all
        for(let i in this.nodes){
            this.nodes[i].dom_element.classList.remove("solution");
        }
        for(let i in this.edges){
            this.edges[i].dom_element.classList.remove("solution");
        }

        let n = this.nodes[node_id];
        while( n != null ) {
            n.dom_element.classList.add("solution");
            
            for( let i in this.edges ) {
                if( this.edges[i].dst.id == n.id ) {
                    this.edges[i].weight += 1.0;
                    this.edges[i].dom_element.classList.add("solution");
                }
            }

            if( n.pred != null ) {
                let pred = this.nodes[n.pred];
                n = pred;
            } else {
                n = null;
            }
        }
    }

    update_dom_positions() {
        for( let i in this.nodes ) {
            this.nodes[i].update_dom_position();
        }

        for( let i in this.edges ) {
            this.edges[i].update_dom_position();
        }
    }

    pause_physics() {
        this.is_playing = false;
    }

    resume_physics() {
        if( ! this.is_playing ) {
            this.is_playing = true;

            let g = this;
            requestAnimationFrame(function() { g.animate(); });
        }
    }

    animate() {

        let now = performance.now();
        let delta_t = (now - this.elapsed_since) / 1000.0;
        this.elapsed_since = now;

        this.update_physics(Math.min(delta_t, 0.01));
        this.update_dom_positions();

        if( this.is_playing ) {
            let g = this;
            requestAnimationFrame(function() { g.animate(); });
        }
    }

    update_physics(tdiff) {
        this.physics.update_physics(tdiff);
    }
}
