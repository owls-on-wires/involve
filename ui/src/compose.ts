// The panels over the 3-D view drawn into a picture of it (1.2.0: the
// image out, with or without the panels).  The browser gives a page no picture
// of its own DOM, so the panels are drawn again here from what the page
// has laid out: each element's box (its background, a gradient's stops, a
// border), each line of its text where the browser put it (a word at a
// time, measured with a Range, so wrapping and ellipses are the page's),
// and an SVG (the corner axes, the plot's strip) as an image of itself
// with its computed styles written in.  Not a general renderer: what the
// view's panels use (flat colours, one linear gradient, text, SVG lines
// and paths), at the picture's multiple of the page's pixels.
//
// Not pure (it reads the page's layout), so it has no unit test: the e2e
// suite checks a picture with panels against the page's own pixels
// (export.spec.ts).  Its arithmetic is export.ts's (gradientStops).

import { gradientStops } from "./export";

/** A colour CSS computed, or null when it is transparent. */
function paint(c: string): string | null {
  if (!c || c === "transparent") return null;
  const m = /^rgba\((?:[^,]+,){3}\s*([\d.]+)\)$/.exec(c);
  return m && Number(m[1]) === 0 ? null : c;
}

/** Whether an element is drawn: not hidden, displayed, visible, of size. */
function shown(el: Element, cs: CSSStyleDeclaration): boolean {
  if (el instanceof HTMLElement && el.hidden) return false;
  if (cs.display === "none" || cs.visibility === "hidden") return false;
  const r = el.getBoundingClientRect();
  return r.width > 0 && r.height > 0;
}

/** An SVG drawn as an image of itself: a copy with each element's
 *  computed stroke, fill and text styles written in (a picture of an SVG
 *  sees no stylesheet), at `k` times its size so its lines stay sharp. */
