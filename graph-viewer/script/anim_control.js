function toggle_theme() {
  if (curTheme == "dark") {
    setTheme("light");
  } else {
    setTheme("dark");
  }
}

let physicsActive = true;
function toggle_physics() {
  if (physicsActive) {
    physicsActive = false;
    document
      .getElementById("enable-physics-button")
      .classList.remove("clicked");
  } else {
    physicsActive = true;
    document.getElementById("enable-physics-button").classList.add("clicked");
  }
}

function toggle_animation() {
  if (graphAnimPaused) {
    graphAnimPaused = false;
    document.getElementById("play-pause-button").innerHTML = "⏸";
    document.getElementById("play-pause-button").classList.add("clicked");

    loadGraphFromRequest(currentRequestId);
  } else {
    graphAnimPaused = true;
    document.getElementById("play-pause-button").innerHTML = "⏵";
    document.getElementById("play-pause-button").classList.remove("clicked");
  }
}
