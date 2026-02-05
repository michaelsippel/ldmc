node_info = [];

function show_node_info(nodeid) {
  document.getElementById("node-info-box").style.display = "block";
  document.getElementById("node-info-text").innerHTML = node_info[nodeid];
}

function hide_node_info() {
  document.getElementById("node-info-box").style.display = "none";
}
