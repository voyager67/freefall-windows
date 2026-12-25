// Freefall Windows Overlay: animated companion cursor + full `x-draw` renderer
// (box/highlight, circle, ellipse, line, arrow, stroke, step, label, card, text,
// pen, marker, erase, clear, answer, point) with 6s auto-fade unless `keep`.

const canvas = document.getElementById("draw-canvas");
const ctx = canvas.getContext("2d");
const cardsLayer = document.getElementById("cards-layer");
const companion = document.getElementById("companion");
const companionLabel = document.getElementById("companion-label");

const COLOR_MAP = {
  red: "#ef4444", orange: "#f97316", yellow: "#eab308", green: "#22c55e",
  mint: "#34d399", teal: "#14b8a6", cyan: "#06b6d4", blue: "#3b82f6",
  indigo: "#6366f1", purple: "#a855f7", pink: "#ec4899", brown: "#a16207",
  gray: "#9ca3af", white: "#ffffff", black: "#111827",
};

const MAX_DRAWINGS = 24;
const DEFAULT_TTL_MS = 6000;
let drawings = [];
let companionTimer = null;

function resize() {
  const dpr = window.devicePixelRatio || 1;
  canvas.width = Math.floor(window.innerWidth * dpr);
  canvas.height = Math.floor(window.innerHeight * dpr);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
}
window.addEventListener("resize", resize);
resize();

function resolveColor(c, fallback = "#f97316") {
  if (!c) return fallback;
  if (c.startsWith("#")) return c;
  return COLOR_MAP[c.toLowerCase()] || fallback;
}

function toCss(px) {
  const dpr = window.devicePixelRatio || 1;
  return px / dpr;
}

function showCompanion(x, y, label) {
  companion.style.left = `${toCss(x)}px`;
  companion.style.top = `${toCss(y)}px`;
  companionLabel.textContent = label || "Freefall";
  companion.classList.add("visible");
  if (companionTimer) clearTimeout(companionTimer);
  companionTimer = setTimeout(() => companion.classList.remove("visible"), 4000);
}

function removeCard(id) {
  const el = cardsLayer.querySelector(`[data-card-id="${CSS.escape(id)}"]`);
  if (el) el.remove();
}

function clearAll() {
  drawings = [];
  cardsLayer.innerHTML = "";
  companion.classList.remove("visible");
  ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
}

function addDrawing(cmd) {
  const now = performance.now();
  if (cmd.kind === "clear") {
    clearAll();
    return;
  }
  if (cmd.kind === "companion" || cmd.kind === "point") {
    const x = cmd.x ?? cmd.nums?.[0] ?? 100;
    const y = cmd.y ?? cmd.nums?.[1] ?? 100;
    showCompanion(x, y, cmd.label || cmd.text || "Here");
    return;
  }
  if (cmd.kind === "erase") {
    if (cmd.id) {
      drawings = drawings.filter((d) => d.id !== cmd.id);
      removeCard(cmd.id);
    } else if (cmd.nums && cmd.nums.length >= 4) {
      const [ex, ey, ew, eh] = cmd.nums;
      drawings = drawings.filter((d) => {
        const [dx, dy] = d.nums || [0, 0];
        const inside = dx >= ex && dx <= ex + ew && dy >= ey && dy <= ey + eh;
        if (inside && d.id) removeCard(d.id);
        return !inside;
      });
    }
    return;
  }

  const id = cmd.id || `d_${Math.random().toString(36).slice(2, 9)}`;
  drawings = drawings.filter((d) => d.id !== id);
  removeCard(id);

  // Enforce max 24 drawings on screen (oldest non-kept fades first).
  while (drawings.length >= MAX_DRAWINGS) {
    const idx = drawings.findIndex((d) => !d.keep);
    const removed = drawings.splice(idx >= 0 ? idx : 0, 1)[0];
    if (removed) removeCard(removed.id);
  }

  const entry = {
    ...cmd,
    id,
    createdAt: now,
    expiresAt: cmd.keep ? Infinity : now + (cmd.ttl_ms || DEFAULT_TTL_MS),
  };
  drawings.push(entry);

  if (entry.kind === "card" || entry.kind === "answer") {
    const div = document.createElement("div");
    div.className = `glass-card ${entry.kind === "answer" ? "answer" : ""}`;
    div.dataset.cardId = id;
    div.textContent = entry.text || "";
    const cx = entry.nums?.[0] != null ? toCss(entry.nums[0]) : window.innerWidth - 460;
    const cy = entry.nums?.[1] != null ? toCss(entry.nums[1]) : 48;
    div.style.left = `${Math.max(16, Math.min(window.innerWidth - 440, cx))}px`;
    div.style.top = `${Math.max(16, Math.min(window.innerHeight - 160, cy))}px`;
    cardsLayer.appendChild(div);
  }
}

