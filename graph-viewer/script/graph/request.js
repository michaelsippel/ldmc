
class MorphismSearchRequest {
  constructor(canvasGroup, toolbar, reqId) {
    this.currentSearchState = null;
    this.reqId = reqId;

    this.canvasGroup = canvasGroup;
    this.toolbar = toolbar;

    this.reset_animation();
  }

  reset_animation() {
    this.g = new Graph(this.canvasGroup);
    this.node_factory = new NodeFactory(this.g);

    this.is_playing = false;
    this.chunkId = 0;
    this.stepId = 0;
    this.chunkOff = 0;

    if( this.graphStatus ) {
      document.getElementById("text-anim-count").innerHTML =
          `Time: ${this.stepId}/${this.graphStatus.n_steps + 1}`;
    }
  }

  pause_animation() {
    this.is_playing = false;
  }

  resume_animation() {
    if( ! this.is_playing ) {
      this.is_playing = true;
      this.load_data();
    }
  }

  async abortRequest() {
    var xhr = new XMLHttpRequest();
    xhr.open("POST", `${base_url}/abort/${this.reqId}`);
    xhr.onload = function (event) {};
    var formData = new FormData(document.getElementById("morph-form"));
    xhr.send();

    await this.fetch_status();
  }4

  async fetch_status() {
    this.graphStatus = await fetch(`${base_url}/morphism-graph/${this.reqId}`).then(
      (response) => response.json(),
    );
    this.toolbar.displaySearchState(this.graphStatus);
  }

  async load_data() {
    await sleep(250);
    await this.fetch_status();

    while (this.is_playing && (this.stepId < this.graphStatus.n_steps || this.graphStatus.result === "Searching")) {
      const chunk_size = 15;
      if (this.chunkOff == chunk_size) {
        this.chunkOff = 0;
        this.chunkId++;
      }

      if (this.chunkId < this.graphStatus.n_chunks) {
        let chunk = await this.fetch_chunk(this.chunkId);
        await this.animate_chunk(chunk);
      } else {
        // wait for chunk to be ready
        await sleep(250);
      }

      await this.fetch_status();
    }

    this.toolbar.disable_animation_button();
  }

  async fetch_chunk(chunkId) {
    let chunk = null;

    while( chunk == null ) {
      chunk = await fetch(
          `${base_url}/morphism-graph/${this.reqId}/${chunkId}`,
      ).then((response) => response.json());

      if (!chunk) {
        await sleep(250);
      }
    }

    return chunk;
  }

  async animate_chunk(chunk) {
    while (this.chunkOff < chunk.edges.length) {
      if ( ! this.is_playing ) {
        return null;
      }

      console.log(`add step ${this.stepId}`);
      let n = chunk.edges[this.chunkOff];

      if (n.Expand) {

        let parent_id = null;
        if( n.Expand.predId != null ) {
          parent_id = 2 * parseInt(n.Expand.predId);
        }

        this.node_factory.expand_node( parent_id, n.Expand );
      }

      if (n.Visit) {
        this.g.highlight_from(2 * parseInt(n.Visit));
      }

      this.stepId++;
      this.chunkOff++;
      document.getElementById("text-anim-count").innerHTML =
        `Time: ${this.stepId}/${this.graphStatus.n_steps + 1}`;

      await sleep(250);
    }
  }

  get_code() {
    let caption = this.graphStatus.morph_decl;
    // todo: use fetch
    var xhr = new XMLHttpRequest();
    xhr.open("GET", `${base_url}/get-code/${this.reqId}`);
    xhr.onload = function (event) {
      document.getElementById("code-preview").style.display = "block";
      document.getElementById("code-content").innerHTML = event.target.response;
      document.getElementById("code-caption").innerHTML = caption;

      document.getElementById("code-content").dataset.highlighted = "";
      hljs.highlightAll();
    };
    xhr.send();
  }
}
