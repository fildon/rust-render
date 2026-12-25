import init, { Renderer } from "../pkg/rust_render";

// Draw at full resolution up to this many pixels, then let the browser scale
const maxPixels = 1_300_000;

const canvas = document.querySelector("canvas")!;
const context = canvas.getContext("2d", { alpha: false })!;

const { memory } = await init({ module_or_path: "rust_render_bg.wasm" });

const fitToScreen = () => {
  const { innerWidth, innerHeight, devicePixelRatio } = window;
  const scale = Math.min(
    devicePixelRatio,
    Math.sqrt(maxPixels / (innerWidth * innerHeight)),
  );
  canvas.width = Math.max(1, Math.round(innerWidth * scale));
  canvas.height = Math.max(1, Math.round(innerHeight * scale));
  return new Renderer(canvas.width, canvas.height);
};

let renderer = fitToScreen();
window.addEventListener("resize", () => {
  renderer.free();
  renderer = fitToScreen();
});

const paintFrame = (timestamp: number) => {
  renderer.render(timestamp);
  const { width, height } = canvas;
  const pixels = new Uint8ClampedArray(
    memory.buffer,
    renderer.pixels(),
    width * height * 4,
  );
  context.putImageData(new ImageData(pixels, width, height), 0, 0);
  requestAnimationFrame(paintFrame);
};
requestAnimationFrame(paintFrame);
