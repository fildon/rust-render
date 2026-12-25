# Rust Render

An animated [Julia set](https://en.wikipedia.org/wiki/Julia_set), rendered in Rust and WebAssembly.

See it at https://rupertmckay.com/rust-render/

## Local development

You need [Rust](https://rust-lang.org/tools/install/) and [pnpm](https://pnpm.io/).

```sh
pnpm install
pnpm dev
```

Then open http://localhost:8004

```sh
pnpm test
```

- `src/lib.rs` works out how quickly each point escapes
- `src/palette.rs` turns that into a colour
- `src/index.ts` puts the pixels on the page

## Thanks

This started from the [wasm-bindgen docs](https://rustwasm.github.io/wasm-bindgen/examples/julia.html), which have a thorough collection of examples.
