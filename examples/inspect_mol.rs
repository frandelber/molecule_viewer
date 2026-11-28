use std::env;
use std::fs;
use std::process;

use molecule_viewer::Molecule;

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: cargo run --example inspect_mol -- <path/to/file.mol>");
        process::exit(1);
    });

    let content = fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("Failed to read {path}: {e}");
        process::exit(1);
    });

    let mol = Molecule::from_mol(&content).unwrap_or_else(|e| {
        eprintln!("Failed to parse {path}: {e}");
        process::exit(1);
    });

    println!(
        "Molecule: '{}' | atoms: {} | bonds: {} ({} cylinders) | radius: {:.3}",
        mol.name(),
        mol.atom_count(),
        mol.bond_count(),
        mol.bond_instance_count(),
        mol.bounding_radius()
    );

    for (i, atom) in mol.atoms().iter().enumerate() {
        println!(
            "  [{i}] {:<2} pos=({:+.3}, {:+.3}, {:+.3}) r={:.2}",
            atom.element, atom.position[0], atom.position[1], atom.position[2], atom.radius
        );
    }
}
