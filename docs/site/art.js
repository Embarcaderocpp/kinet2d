// Pixel primitives shared by the level backgrounds and the three covers.
let ctx, seed;
function surface(canvas, w, h) {
  canvas.width = w;
  canvas.height = h;
  ctx = canvas.getContext("2d");
  ctx.imageSmoothingEnabled = false;
  seed = 711;
}
function rand(n) {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 4294967296) * n);
}
function box(x, y, w, h, c) {
  ctx.fillStyle = c;
  ctx.fillRect(Math.floor(x), Math.floor(y), Math.floor(w), Math.floor(h));
}
function disk(x, y, r, c, ratio = 1) {
  for (let dy = -r; dy <= r; dy++) {
    const half = Math.floor(Math.sqrt(r * r - dy * dy) * ratio);
    box(x - half, y + dy, half * 2 + 1, 1, c);
  }
}
function sprite(x, y, rows, colors, scale = 1) {
  rows.forEach((line, j) =>
    [...line].forEach((ch, i) => {
      if (!colors[ch]) return;
      const left = x + (i - Math.floor(line.length / 2)) * scale,
        top = y + (j - rows.length + 1) * scale;
      box(
        left,
        top,
        Math.floor(left + scale) - Math.floor(left),
        Math.floor(top + scale) - Math.floor(top),
        colors[ch],
      );
    }),
  );
}
function hero(x, y, npc = false, step = 0, scale = 1, face = 1) {
  const dark = "#26304a";
  disk(x, y, 2, "#11183360", 2.4 * scale);
  ctx.save();
  ctx.translate(Math.round(x), Math.round(y));
  ctx.scale(face, 1);
  sprite(
    0,
    0,
    [
      "...dddddd...",
      "..dhhhhhhd..",
      ".dhhhhhaald.",
      ".dhhaaaaald.",
      ".daaaaaaaad.",
      "dddddllldddd",
      ".dbbssdsdsd.",
      ".dbbssssssd.",
      "..drrrrrrd..",
      ".drlllrrrd..",
      ".dblllbbsd..",
      ".dslllaaad..",
      "..dabbabbd..",
      step === 1 ? ".ddd...dd..." : step === 2 ? "...dd...ddd." : "..ddd.ddd...",
    ],
    {
      d: dark,
      h: npc ? "#faffed" : "#ffba47",
      a: npc ? "#97b6bd" : "#ed6632",
      l: npc ? "#49cba9" : "#3775a9",
      b: npc ? "#2d5a74" : "#533848",
      s: "#ffce95",
      r: npc ? "#6b50af" : "#ff5233",
    },
    scale,
  );
  ctx.restore();
}
function pine(x, y, s = 1, palette = ["#134b43", "#14684b", "#289456", "#62ba5a", "#a7d95a"]) {
  disk(x, y, 2, "#152a3a38", 3 * s);
  box(x - s, y - 6 * s, 2 * s, 7 * s, "#683e34");
  for (let j = 0; j < 3; j++) {
    const size = (8 - j * 1.6) * s,
      base = y - (3 + j * 5) * s;
    for (let k = 0; k < size * 1.5; k++) {
      let w = Math.max(0, Math.floor(size - k * 0.68));
      if (k % 4 === 0) w += 1;
      box(x - w, base - k, w * 2 + 1, 1, palette[k < 2 ? 0 : 1]);
      box(x - w, base - k, Math.max(1, w + rand(3)), 1, palette[k < 2 ? 1 : 2]);
      if (k > 1)
        box(x - w, base - k, Math.max(1, Math.floor(w * 0.5)), 1, palette[j === 2 && k > size ? 4 : 3]);
    }
  }
}
function hut(x, y, s = 1) {
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(s, s);
  box(-12, -14, 24, 15, "#5a3541");
  box(-10, -13, 20, 12, "#f8cb82");
  box(5, -23, 4, 10, "#653548");
  box(4, -24, 6, 2, "#e99457");
  for (let j = 0; j < 13; j++) {
    let w = 15 - j;
    box(-w, -12 - j, 2 * w + 1, 2, "#762f39");
    box(-w, -13 - j, 2 * w, 1, j % 3 === 0 ? "#fa8341" : "#ce4931");
    box(-w, -13 - j, 2, 1, "#ffbf63");
  }
  box(-3, -8, 6, 9, "#69303a");
  box(1, -4, 1, 1, "#ffe068");
  for (let i of [-9, 5]) {
    box(i, -9, 5, 5, "#5c3946");
    box(i + 1, -8, 3, 3, "#fff9b3");
  }
  box(-4, 0, 8, 2, "#ac6843");
  ctx.restore();
}
function rock(x, y) {
  disk(x, y, 3, "#414755", 2);
  disk(x - 1, y - 2, 4, "#727688", 1.3);
  box(x - 4, y - 5, 6, 3, "#b5b4ab");
  box(x - 3, y - 6, 4, 1, "#e6dbc1");
}
function gem(x, y, s = 1) {
  sprite(
    x,
    y,
    ["...w...", "..waa..", ".wabba.", "waabbbc", "caabbdc", ".caddc.", "..cdc..", "...c..."],
    { w: "#f1ffff", a: "#8cffff", b: "#21c9fa", c: "#323a9f", d: "#5464fb" },
    s,
  );
}
function fire(x, y, on) {
  box(x - 4, y - 1, 9, 2, "#392943");
  box(x - 2, y - 6, 5, 6, "#864848");
  box(x - 4, y - 7, 9, 3, "#37263c");
  if (!on) return;
  disk(x, y - 11, 10, "#ffae382b");
  sprite(x, y - 6, ["....a..", "...aa..", ".a.aba.", ".aabbaa", "aabbbba", "abbwbba", ".bwwwb."], {
    a: "#f45125",
    b: "#ffad31",
    w: "#fff69d",
  });
}
function mountains(w, h) {
  const sky = ctx.createLinearGradient(0, 0, 0, h);
  ["#604195", "#e66b88", "#ffb266", "#ffe495"].forEach((c, i) => sky.addColorStop(i / 3, c));
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, w, h);
  for (let i = 0; i < 38; i++) box(rand(w), rand(h * 0.35), 1, 1, "#fff3d3bb");
  disk(w * 0.68, h * 0.34, Math.round(h * 0.16), "#fff0ad");
  for (let i = 0; i < 15; i++)
    box(rand(w), rand(h * 0.4) + h * 0.13, rand(w * 0.19) + 5, rand(3) + 1, "#ffd69962");
  ["#c9637e", "#964e7b", "#5e3969", "#3c2b54"].forEach((color, k) => {
    for (let x = 0; x < w; x++) {
      const t = x / w;
      const top =
        h *
          (0.41 +
            0.13 * k +
            0.09 * Math.sin(13 * t + 3 * k) +
            0.04 * Math.sin(40 * t + k) +
            0.02 * Math.sin(77 * t)) +
        rand(3);
      box(x, top, 1, h, color);
      if (k === 3 && x % 5 === 0) {
        for (let i = 0; i < 9; i++)
          box(x - Math.floor(i / 3), top - 8 + i, Math.floor(i / 3) * 2 + 1, 2, color);
      }
    }
  });
}
function stone(x, y, w, h) {
  box(x, y, w, h, "#382943");
  for (let j = 0; j < h; j += 5)
    for (let i = -5; i < w; i += 9) {
      const u = i + (j % 2) * 4;
      if (u >= 0)
        box(
          x + u,
          y + j,
          Math.min(w - u, 8),
          Math.min(4, h - j),
          ["#503251", "#663954", "#492c49"][rand(3)],
        );
    }
  box(x, y, w, 4, "#b45b49");
  box(x, y, w, 2, "#ffb756");
  for (let i = 0; i < w; i += 3) box(x + i, y - 1, 2, rand(3) + 1, "#ed8240");
}
function sea(w, h) {
  box(0, 0, w, h, "#268db4");
  for (let i = 0; i < (w * h) / 50; i++)
    box(rand(w), rand(h), rand(8) + 2, 1, ["#3eb4cc", "#60ccda", "#2381ab"][rand(3)]);
}
function diamond(x, y, r, c) {
  for (let j = -r / 2; j < r / 2; j++) {
    let w = r - Math.abs(2 * j + 1);
    box(x - w, y + j, 2 * w, 1, c);
  }
}
function island(x, y, r) {
  for (let j = 6; j >= 0; j--)
    diamond(x, y + j, r, j === 0 ? "#8bcf62" : j < 3 ? "#499c58" : j === 6 ? "#295b68" : "#b5734d");
  for (let i = 0; i < r; i++)
    box(x + rand(r) - r / 2, y + rand(r / 2) - r / 4, 2, 1, i % 2 ? "#bde564" : "#75b955");
}
function cover(canvas, id) {
  surface(canvas, 160, 88);
  if (id === 0) {
    box(0, 0, 160, 88, "#97cb58");
    for (let i = 0; i < 380; i++)
      box(rand(160), rand(88), rand(4) + 1, 2, i % 2 ? "#c0d95c" : "#7fbb4e");
    for (let y = 0; y < 88; y++) {
      let x = Math.floor(110 + 10 * Math.sin(y * 0.08));
      box(x - 3, y, 33, 1, "#eac56c");
      box(x, y, 27, 1, "#36aec4");
      box(x + rand(21), y, 6, 1, "#6bd4dc");
      box(49 + Math.sin(y * 0.08) * 10, y, 15, 1, "#edbb6b");
    }
    for (let x = 93; x < 136; x += 5) {
      box(x, 49, 5, 13, "#884234");
      box(x, 49, 4, 11, "#efab52");
    }
    box(55, 50, 40, 10, "#e8be70");
    for (let y of [10, 23, 36, 55, 78, 95])
      for (let x = 0; x < 180; x += 14) {
        if ((x > 32 && x < 133 && y > 23) || (y > 55 && x > 18 && x < 147)) continue;
        pine(x + rand(9), y, 1 + rand(2) * 0.35);
      }
    hut(54, 44, 1.35);
    for (let i = 0; i < 15; i++) disk(rand(56) + 29, rand(25) + 60, 1, i % 2 ? "#fff1c1" : "#f77b4c");
    hero(76, 67, false, 0, 1.45);
    pine(21, 92, 1.7);
    pine(145, 91, 1.6);
  } else if (id === 1) {
    mountains(160, 88);
    stone(0, 65, 66, 23);
    stone(98, 47, 62, 41);
    pine(14, 65, 1.6, ["#231f3c", "#382442", "#512c54", "#683561", "#905266"]);
    for (let x = 65; x < 98; x += 3) box(x, 65 - (x - 65) * 0.55, 3, 3, "#58324a");
    hero(51, 64, false, 0, 1.35);
    fire(120, 46, true);
    pine(147, 46, 1.1, ["#251d39", "#38203e", "#4b294f", "#672e52", "#85425b"]);
  } else {
    sea(160, 88);
    for (let [x, y, r] of [
      [15, 18, 24],
      [145, 73, 28],
      [48, 57, 38],
      [108, 30, 40],
    ])
      island(x, y, r);
    for (let i = 0; i < 10; i++) {
      let x = 64 + 3 * i,
        y = 52 - 1.6 * i;
      box(x, y, 4, 8, "#664348");
      box(x, y, 3, 6, "#f2b262");
    }
    pine(31, 56, 1.1);
    pine(48, 49, 0.8);
    pine(124, 29, 1);
    rock(107, 33);
    gem(106, 28, 2);
    hero(59, 63);
    pine(145, 71, 1.1);
    pine(15, 21, 0.85);
  }
}
