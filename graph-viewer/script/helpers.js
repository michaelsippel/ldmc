
function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function sigmoid(x) {
  return 1 / (1 + Math.exp(-x));
}

