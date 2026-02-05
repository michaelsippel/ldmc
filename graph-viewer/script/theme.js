let curTheme = "light";
function toggle_theme() {
  if (curTheme == "dark") {
    setTheme("light");
  } else {
    setTheme("dark");
  }
}

function setTheme(theme) {
  if (theme === "dark") {
    document.getElementById("dark-theme-button").classList.add("clicked");
  } else {
    document.getElementById("dark-theme-button").classList.remove("clicked");
  }
  document.body.classList.remove("light", "dark");
  document.body.classList.add(theme);
  curTheme = theme;
  localStorage.setItem("theme", theme);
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
});
