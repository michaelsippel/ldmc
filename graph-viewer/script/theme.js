function setTheme(mode) {
  const themeCheckbox = document.getElementById("themeCheckbox");

  console.log("set theme");
  document.body.classList.remove("light", "dark");
  document.body.classList.add(mode);
  themeCheckbox.checked = mode === "dark";
  localStorage.setItem("theme", mode);
}

document.addEventListener("DOMContentLoaded", function () {
  // Load saved theme or default to dark
  const savedTheme = localStorage.getItem("theme");
  if (savedTheme) {
    setTheme(savedTheme);
  } else {
    const prefersDark = window.matchMedia(
      "(prefers-color-scheme: dark)",
    ).matches;
    setTheme(prefersDark ? "dark" : "light");
  }

  const themeCheckbox = document.getElementById("themeCheckbox");
  themeCheckbox.addEventListener("change", () => {
    setTheme(themeCheckbox.checked ? "dark" : "light");
  });
});
