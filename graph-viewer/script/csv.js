// -- Load Positions --
function updatePositionsFromCSV(csvText) {
  const lines = csvText.trim().split("\n");
  const [header, ...rows] = lines;

  const [idHeader, xHeader, yHeader] = header.split(",").map((h) => h.trim());

  if (idHeader !== "id" || xHeader !== "x" || yHeader !== "y") {
    console.warn("CSV header must be: id,x,y");
    return;
  }

  rows.forEach((row) => {
    const [id, xStr, yStr] = row.split(",").map((s) => s.trim());
    const x = parseFloat(xStr);
    const y = parseFloat(yStr);

    if (!id || isNaN(x) || isNaN(y)) {
      console.warn(`Skipping invalid row: "${row}"`);
      return;
    }

    const node = document.getElementById(id);
    if (node) {
      node.setAttribute("transform", `translate(${x},${y})`);
    } else {
      console.warn(`Node not found: ${id}`);
    }
  });
}

const layoutSelector = document.getElementById("layoutSelector");
const fileInput = document.getElementById("csvInput");

layoutSelector.addEventListener("input", (e) => {
  const selected = e.target.selectedOptions[0];
  const value = selected.value;

  if (value === "browse") {
    fileInput.click(); // Open file picker
    layoutSelector.selectedIndex = 0; // Reset to "Choose layout..."
    return;
  }

  const src = selected.getAttribute("data-src");
  if (src) {
    fetch(src)
      .then((response) => {
        if (!response.ok) throw new Error(`Failed to fetch: ${src}`);
        return response.text();
      })
      .then((csvText) => {
        updatePositionsFromCSV(csvText);
        updateAllEdges();
        layoutSelector.selectedIndex = 0; // Reset to placeholder
      })
      .catch((err) => {
        alert("Could not load layout: " + err.message);
        console.error(err);
        layoutSelector.selectedIndex = 0;
      });
  }
});

// Also reset after loading a local file
fileInput.addEventListener("change", function (event) {
  const file = event.target.files[0];
  if (!file) return;

  const reader = new FileReader();
  reader.onload = function (e) {
    updatePositionsFromCSV(e.target.result);
    updateAllEdges();
    layoutSelector.selectedIndex = 0; // Reset dropdown after use
  };
  reader.readAsText(file);
});

// -- Save Positions --
document.getElementById("saveCsvBtn").addEventListener("click", function () {
  const draggableNodes = document.querySelectorAll("g.draggable");
  let csvContent = "id,x,y\n";

  draggableNodes.forEach((node) => {
    const id = node.id;
    const transform = node.getAttribute("transform");
    const match = /translate\(([-\d.]+),\s*([-\d.]+)\)/.exec(transform);
    if (match) {
      const x = parseFloat(match[1]);
      const y = parseFloat(match[2]);
      csvContent += `${id},${x},${y}\n`;
    }
  });

  // Trigger download
  const blob = new Blob([csvContent], { type: "text/csv" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "morphgraph-layout.csv";
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
});
