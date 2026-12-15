const stories = [
  {
    name: "Лесная аптека",
    view: "Вид сверху",
    npc: "Мира",
    goal: "Соберите три целебных цветка",
    intro: "Мне нужны три красных цветка для настоя. Ищи их по обоим берегам ручья.",
    end: "Спасибо! Теперь хватит настоя на всю деревню.",
  },
  {
    name: "Огни перевала",
    view: "Вид сбоку",
    npc: "Смотритель",
    goal: "Зажгите три маяка",
    intro: "Караван сбился с пути. Поднимись по лестницам и зажги все три маяка.",
    end: "Я вижу огни каравана. Все добрались до перевала!",
  },
  {
    name: "Остров туманов",
    view: "Под углом",
    npc: "Картограф",
    goal: "Верните кристалл",
    intro: "Включи рычаг на восточном острове, затем перейди мост на север и забери кристалл.",
    end: "Кристалл вернулся в компас. Теперь корабли найдут дорогу!",
  },
];
const game = $("game"),
  screen = $("screen");
let current, animation, held, repeat;
const offsets = [
  [0, -1],
  [1, 0],
  [0, 1],
  [-1, 0],
];
function position(i) {
  const { level, w, ox, oy } = current,
    [a, b, c, d] = level.basis;
  const x = i % w,
    y = Math.floor(i / w);
  return [ox + a * x + c * y, oy + b * x + d * y];
}
function landscape() {
  const { id, tiles, level, w } = current,
    h = level.rows.length;
  const bg = document.createElement("canvas");
  const width = id === 2 ? (w + h) * 16 : w * 16,
    height = (id === 2 ? (w + h) * 8 : h * 16) + 24;
  surface(bg, width, height);
  if (id === 1) mountains(width, height);
  else if (id === 2) sea(width, height);
  else box(0, 0, width, height, "#205541");
  for (let i = 0; i < tiles.length; i++) {
    const ch = tiles[i],
      [x, y] = position(i);
    if (id === 1) {
      if (ch === "#") stone(x - 8, y - 8, 16, 16);
      if (ch === "-") {
        box(x - 8, y - 8, 16, 6, "#452844");
        box(x - 8, y - 8, 15, 3, "#fcb068");
        box(x - 8, y - 5, 2, 6, "#693645");
      }
      if (ch === "|") {
        for (const k of [-5, 4]) box(x + k, y - 8, 2, 16, "#ffc778");
        for (let k = -8; k < 8; k += 4) box(x - 4, y + k, 9, 2, "#eeb276");
      }
      continue;
    }
    if (ch === "~" || ch === "B") {
      if (id === 0) {
        box(x - 8, y - 8, 16, 16, "#35a8c4");
        if (tiles[i - 1] !== "~") box(x - 8, y - 8, 2, 16, "#81d6c6");
        for (let j = 0; j < 4; j++) box(x - 7 + rand(10), y - 7 + rand(14), 5, 1, "#63cdd7");
      }
      continue;
    }
    if (id === 2) {
      island(x, y, 16);
      if (ch === ":") diamond(x, y, 16, "#ecbd71");
      if (ch === "=") {
        diamond(x, y, 16, "#975840");
        for (let j = -6; j <= 6; j += 3) box(x - 6 + j, y - 4 + j / 2, 11, 2, "#ffc274");
      }
    } else {
      const path = ch === ":";
      box(x - 8, y - 8, 16, 16, path ? "#e9b869" : "#95c957");
      for (let j = 0; j < 10; j++)
        box(x - 8 + rand(14), y - 8 + rand(15), 2, 1, path ? "#f7d483" : j % 2 ? "#7eb751" : "#b3d864");
      if (ch === "=")
        for (let k = -8; k < 8; k += 4) {
          box(x + k, y - 8, 4, 16, "#874432");
          box(x + k, y - 7, 3, 13, "#e2a35a");
        }
    }
    if (ch === "f") for (let j = 0; j < 4; j++) disk(x + rand(11) - 5, y + rand(6) - 3, 1, "#fff2b0");
  }
  for (let i = 0; i < tiles.length; i++) {
    const [x, y] = position(i);
    if (tiles[i] === "T") pine(x, y + 5, 0.9);
    if (tiles[i] === "R") rock(x, y + 3);
    if (tiles[i] === "H") hut(x, y + 3);
  }
  current.bg = bg;
  surface(screen, width, height);
}
function marker(x, y, color) {
  box(x - 4, y - 8, 9, 8, "#203045");
  box(x - 2, y, 5, 2, "#203045");
  box(x, y - 7, 1, 4, color);
  box(x, y - 2, 1, 1, color);
}
function drawGame(now) {
  const g = current;
  ctx = screen.getContext("2d");
  ctx.drawImage(g.bg, 0, 0);
  const t = Math.min(1, Math.max(0, (now - g.started) / 114));
  const pulse = Math.round(Math.sin(now / 260));
  for (const i of g.items) {
    const [x, y] = position(i);
    if (g.id === 1) fire(x, y + 7, g.done.has(i));
    else if (!g.done.has(i)) {
      if (g.id === 2) gem(x, y + 2 + pulse, 1.4);
      else {
        box(x, y - 2, 2, 7, "#206747");
        for (const [a, b] of offsets) disk(x + 2 * a, y - 3 + 2 * b, 2, "#dc334e");
        disk(x, y - 3, 1, "#fff6a1");
      }
    }
    if (g.active && !g.done.has(i) && (g.id !== 2 || g.bridge)) marker(x, y - 15 + pulse, "#ffd95e");
  }
  if (g.id === 2) {
    if (g.bridge)
      g.tiles.forEach((ch, i) => {
        if (ch !== "B") return;
        const [x, y] = position(i);
        diamond(x, y, 16, "#9f6047");
        for (let k = -6; k <= 6; k += 3) box(x - 6 - k, y - 4 + k / 2, 12, 2, "#fabc67");
      });
    const [x, y] = position(g.lever);
    box(x - 5, y, 11, 4, "#404864");
    box(x, y - 5, 2, 6, "#582f50");
    disk(x, y - 6, 3, g.bridge ? "#2bb064" : "#e34d36");
    if (g.active && !g.bridge) marker(x, y - 13 + pulse, "#ffdf64");
  }
  const [nx, ny] = position(g.npc);
  hero(nx - (g.player === g.npc ? 5 : 0), ny + 6, true);
  if (!g.active || g.done.size === g.items.length) marker(nx, ny - 10 + pulse, "#ffdf64");
  const [px, py] = position(g.player),
    [sx, sy] = position(g.previous);
  hero(
    sx + (px - sx) * t,
    sy + (py - sy) * t + 6 - (t < 1 ? 1 : 0),
    false,
    t < 1 ? (g.steps % 2) + 1 : 0,
    1,
    g.face,
  );
  animation = requestAnimationFrame(drawGame);
}
function nearby(i) {
  if (i === undefined) return false;
  const { player, w } = current;
  return Math.abs((player % w) - (i % w)) + Math.abs(Math.floor(player / w) - Math.floor(i / w)) <= 1;
}
function target() {
  const g = current;
  if (!g.active || g.done.size === g.items.length) return g.npc;
  if (g.id === 2 && !g.bridge) return g.lever;
  return g.items.find((i) => !g.done.has(i) && nearby(i));
}
function update(message) {
  const g = current,
    s = stories[g.id],
    ready = g.done.size === g.items.length;
  const verb = g.won
    ? "Сыграть ещё"
    : !g.active
      ? "Поговорить"
      : ready
        ? "Сдать задание"
        : g.id === 0
          ? "Собрать"
          : g.id === 1
            ? "Зажечь"
            : g.bridge
              ? "Взять"
              : "Опустить мост";
  $("act").textContent = verb;
  $("task").textContent = g.won
    ? "Задание выполнено · " + g.steps + " шагов"
    : !g.active
      ? "Заговорите с NPC · " + s.npc
      : ready
        ? "Вернитесь к NPC · " + s.npc
        : g.id === 2 && !g.bridge
          ? "Найдите красный рычаг"
          : s.goal + " · " + g.done.size + "/" + g.items.length;
  $("speech").textContent =
    message ||
    (nearby(target())
      ? "Нажмите E или кнопку «" + verb + "»."
      : g.id === 1
        ? "Идите вдоль настила. На лестницах поднимайтесь и спускайтесь стрелками."
        : g.id === 2
          ? "↑ на северо-восток, → на юго-восток, ↓ на юго-запад, ← на северо-запад."
          : "Подойдите к отметке с восклицательным знаком.");
}
function action() {
  const g = current,
    s = stories[g.id];
  if (g.won) {
    start(g.id);
    return;
  }
  const i = target();
  if (!nearby(i)) {
    update("Подойдите к цели вплотную и нажмите E.");
    return;
  }
  if (!g.active) {
    g.active = true;
    update(s.npc + " — " + s.intro);
  } else if (i === g.npc) {
    g.won = true;
    stopWalk();
    update(s.npc + " — " + s.end);
  } else if (i === g.lever) {
    g.bridge = true;
    update("Мост опущен. Пройдите на северный остров за кристаллом.");
  } else {
    g.done.add(i);
    update(g.done.size === g.items.length ? "Пора вернуться и сдать задание." : undefined);
  }
}
function move(dir) {
  const g = current;
  if (!g || g.won || !game.open) return;
  const [dx, dy] = offsets[dir],
    next = g.player + dy * g.w + dx;
  if (!(g.level.moves[g.player] & (1 << dir))) return;
  if (g.tiles[next] === "B" && !g.bridge) {
    update("Мост поднят. Найдите рычаг на восточном острове.");
    return;
  }
  g.previous = g.player;
  g.player = next;
  g.started = performance.now();
  g.steps++;
  const shift = position(next)[0] - position(g.previous)[0];
  if (shift) g.face = Math.sign(shift);
  update();
}
function stopWalk() {
  clearInterval(repeat);
  held = null;
}
function walk(dir, key) {
  stopWalk();
  held = key;
  move(dir);
  repeat = setInterval(() => move(dir), 155);
}
function start(id) {
  stopWalk();
  cancelAnimationFrame(animation);
  const level = levels[id],
    tiles = level.rows.join("").split(""),
    w = level.rows[0].length;
  const player = tiles.indexOf("@");
  current = {
    id,
    level,
    w,
    tiles,
    player,
    previous: player,
    started: -1000,
    steps: 0,
    face: 1,
    npc: tiles.indexOf("N"),
    lever: tiles.indexOf("L"),
    items: tiles.flatMap((c, i) => (c === "*" ? [i] : [])),
    done: new Set(),
    bridge: false,
    active: false,
    won: false,
    ox: id === 2 ? level.rows.length * 16 : 8,
    oy: 24,
  };
  $("name").textContent = stories[id].name;
  $("view").textContent = stories[id].view;
  landscape();
  update();
  drawGame(performance.now());
  if (!game.open) game.showModal();
  $("act").focus({ preventScroll: true });
}
$("restart").onclick = () => start(current.id);
$("act").onclick = action;
game.onclose = () => {
  stopWalk();
  cancelAnimationFrame(animation);
};
const directions = {
  KeyW: 0,
  ArrowUp: 0,
  KeyD: 1,
  ArrowRight: 1,
  KeyS: 2,
  ArrowDown: 2,
  KeyA: 3,
  ArrowLeft: 3,
};
window.addEventListener("keydown", (e) => {
  if (!game.open) return;
  if (Object.hasOwn(directions, e.code)) {
    e.preventDefault();
    if (!e.repeat) walk(directions[e.code], e.code);
  } else if (e.code === "KeyE") {
    e.preventDefault();
    if (!e.repeat) action();
  }
});
window.addEventListener("keyup", (e) => {
  if (held === e.code) stopWalk();
});
window.addEventListener("blur", stopWalk);
for (const button of $("arrows").children) {
  button.onpointerdown = (e) => {
    button.setPointerCapture(e.pointerId);
    walk(+button.dataset.dir, e.pointerId);
  };
  button.onlostpointercapture = () => stopWalk();
  button.onclick = (e) => {
    if (e.detail === 0) move(+button.dataset.dir);
  };
}
for (const button of document.querySelectorAll(".close"))
  button.onclick = () => button.closest("dialog").close();
