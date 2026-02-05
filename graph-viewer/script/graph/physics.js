
class GraphPhysics {

    constructor(graph) {
        this.graph = graph;
        this.cells = [];
    }


    update_physics(tdiff) {
        for( let i in this.graph.nodes ) {
            // force
            let force = new Vec2(0.0,0.0);

            let node_a = this.graph.nodes[i];

            // attracting force from edges/neighbouring nodes
            for( let j in node_a.neighbours ) {
                let node_b = this.graph.nodes[ node_a.neighbours[j] ];

                let diff = node_a.position.sub(node_b.position);
                let dist_sq = diff.x * diff.x + diff.y * diff.y;
                let dist = Math.sqrt(dist_sq);
                let direction = diff.mul(1.0/dist);

                if (dist_sq != 0.0) {
                    let force_abs = (dist_sq - 1.0e4) / (sigmoid(0.3 * (node_a.mass * node_b.mass)) * 100.0);
                    force = force.sub( direction.mul(force_abs) );
                }
            }

            // repelling force between all nodes
            for( let j in this.graph.nodes ) {
                if (i != j) {
                    let node_b = this.graph.nodes[j];
                    let diff = this.graph.nodes[i].position.sub(node_b.position);
                    let dist_sq = diff.x * diff.x + diff.y * diff.y;
                    if (dist_sq < 20000000) {
                        let dist = Math.sqrt(dist_sq);
                        let direction = diff.mul(1.0/dist);
                        if (dist_sq != 0.0) {
                            let force_abs = (sigmoid(0.7 * (node_a.mass * node_b.mass)) * 6.0e9) / dist_sq;
                            force = force.add( direction.mul(force_abs) );
                        }
                    }
                }
            }


            // movement
            this.graph.nodes[i].position = this.graph.nodes[i].position.add( this.graph.nodes[i].velocity.mul(tdiff) );
            this.graph.nodes[i].velocity = this.graph.nodes[i].velocity.add( force.mul(tdiff) );

            let damping2 = 12.0;
            this.graph.nodes[i].velocity = this.graph.nodes[i].velocity.mul( 1.0 - damping2 * tdiff );

            // limit velocity to avoid glitches
            this.graph.nodes[i].velocity.x = Math.min(
                Math.max(this.graph.nodes[i].velocity.x, -8000.0),
                8000.0,
            );
            this.graph.nodes[i].velocity.y = Math.min(
                Math.max(this.graph.nodes[i].velocity.y, -8000.0),
                8000.0,
            );
        }
    }

}