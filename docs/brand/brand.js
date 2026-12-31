// <div class="name" style="--s: 200px"></div> becomes the name.
for (const el of document.querySelectorAll('.name')) {
  const strip = (h) => `<i class="torn" data-teeth="3" style="height: calc(var(--s) * ${h})"></i>`;
  el.innerHTML = `<span>ti</span>${strip(0.95)}${strip(1.24)}<span>r</span><b></b>${strip(1.08)}${strip(0.86)}`;
}
// Paper torn along the bottom, in whole teeth.
for (const el of document.querySelectorAll('.torn')) {
  const { width: w, height: h } = el.getBoundingClientRect();
  const teeth = el.dataset.teeth ?? Math.round(w / 15);
  const step = w / teeth / 2;
  const edge = Array.from({ length: teeth * 2 + 1 }, (_, i) => `${w - i * step}px ${h - (i % 2) * step}px`);
  el.style.clipPath = `polygon(0 0, ${w}px 0, ${edge.join(', ')})`;
}