function drawArrow(x1, y1, x2, y2, straight, color, width) {
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineWidth = width;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(x1, y1);
  let angle;
  if (straight) {
    ctx.lineTo(x2, y2);
    angle = Math.atan2(y2 - y1, x2 - x1);
  } else {
    const mx = (x1 + x2) / 2;
    const my = (y1 + y2) / 2 - Math.hypot(x2 - x1, y2 - y1) * 0.16;
    ctx.quadraticCurveTo(mx, my, x2, y2);
    angle = Math.atan2(y2 - my, x2 - mx);
  }
  ctx.stroke();
  const head = 10 + width;
  ctx.beginPath();
  ctx.moveTo(x2, y2);
  ctx.lineTo(x2 - head * Math.cos(angle - Math.PI / 6), y2 - head * Math.sin(angle - Math.PI / 6));
  ctx.lineTo(x2 - head * Math.cos(angle + Math.PI / 6), y2 - head * Math.sin(angle + Math.PI / 6));
  ctx.closePath();
  ctx.fill();
}

function drawLabelPill(x, y, text, color) {
  if (!text) return;
  ctx.font = "600 12px 'Segoe UI', sans-serif";
  const padX = 8;
  const w = ctx.measureText(text).width + padX * 2;
  const h = 22;
  ctx.fillStyle = "rgba(17,18,21,0.88)";
  ctx.strokeStyle = color;
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.roundRect(x, y - h - 4, w, h, 6);
  ctx.fill();
  ctx.stroke();
  ctx.fillStyle = "#fff";
  ctx.fillText(text, x + padX, y - 10);
}