async function drawSvg(ctx: CanvasRenderingContext2D, svg: SVGSVGElement, k: number): Promise<void> {
  const r = svg.getBoundingClientRect();
  const copy = svg.cloneNode(true) as SVGSVGElement;
  const from = [svg, ...svg.querySelectorAll("*")];
  const to = [copy, ...copy.querySelectorAll("*")];
  from.forEach((el, i) => {
    const c = to[i];
    if (!(c instanceof SVGElement)) return;
    const cs = getComputedStyle(el);
    const nonScaling = el.getAttribute("vector-effect") === "non-scaling-stroke";
    const sw = parseFloat(cs.strokeWidth);
    const style = [
      `stroke:${cs.stroke}`,
      `fill:${cs.fill}`,
      // a stroke drawn in screen pixels is k pixels in the picture
      `stroke-width:${nonScaling && Number.isFinite(sw) ? `${sw * k}px` : cs.strokeWidth}`,
      `stroke-dasharray:${cs.strokeDasharray === "none" || !nonScaling ? cs.strokeDasharray : cs.strokeDasharray.split(/[ ,]+/).map((x) => `${parseFloat(x) * k}px`).join(" ")}`,
      `opacity:${cs.opacity}`,
      `visibility:${cs.visibility}`,
      `font-size:${cs.fontSize}`,
      `font-family:${cs.fontFamily.replace(/"/g, "'")}`,
      `font-weight:${cs.fontWeight}`,
    ];
    c.setAttribute("style", style.join(";"));
  });
  copy.setAttribute("xmlns", "http://www.w3.org/2000/svg");
  copy.setAttribute("width", String(r.width * k));
  copy.setAttribute("height", String(r.height * k));
  const img = new Image();
  img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(copy))}`;
  try {
    await img.decode();
  } catch {
    return; // an SVG the browser cannot draw as an image: left out, not a failed picture
  }
  ctx.drawImage(img, r.left, r.top, r.width, r.height);
}

/** An element's own box: its background (a colour or a left-to-right
 *  gradient) and its borders. */
function drawBox(ctx: CanvasRenderingContext2D, el: Element, cs: CSSStyleDeclaration): void {
  const r = el.getBoundingClientRect();
  const bg = paint(cs.backgroundColor);
  if (bg) {
    ctx.fillStyle = bg;
    ctx.fillRect(r.left, r.top, r.width, r.height);
  }
  const stops = cs.backgroundImage !== "none" ? gradientStops(cs.backgroundImage) : null;
  if (stops) {
    const g = ctx.createLinearGradient(r.left, 0, r.right, 0);
    for (const s of stops) g.addColorStop(Math.min(Math.max(s.at, 0), 1), s.colour);
    ctx.fillStyle = g;
    ctx.fillRect(r.left, r.top, r.width, r.height);
  }
  const sides: [string, string, number, number, number, number][] = [
    [cs.borderTopWidth, cs.borderTopColor, r.left, r.top, r.width, parseFloat(cs.borderTopWidth)],
    [cs.borderBottomWidth, cs.borderBottomColor, r.left, r.bottom - parseFloat(cs.borderBottomWidth), r.width, parseFloat(cs.borderBottomWidth)],
    [cs.borderLeftWidth, cs.borderLeftColor, r.left, r.top, parseFloat(cs.borderLeftWidth), r.height],
    [cs.borderRightWidth, cs.borderRightColor, r.right - parseFloat(cs.borderRightWidth), r.top, parseFloat(cs.borderRightWidth), r.height],
  ];
  for (const [w, c, x, y, bw, bh] of sides) {
    const col = paint(c);
    if (!(parseFloat(w) > 0) || !col) continue;
    ctx.fillStyle = col;
    ctx.fillRect(x, y, bw, bh);
  }
}

/** A text node's lines where the browser laid them: its words measured
 *  one at a time, those on one line drawn together from the first's left.
 *  An element that cuts its text (overflow hidden) clips it to its box. */
function drawText(ctx: CanvasRenderingContext2D, node: Text, cs: CSSStyleDeclaration): void {
  const text = node.data;
  const colour = paint(cs.color);
  if (!colour || !text.trim()) return;
  ctx.font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
  ctx.fillStyle = colour;
  ctx.textBaseline = "middle";
  const range = document.createRange();
  const lines: { top: number; mid: number; left: number; from: number; to: number }[] = [];
  const word = /\S+/g;
  let m: RegExpExecArray | null;
  while ((m = word.exec(text))) {
    range.setStart(node, m.index);
    range.setEnd(node, m.index + m[0].length);
    const rect = range.getClientRects()[0];
    if (!rect || rect.width === 0) continue;
    const last = lines[lines.length - 1];
    if (last && Math.abs(last.top - rect.top) < 1) last.to = m.index + m[0].length;
    else lines.push({ top: rect.top, mid: rect.top + rect.height / 2, left: rect.left, from: m.index, to: m.index + m[0].length });
  }
  range.detach();
  for (const l of lines) ctx.fillText(text.slice(l.from, l.to), l.left, l.mid);
}

/** Every element under `el` drawn in order (a parent's box under its
 *  children), each clipped to the boxes of the ancestors that cut their
 *  content. */
async function drawTree(ctx: CanvasRenderingContext2D, el: Element, k: number): Promise<void> {
  const cs = getComputedStyle(el);
  if (!shown(el, cs)) return;
  if (el instanceof SVGSVGElement) {
    if (!el.querySelector("use")) await drawSvg(ctx, el, k);
    return;
  }
  ctx.save();
  ctx.globalAlpha *= Number(cs.opacity) || 0;
  drawBox(ctx, el, cs);
  if (cs.overflow !== "visible") {
    const r = el.getBoundingClientRect();
    ctx.beginPath();
    ctx.rect(r.left, r.top, r.width, r.height);
    ctx.clip();
  }
  for (const c of el.childNodes) {
    if (c instanceof Text) drawText(ctx, c, cs);
    else if (c instanceof Element) await drawTree(ctx, c, k);
  }
  ctx.restore();
}

/** The panels `roots` drawn over a picture of the view: `view` the view's
 *  box on the page (the picture's origin), `k` the picture's multiple of
 *  the page's pixels. */
export async function paintPanels(ctx: CanvasRenderingContext2D, view: DOMRect, k: number, roots: readonly Element[]): Promise<void> {
  ctx.save();
  ctx.scale(k, k);
  ctx.translate(-view.left, -view.top);
  ctx.beginPath();
  ctx.rect(view.left, view.top, view.width, view.height);
  ctx.clip();
  for (const r of roots) await drawTree(ctx, r, k);
  ctx.restore();
}
