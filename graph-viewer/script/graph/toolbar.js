

class  MorphismSearchToolbar {
  constructor(pane_wrap) {
    this.pane_wrap = pane_wrap;
    this.last_result = null;

    this.physicsActive = true;
    this.graphAnimPaused = false;

//    this.setup_request_view();
    this.pane = new Pane(this.pane_wrap);
    let toolbar = this;
    this.pane.setup_event_handlers(
      function(node) {
          let node_id = parseInt(node.getAttribute("node-id"));
          toolbar.current_request.g.grab_node(node_id);
      },
      function( diff ) { toolbar.current_request.g.drag_node(diff); },
      function() { toolbar.current_request.g.drop_node(); }
    );
    this.displaySearchState(null);
  }

  toggle_physics() {
    if (this.physicsActive) {
      this.physicsActive = false;
      document
        .getElementById("enable-physics-button")
        .classList.remove("clicked");

        this.current_request.g.pause_physics();
    } else {
      this.physicsActive = true;
      document.getElementById("enable-physics-button").classList.add("clicked");

      this.current_request.g.resume_physics();
    }
  }

  reset_graph() {
    if( this.current_request ) {
      this.current_request.reset_animation();
      if( this.physicsActive ) {
        this.current_request.g.resume_physics();
      } else {
        this.current_request.g.pause_physics();
      }
    }
  }

  toggle_animation() {
    if (this.graphAnimPaused) {
      this.enable_animation();
    } else {
      this.disable_animation();
    }
  }

  enable_animation() {
    if(this.current_request != null) {
      this.current_request.resume_animation();
      this.enable_animation_button();
    }
  }

  disable_animation() {
    if(this.current_request != null) {
      this.current_request.pause_animation();
    }
    this.disable_animation_button();
  }
  
  enable_animation_button() {
    this.graphAnimPaused = false;
    document.getElementById("play-pause-button").innerHTML = "⏸";
    document.getElementById("play-pause-button").classList.add("clicked");
  }
  disable_animation_button() {
    this.graphAnimPaused = true;
    document.getElementById("play-pause-button").innerHTML = "⏵";
    document.getElementById("play-pause-button").classList.remove("clicked");
  }


  disable_codegen() {
    document.getElementById("code-gen").classList.add("greyed-out");
    document.getElementById("get-code-button").setAttribute("disabled", "true");
  }

  enable_codegen() {
    document.getElementById("code-gen").classList.remove("greyed-out");
    document.getElementById("get-code-button").removeAttribute("disabled");
  }

  submitSearchRequest() {

    this.disable_animation();
    this.reset_graph();

    var xhr = new XMLHttpRequest();
    xhr.open("POST", `${base_url}/request-morphism`);
    
    let toolbar = this;
    xhr.onload = function (event) {
      toolbar.current_request = new MorphismSearchRequest( toolbar.pane.canvasGroup, toolbar, parseInt(event.target.response) );
      toolbar.pane.center(16000.0);
      toolbar.enable_animation();
    };
    var formData = new FormData(document.getElementById("morph-form"));
    xhr.send(formData);
  }

  clearSearchState() {
    this.displaySearchState(null);
    this.disable_codegen();
  }

  displaySearchState(search_state) {
    let status = "unknown status";
    if (search_state == null) {
      status = "Click ◎ to search for morphism path...";
      document.getElementById("text-search-result").classList.add("suggestion");
      document.getElementById("text-search-result").innerHTML = status;
      
      this.last_result = "waitForRequest";
      this.graphAnimPaused = true;

      document.getElementById("text-anim-count").innerHTML = `Time: --/--`;
    } else {
      document
        .getElementById("text-search-result")
        .classList.remove("suggestion");

      if (search_state.result != this.last_result) {
        if (search_state.result === "Success") {
          this.enable_codegen();
          status = '<div class="checkmark">✔</div> found morphism path';
        }
        if (search_state.result === "Aborted") {
          status =
            '<div class="aborted" style="font-weight:bold;">🗙</div> aborted';
        }
        if (search_state.result === "Timeout") {
          status =
            '<div class="aborted" style="font-weight:bold;">🗙</div> timeout reached';
        }
        if (search_state.result === "Failed") {
          status =
            '<div class="aborted" style="font-weight:bold;">🗙</div> no morphism path found';
        }
        if (search_state.result === "Searching") {
          status =
            '<div class="loader status"></div>\
        <button name="cancel" onclick="morph_toolbar.abortRequest();">Abort</button>';
        }
        this.last_result = search_state.result;
        document.getElementById("text-search-result").innerHTML = status;
      }
    }
  }


  get_code() {
    this.current_request.get_code();
  }

  abortRequest() {
    this.current_request.abortRequest();
  }
}


let morph_toolbar = null;

document.addEventListener("DOMContentLoaded", function() {
  morph_toolbar = new MorphismSearchToolbar(document.getElementById("search-main-pane"));
});

