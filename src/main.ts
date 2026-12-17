import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const sites = [
  { id: "dim", name: "DIM", url: "https://app.destinyitemmanager.com", domain: "destinyitemmanager.com" },
  { id: "raidhub", name: "RaidHub", url: "https://raidhub.io", domain: "raidhub.io" },
  { id: "lightgg", name: "light.gg", url: "https://www.light.gg", domain: "light.gg" },
  { id: "report", name: "destiny.report", url: "https://destiny.report", domain: "destiny.report" },
  { id: "tiering", name: "Tiering", url: "https://docs.google.com/spreadsheets/d/1JM-0SlxVDAi-C6rGVlLxa-J1WGewEeL8Qvq4htWZHhY/edit", domain: "docs.google.com"},
  { id: "data-comp", name: "Compendium",  url: "https://docs.google.com/spreadsheets/d/1WaxvbLx7UoSZaBqdFr1u32F2uWVLo-CJunJB4nlGUE4/edit", domain: "docs.google.com"},
];

const bar = document.getElementById("bar")!;

async function select(id: string, btn: HTMLButtonElement) {
  const site = sites.find((s) => s.id === id)!;
  await invoke("open_site", { id: site.id, url: site.url });
  bar.querySelectorAll("button").forEach((b) => b.classList.remove("active"));
  btn.classList.add("active");
}

const buttons = sites.map((site) => {
  const btn = document.createElement("button");
  btn.innerHTML = `<img src="https://www.google.com/s2/favicons?domain=${site.domain}&sz=32" alt="" />${site.name}`;
  btn.addEventListener("click", () => select(site.id, btn));
  bar.appendChild(btn);
  return btn;
});

// automatically open first site
select(sites[0].id, buttons[0]);

// dragging
const drag = document.createElement("div");
drag.setAttribute("data-tauri-drag-region", "");
drag.className = "drag";
bar.appendChild(drag);

// window buttons
const win = getCurrentWindow();
const controls: [string, string, () => void][] = [
  ["–", "min", () => win.minimize()],
  ["☐", "max", () => win.toggleMaximize()],
  ["✕", "close", () => win.close()],
];
for (const [label, cls, action] of controls) {
  const b = document.createElement("button");
  b.textContent = label;
  b.className = `win ${cls}`;
  b.addEventListener("click", action);
  bar.appendChild(b);
}
