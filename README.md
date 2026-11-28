# Simple Molecule Viewer

**[Live Demo](https://frandelber.github.io/molecule_viewer/web/)**

<table>
  <tr>
    <td>
      <img src="naphthalene.png" alt="Naphthalene 3D Molecule Preview" width="460" />
    </td>
    <td align="center" valign="middle">
      <img src="qr.png" alt="Scan to open Molecule Viewer on mobile" width="140" />
      <br />
      <sub>Scan for mobile demo</sub>
    </td>
  </tr>
</table>

A 3D molecule viewer powered by a shared **Rust core library** (`molecule_viewer`), usable both from native Rust clients and in the browser via **WebAssembly (`wasm-bindgen`) + WebGL2**. Supports MDL `.mol` (V2000) files with an extensible format structure.

## Features

* **Zero-copy WebGL2 rendering:** Exposes raw `Float32Array` pointers directly from WebAssembly memory without serialization overhead.
* **Interactive 3D controls:** Orbit/zoom camera, sample selector, local file picker, and drag-and-drop support.
* **Bond multiplicity & coloring:** Renders single, double, triple, and aromatic bonds with CPK-colored atom spheres.
* **Dual-target core:** Run geometry parsing natively via CLI or compile to WebAssembly.

## Prerequisites & Setup

1. **Install Rust & Cargo** (Rust 1.78+ required for `Cargo.lock` v4):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://rustup.rs | sh
   ```
2. **Add WebAssembly target & `wasm-pack`**:
   ```bash
   rustup target add wasm32-unknown-unknown
   cargo install wasm-pack
   ```
3. **Make & Python 3** (used by the `Makefile` for builds and local HTTP serving).

## Build & Run

```bash
git clone git@github.com:frandelber/molecule_viewer.git
cd molecule_viewer

cargo test
cargo run --example inspect_mol -- samples/ethanol.mol
make wasm
make serve # Builds WASM, starts local server at http://localhost:8080/web/
```

> **Adding samples:** Drop `.mol` files into `samples/` and run `make manifest` to update the web viewer list.

## Architecture

* **`src/elements.rs` & `src/molecule.rs`**: CPK colors, radii, and format-agnostic GPU buffers.
* **`src/formats/mol.rs`**: MDL V2000 `.mol` parser.
* **`src/wasm.rs` & `web/`**: `WasmMolecule` zero-copy bindings and WebGL2 ball-and-stick viewer.
* **`examples/inspect_mol.rs`**: Native CLI inspection tool.

