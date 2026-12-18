const paths = {
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0m-2 5 6 6",
  git: "M9 21v-3c-4 1-4-2-6-2m12 5v-4c0-1-.3-1.6-1-2 4-.5 7-2 7-6 0-1.6-.6-3-2-4 .2-1 .2-2-.2-3-2 0-3 .8-4 1.5a12 12 0 0 0-6 0C8 3 6 2 5 2c-.5 1-.5 2-.2 3C3.6 6 3 7 3 9c0 4 2.5 5.5 7 6-.7.4-1 1-1 2",
  rocket:
    "M8 16 6 11C9 5 15 2 21 3c1 6-2 12-8 15zM7 10H4l-2 4 5-1m7 4v4l-4 1 1-5m-6 0-3 4 5-2M16 8a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3",
  cube: "M12 2 3 7v10l9 5 9-5V7zM3 7l9 5 9-5m-9 5v10M8 5l9 5",
  layers: "M2 7 12 2 22 7 12 12zM2 12l10 5 10-5M2 17l10 5 10-5",
  game: "M8 6h8c3 0 4 3 5 8l1 4c0 3-3 3-5 1l-2-3H9l-2 3c-2 2-5 2-5-1l1-4c1-5 2-8 5-8zM6 11h4m-2-2v4m7-2h.1m2-2h.1",
  motion: "M2 12h5l3-9 4 18 3-9h5",
  map: "m2 6 7-3 6 3 7-3v15l-7 3-6-3-7 3zM9 3v15m6-12v15",
  pen: "m4 16 13-13 4 4-13 13-5 1zM14 6l4 4",
  box: "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z",
  code: "m7 6-6 6 6 6m10-12 6 6-6 6M14 3l-4 18",
  sound: "M3 9h5l5-5v16l-5-5H3zM16 8q4 4 0 8m3-11q6 7 0 14",
  book: "M12 6Q6 2 2 4v15q5-2 10 2 5-4 10-2V4q-5-2-10 2v15",
  gauge: "M3 19a10 10 0 1 1 18 0zM12 15l5-6",
  copy: "M8 8h13v13H8zM16 5V3H3v13h2",
  play: "M6 4v16l13-8z",
};
const icon = (name) =>
  '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="' + paths[name] + '"/></svg>';
for (const el of document.querySelectorAll("[data-icon]:not(article)"))
  el.innerHTML = icon(el.dataset.icon);
const chapters = [...document.querySelectorAll("article")];
const title = (page) => page.querySelector("h1").textContent;
const bookName = (page) => (page.dataset.book === "usage" ? "Usage" : "Development");
stories.forEach((story, id) => {
  const button = document.createElement("button");
  button.className = "try-game";
  button.textContent = "Запустить игру";
  button.onclick = () => start(id);
  $(story.chapter).querySelector("h1").after(button);
});
for (const cards of document.querySelectorAll(".cards")) {
  stories.forEach((s, i) => {
    const button = document.createElement("button");
    button.className = "card";
    button.innerHTML =
      '<canvas aria-hidden="true"></canvas><span class="info"><span><b>' +
      s.name +
      "</b><small>" +
      s.view +
      '</small></span><i class="play">' +
      icon("play") +
      "</i></span>";
    cover(button.firstChild, i);
    button.onclick = () => start(i);
    cards.append(button);
  });
}
for (const pre of document.querySelectorAll("pre")) {
  const code = pre.querySelector("code"),
    block = document.createElement("div");
  block.className = "source";
  pre.before(block);
  const lang = pre.classList[0] || "text";
  block.innerHTML =
    '<div class="sourcebar"><span>' +
    ({ sh: "Терминал", toml: "Cargo.toml", rust: "Rust", javascript: "JavaScript", text: "Схема" }[lang] || lang) +
    '</span><button class="copy">' +
    icon("copy") +
    "Копировать</button></div>";
  block.append(pre);
  const button = block.querySelector("button"),
    label = button.innerHTML;
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(code.textContent);
      button.textContent = "Скопировано";
    } catch {
      window.getSelection().selectAllChildren(code);
      button.textContent = "Выделено · Ctrl+C";
    }
    setTimeout(() => (button.innerHTML = label), 1500);
  };
}
function go() {
  const page = chapters.find((p) => p.id === location.hash.slice(1)) || chapters[0];
  for (const p of chapters) p.hidden = p !== page;
  const book = page.dataset.book;
  document.title = title(page) + " · Kinet2D";
  for (const tab of document.querySelectorAll("nav a"))
    tab.classList.toggle("active", tab.hash === "#" + book);
  $("crumb").innerHTML =
    '<a href="#' + book + '">' + bookName(page) + "</a> <span>›</span> " + page.dataset.group;
  const menu = $("menu");
  menu.replaceChildren();
  menu.classList.remove("open");
  let last;
  for (const p of chapters.filter((p) => p.dataset.book === book)) {
    if (p.dataset.group !== last) {
      last = p.dataset.group;
      const group = document.createElement("h3");
      group.textContent = last;
      menu.append(group);
    }
    const link = document.createElement("a");
    link.href = "#" + p.id;
    link.innerHTML = icon(p.dataset.icon) + title(p);
    link.onclick = () => menu.classList.remove("open");
    if (p === page) {
      link.className = "active";
      link.setAttribute("aria-current", "page");
    }
    menu.append(link);
  }
  const n = chapters.indexOf(page);
  $("pages").innerHTML =
    (n
      ? '<a href="#' + chapters[n - 1].id + '">← ' + title(chapters[n - 1]) + "</a>"
      : "<span></span>") +
    (n < chapters.length - 1
      ? '<a href="#' + chapters[n + 1].id + '">' + title(chapters[n + 1]) + " →</a>"
      : "");
  window.scrollTo(0, 0);
  menu.querySelector(".active").scrollIntoView({ block: "nearest" });
}
function results() {
  const q = $("query").value.trim().toLowerCase();
  $("results").replaceChildren();
  for (const p of chapters) {
    const text = p.textContent.replace(/\s+/g, " "),
      hit = text.toLowerCase().indexOf(q);
    if (hit < 0) continue;
    const link = document.createElement("a");
    link.href = "#" + p.id;
    link.textContent = bookName(p) + " / " + title(p);
    const small = document.createElement("small");
    small.textContent = text.slice(Math.max(0, hit - 32), hit + 86) + "…";
    link.append(small);
    link.onclick = () => $("finder").close();
    $("results").append(link);
  }
  if (!$("results").children.length) $("results").textContent = "Ничего не найдено";
}
$("search").onclick = () => {
  $("query").value = "";
  results();
  $("finder").showModal();
  $("query").focus();
};
$("query").oninput = results;
$("query").onkeydown = (e) => {
  if (e.key === "Enter") $("results").querySelector("a")?.click();
};
window.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.code === "KeyK" && !game.open) {
    e.preventDefault();
    $("search").click();
  }
});
$("toggle").onclick = () => $("menu").classList.toggle("open");
document.querySelector("main").onclick = () => $("menu").classList.remove("open");
$("usage").querySelector("p").classList.add("lead");
window.onhashchange = go;
go();
