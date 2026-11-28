use wasm_bindgen::prelude::*;

use crate::molecule::Molecule;

/// WebAssembly wrapper exposing flat GPU buffers from `Molecule` with zero copy.
#[wasm_bindgen]
pub struct WasmMolecule {
    inner: Molecule,
}

#[wasm_bindgen]
impl WasmMolecule {
    /// Parses an MDL `.mol` (V2000) string into a `WasmMolecule`.
    #[wasm_bindgen(constructor)]
    pub fn from_mol(input: &str) -> Result<WasmMolecule, JsValue> {
        Molecule::from_mol(input)
            .map(|inner| WasmMolecule { inner })
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn name(&self) -> String {
        self.inner.name().to_string()
    }

    pub fn atom_count(&self) -> usize {
        self.inner.atom_count()
    }

    pub fn bond_count(&self) -> usize {
        self.inner.bond_count()
    }

    pub fn bond_instance_count(&self) -> usize {
        self.inner.bond_instance_count()
    }

    pub fn bounding_radius(&self) -> f32 {
        self.inner.bounding_radius()
    }

    /// Pointer to `[x, y, z, radius, r, g, b, ...]` inside WASM linear memory.
    pub fn atoms_ptr(&self) -> *const f32 {
        self.inner.atom_buffer().as_ptr()
    }

    /// Number of `f32` elements in the atom buffer (`atom_count * 7`).
    pub fn atoms_len(&self) -> usize {
        self.inner.atom_buffer().len()
    }

    /// Pointer to `[ax, ay, az, bx, by, bz, radius, ...]` inside WASM linear memory.
    pub fn bonds_ptr(&self) -> *const f32 {
        self.inner.bond_buffer().as_ptr()
    }

    /// Number of `f32` elements in the bond buffer (`bond_instance_count * 7`).
    pub fn bonds_len(&self) -> usize {
        self.inner.bond_buffer().len()
    }
}
