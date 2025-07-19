function parseTranslate(transform) {
  const match = /translate\(\s*([-\d.]+)\s*,\s*([-\d.]+)\s*\)/.exec(transform);
  if (!match) return { x: 0, y: 0 }; // fallback if transform is malformed or missing
  return {
    x: parseFloat(match[1]),
    y: parseFloat(match[2]),
  };
}

function getNodePosition(node) {
  return parseTranslate(node.getAttribute("transform"));
}

function setNodePosition(node, x, y) {
  node.setAttribute("transform", `translate(${x},${y})`);
  let nodeId = /node-([\d]+)/.exec(node.id);
  if (!nodeId) {
  } else {
    if (node_data[nodeId[1]]) {
      node_data[nodeId[1]].pos.x = x;
      node_data[nodeId[1]].pos.y = y;
    }
  }
}

function getCanvasTransform(canvasGroup) {
  const match = /translate\(([^,]+),([^)]+)\)\s*scale\(([^)]+)\)/.exec(
    canvasGroup.getAttribute("transform"),
  );
  return {
    tx: parseFloat(match[1]),
    ty: parseFloat(match[2]),
    scale: parseFloat(match[3]),
  };
}

function getCanvasScale(canvasGroup) {
  return getCanvasTransform(canvasGroup).scale;
}
function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