function render(now) {
  ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
  drawings = drawings.filter((d) => {
    if (now >= d.expiresAt) {
      removeCard(d.id);
      return false;
    }
    return true;
  });

  for (const d of drawings) {
    const color = resolveColor(d.color, d.kind === "marker" ? "#facc15" : "#f97316");
    const width = d.width || (d.kind === "marker" ? 16 : 3);
    const fadeLeft = d.expiresAt - now;
    const alpha = d.keep ? 1.0 : Math.min(1.0, fadeLeft / 700);
    ctx.save();
    ctx.globalAlpha = d.kind === "marker" ? alpha * 0.38 : alpha;
    ctx.strokeStyle = color;
    ctx.fillStyle = color;
    ctx.lineWidth = width;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";

    const n = (d.nums || []).map(toCss);
    switch (d.kind) {
      case "badges":
        if (Array.isArray(d.badges)) {
          ctx.font = "700 11px 'Segoe UI', sans-serif";
          for (const b of d.badges.slice(0, 48)) {
            const bx = toCss(b.x);
            const by = toCss(b.y);
            const label = String(b.id);
            const bw = Math.max(20, ctx.measureText(label).width + 10);
            const bh = 18;
            ctx.fillStyle = "rgba(15, 23, 42, 0.92)";
            ctx.strokeStyle = "#f97316";
            ctx.lineWidth = 1.5;
            ctx.beginPath();
            ctx.roundRect(bx - bw / 2, by - bh / 2, bw, bh, 5);
            ctx.fill();
            ctx.stroke();
            ctx.fillStyle = "#ffffff";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText(label, bx, by + 0.5);
          }
          ctx.textAlign = "start";
          ctx.textBaseline = "alphabetic";
        }
        break;
      case "box":
        if (n.length >= 4) {
          ctx.beginPath();
          ctx.roundRect(n[0], n[1], n[2], n[3], 6);
          ctx.stroke();
          drawLabelPill(n[0], n[1], d.text, color);
        }
        break;
      case "circle":
        if (n.length >= 3) {
          ctx.beginPath();
          ctx.arc(n[0], n[1], n[2], 0, Math.PI * 2);
          ctx.stroke();
          drawLabelPill(n[0] - n[2], n[1] - n[2], d.text, color);
        }
        break;
      case "ellipse":
        if (n.length >= 4) {
          ctx.beginPath();
          ctx.ellipse(n[0] + n[2] / 2, n[1] + n[3] / 2, n[2] / 2, n[3] / 2, 0, 0, Math.PI * 2);
          ctx.stroke();
          drawLabelPill(n[0], n[1], d.text, color);
        }
        break;
      case "line":
        if (n.length >= 4) {
          ctx.beginPath();
          ctx.moveTo(n[0], n[1]);
          ctx.lineTo(n[2], n[3]);
          ctx.stroke();
        }
        break;
      case "arrow":
        if (n.length >= 4) {
          drawArrow(n[0], n[1], n[2], n[3], !!d.straight, color, width);
          drawLabelPill(n[0], n[1], d.text, color);
        }
        break;
      case "stroke":
        if (n.length >= 4) {
          ctx.beginPath();
          ctx.moveTo(n[0], n[1]);
          for (let i = 2; i < n.length; i += 2) ctx.lineTo(n[i], n[i + 1]);
          ctx.stroke();
        }
        break;
      case "pen":
      case "marker":
        if (n.length >= 4) {
          const speed = d.speed || 500;
          const elapsedS = (now - d.createdAt) / 1000;
          const maxPts = Math.max(2, Math.floor((elapsedS * speed) / 18) * 2);
          let cx = n[0], cy = n[1];
          ctx.beginPath();
          ctx.moveTo(cx, cy);
          for (let i = 2; i < Math.min(n.length, maxPts); i += 2) {
            cx += n[i];
            cy += n[i + 1];
            ctx.lineTo(cx, cy);
          }
          ctx.stroke();
        }
        break;
      case "step":
        if (n.length >= 2) {
          ctx.beginPath();
          ctx.arc(n[0], n[1], 14, 0, Math.PI * 2);
          ctx.fill();
          ctx.fillStyle = "#fff";
          ctx.font = "700 13px 'Segoe UI', sans-serif";
          ctx.textAlign = "center";
          ctx.textBaseline = "middle";
          ctx.fillText(String(d.step_num ?? 1), n[0], n[1]);
          ctx.textAlign = "left";
          ctx.textBaseline = "alphabetic";
          drawLabelPill(n[0] + 18, n[1] + 10, d.text, color);
        }
        break;
      case "label":
      case "text":
        if (n.length >= 2) {
          drawLabelPill(n[0], n[1], d.text, color);
        }
        break;
    }
    ctx.restore();
  }
  requestAnimationFrame(render);
}
requestAnimationFrame(render);

// Listen for overlay commands from Tauri backend.
if (window.__TAURI__?.event) {
  window.__TAURI__.event.listen("ff:overlay", ({ payload }) => {
    if (!payload) return;
    if (payload.kind === "ink" && payload.ink) {
      const ink = payload.ink;
      const p = ink.params || {};
      const mapped = {
        kind: ink.shape === "rect" ? "box" : ink.shape,
        color: ink.color,
        ttl_ms: ink.ttl_ms,
        keep: false,
        text: p.text,
        nums:
          ink.shape === "circle" ? [p.x, p.y, p.r || 24]
          : ink.shape === "rect" ? [p.x, p.y, p.w, p.h]
          : ink.shape === "arrow" || ink.shape === "line" ? [p.x1, p.y1, p.x2, p.y2]
          : [p.x, p.y],
      };
      addDrawing(mapped);
      return;
    }
    addDrawing(payload);
  });
}
