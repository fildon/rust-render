// pkg/rust_render.js
var Renderer = class {
  __destroy_into_raw() {
    const ptr = this.__wbg_ptr;
    this.__wbg_ptr = 0;
    RendererFinalization.unregister(this);
    return ptr;
  }
  free() {
    const ptr = this.__destroy_into_raw();
    wasm.__wbg_renderer_free(ptr, 0);
  }
  /**
   * @param {number} width
   * @param {number} height
   */
  constructor(width, height) {
    const ret = wasm.renderer_new(width, height);
    this.__wbg_ptr = ret;
    RendererFinalization.register(this, this.__wbg_ptr, this);
    return this;
  }
  /**
   * Where the pixels are in memory, so that they can be read without a copy
   * @returns {number}
   */
  pixels() {
    const ret = wasm.renderer_pixels(this.__wbg_ptr);
    return ret >>> 0;
  }
  /**
   * @param {number} timestamp
   */
  render(timestamp) {
    wasm.renderer_render(this.__wbg_ptr, timestamp);
  }
};
if (Symbol.dispose) Renderer.prototype[Symbol.dispose] = Renderer.prototype.free;
function __wbg_get_imports() {
  const import0 = {
    __proto__: null,
    __wbg___wbindgen_throw_a69a1cfc42edeaa0: function(arg0, arg1) {
      throw new Error(getStringFromWasm0(arg0, arg1));
    },
    __wbindgen_init_externref_table: function() {
      const table = wasm.__wbindgen_externrefs;
      table.set(0, void 0);
      table.set(1024, void 0);
      table.set(1025, null);
      table.set(1026, true);
      table.set(1027, false);
    }
  };
  return {
    __proto__: null,
    "./rust_render_bg.js": import0
  };
}
var RendererFinalization = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((ptr) => wasm.__wbg_renderer_free(ptr, 1));
function getStringFromWasm0(ptr, len) {
  ptr = ptr >>> 0;
  if (len <= 12) {
    const mem = getUint8ArrayMemory0();
    const end = ptr + len;
    let str = "";
    let i = ptr;
    for (; i + 4 <= end; i += 4) {
      const a = mem[i], b = mem[i + 1], c = mem[i + 2], d = mem[i + 3];
      if ((a | b | c | d) > 127) break;
      str += String.fromCharCode(a, b, c, d);
    }
    for (; i < end; i++) {
      if (mem[i] > 127) break;
      str += String.fromCharCode(mem[i]);
    }
    if (i === end) return str;
  }
  return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}
var cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
  if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
    cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
  }
  return cachedUint8ArrayMemory0;
}
var cachedTextDecoder = new TextDecoder("utf-8", { ignoreBOM: true });
cachedTextDecoder.decode();
var MAX_SAFARI_DECODE_BYTES = 2146435072;
var numBytesDecoded = 0;
function decodeText(bytes) {
  numBytesDecoded += bytes.length;
  if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
    cachedTextDecoder = new TextDecoder("utf-8", { ignoreBOM: true });
    cachedTextDecoder.decode();
    numBytesDecoded = bytes.length;
  }
  return cachedTextDecoder.decode(bytes);
}
var wasmModule;
var wasmInstance;
var wasm;
function __wbg_finalize_init(instance, module) {
  wasmInstance = instance;
  wasm = instance.exports;
  wasmModule = module;
  cachedUint8ArrayMemory0 = null;
  wasm.__wbindgen_start();
  return wasm;
}
async function __wbg_load(module, imports) {
  if (typeof Response === "function" && module instanceof Response) {
    if (!module.ok) {
      throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
    }
    if (typeof WebAssembly.instantiateStreaming === "function") {
      try {
        return await WebAssembly.instantiateStreaming(module, imports);
      } catch (e) {
        const validResponse = expectedResponseType(module.type);
        if (validResponse && module.headers.get("Content-Type") !== "application/wasm") {
          console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);
        } else {
          throw e;
        }
      }
    }
    const bytes = await module.arrayBuffer();
    return await WebAssembly.instantiate(bytes, imports);
  } else {
    const instance = await WebAssembly.instantiate(module, imports);
    if (instance instanceof WebAssembly.Instance) {
      return { instance, module };
    } else {
      return instance;
    }
  }
  function expectedResponseType(type) {
    switch (type) {
      case "basic":
      case "cors":
      case "default":
        return true;
    }
    return false;
  }
}
var __wbg_init_promise;
async function __wbg_init(module_or_path) {
  if (wasm !== void 0) return wasm;
  if (__wbg_init_promise === void 0) {
    __wbg_init_promise = __wbg_init_once(module_or_path);
    __wbg_init_promise.catch(() => {
      __wbg_init_promise = void 0;
    });
  }
  return __wbg_init_promise;
}
async function __wbg_init_once(module_or_path) {
  if (module_or_path !== void 0) {
    if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
      ({ module_or_path } = module_or_path);
    } else {
      console.warn("using deprecated parameters for the initialization function; pass a single object instead");
    }
  }
  if (module_or_path === void 0) {
    module_or_path = new URL("rust_render_bg.wasm", import.meta.url);
  }
  const imports = __wbg_get_imports();
  if (typeof module_or_path === "string" || typeof Request === "function" && module_or_path instanceof Request || typeof URL === "function" && module_or_path instanceof URL) {
    module_or_path = fetch(module_or_path);
  }
  const { instance, module } = await __wbg_load(await module_or_path, imports);
  return __wbg_finalize_init(instance, module);
}

// src/index.ts
var maxPixels = 13e5;
var canvas = document.querySelector("canvas");
var context = canvas.getContext("2d", { alpha: false });
var { memory } = await __wbg_init({ module_or_path: "rust_render_bg.wasm" });
var fitToScreen = () => {
  const { innerWidth, innerHeight, devicePixelRatio } = window;
  const scale = Math.min(
    devicePixelRatio,
    Math.sqrt(maxPixels / (innerWidth * innerHeight))
  );
  canvas.width = Math.max(1, Math.round(innerWidth * scale));
  canvas.height = Math.max(1, Math.round(innerHeight * scale));
  return new Renderer(canvas.width, canvas.height);
};
var renderer = fitToScreen();
window.addEventListener("resize", () => {
  renderer.free();
  renderer = fitToScreen();
});
var paintFrame = (timestamp) => {
  renderer.render(timestamp);
  const { width, height } = canvas;
  const pixels = new Uint8ClampedArray(
    memory.buffer,
    renderer.pixels(),
    width * height * 4
  );
  context.putImageData(new ImageData(pixels, width, height), 0, 0);
  requestAnimationFrame(paintFrame);
};
requestAnimationFrame(paintFrame);
