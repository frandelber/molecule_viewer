use crate::formats::{mol::parse_mol_v2000, MolError};

/// Number of `f32` values stored per atom in `atom_buffer`:
/// `[x, y, z, radius, r, g, b]`.
pub const ATOM_STRIDE_FLOATS: usize = 7;

/// Number of `f32` values stored per bond cylinder in `bond_buffer`:
/// `[ax, ay, az, bx, by, bz, radius]`.
pub const BOND_STRIDE_FLOATS: usize = 7;

/// Chemical bond order from MDL `.mol` files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BondOrder {
    Single = 1,
    Double = 2,
    Triple = 3,
    Aromatic = 4,
}

impl BondOrder {
    pub fn from_u8(val: u8) -> Self {
        match val {
            2 => BondOrder::Double,
            3 => BondOrder::Triple,
            4 => BondOrder::Aromatic,
            _ => BondOrder::Single,
        }
    }
}

/// A single atom in 3D space.
#[derive(Debug, Clone, PartialEq)]
pub struct Atom {
    pub element: String,
    pub position: [f32; 3],
    pub radius: f32,
    pub color: [f32; 3],
}

/// A bond between two 0-based atom indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bond {
    pub atom_a: u32,
    pub atom_b: u32,
    pub order: BondOrder,
}

/// Format-agnostic 3D molecule model plus flat GPU-ready instance buffers.
#[derive(Debug, Clone)]
pub struct Molecule {
    name: String,
    atoms: Vec<Atom>,
    bonds: Vec<Bond>,
    bounding_radius: f32,
    atom_buffer: Vec<f32>,
    bond_buffer: Vec<f32>,
}

impl Molecule {
    /// Builds a centered `Molecule` and populates its flat GPU buffers.
    pub fn new(name: String, mut atoms: Vec<Atom>, bonds: Vec<Bond>) -> Self {
        let bounding_radius = center_atoms_and_radius(&mut atoms);
        let atom_buffer = build_atom_buffer(&atoms);
        let bond_buffer = build_bond_buffer(&atoms, &bonds);

        Self {
            name,
            atoms,
            bonds,
            bounding_radius,
            atom_buffer,
            bond_buffer,
        }
    }

    /// Parses an MDL `.mol` (V2000) string into a `Molecule`.
    pub fn from_mol(input: &str) -> Result<Self, MolError> {
        parse_mol_v2000(input)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }

    pub fn bonds(&self) -> &[Bond] {
        &self.bonds
    }

    pub fn atom_count(&self) -> usize {
        self.atoms.len()
    }

    pub fn bond_count(&self) -> usize {
        self.bonds.len()
    }

    pub fn bond_instance_count(&self) -> usize {
        self.bond_buffer.len() / BOND_STRIDE_FLOATS
    }

    pub fn bounding_radius(&self) -> f32 {
        self.bounding_radius
    }

    pub fn atom_buffer(&self) -> &[f32] {
        &self.atom_buffer
    }

    pub fn bond_buffer(&self) -> &[f32] {
        &self.bond_buffer
    }
}

fn center_atoms_and_radius(atoms: &mut [Atom]) -> f32 {
    if atoms.is_empty() {
        return 1.0;
    }

    let n = atoms.len() as f32;
    let mut center = [0.0_f32; 3];
    for atom in atoms.iter() {
        center[0] += atom.position[0];
        center[1] += atom.position[1];
        center[2] += atom.position[2];
    }
    center[0] /= n;
    center[1] /= n;
    center[2] /= n;

    let mut max_extent = 0.5_f32;
    for atom in atoms.iter_mut() {
        atom.position[0] -= center[0];
        atom.position[1] -= center[1];
        atom.position[2] -= center[2];
        let dist = (atom.position[0].powi(2)
            + atom.position[1].powi(2)
            + atom.position[2].powi(2))
        .sqrt()
            + atom.radius;
        if dist > max_extent {
            max_extent = dist;
        }
    }
    max_extent
}

fn build_atom_buffer(atoms: &[Atom]) -> Vec<f32> {
    let mut buf = Vec::with_capacity(atoms.len() * ATOM_STRIDE_FLOATS);
    for atom in atoms {
        buf.extend_from_slice(&[
            atom.position[0],
            atom.position[1],
            atom.position[2],
            atom.radius,
            atom.color[0],
            atom.color[1],
            atom.color[2],
        ]);
    }
    buf
}

fn lerp_point(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn build_bond_buffer(atoms: &[Atom], bonds: &[Bond]) -> Vec<f32> {
    let mut buf = Vec::with_capacity(bonds.len() * BOND_STRIDE_FLOATS);
    for bond in bonds {
        let a = atoms[bond.atom_a as usize].position;
        let b = atoms[bond.atom_b as usize].position;
        let perp = perpendicular_offset(a, b);

        match bond.order {
            BondOrder::Single => {
                push_cylinder(&mut buf, a, b, 0.085);
            }
            BondOrder::Double => {
                let d = 0.085;
                let a1 = offset_point(a, perp, d);
                let b1 = offset_point(b, perp, d);
                let a2 = offset_point(a, perp, -d);
                let b2 = offset_point(b, perp, -d);
                push_cylinder(&mut buf, a1, b1, 0.052);
                push_cylinder(&mut buf, a2, b2, 0.052);
            }
            BondOrder::Triple => {
                let d = 0.11;
                push_cylinder(&mut buf, a, b, 0.044);
                push_cylinder(&mut buf, offset_point(a, perp, d), offset_point(b, perp, d), 0.044);
                push_cylinder(&mut buf, offset_point(a, perp, -d), offset_point(b, perp, -d), 0.044);
            }
            BondOrder::Aromatic => {
                let d = 0.095;
                push_cylinder(
                    &mut buf,
                    offset_point(a, perp, -d * 0.4),
                    offset_point(b, perp, -d * 0.4),
                    0.065,
                );
                for t in [0.12_f32, 0.42, 0.72] {
                    let p0 = lerp_point(offset_point(a, perp, d), offset_point(b, perp, d), t);
                    let p1 = lerp_point(offset_point(a, perp, d), offset_point(b, perp, d), t + 0.16);
                    push_cylinder(&mut buf, p0, p1, 0.032);
                }
            }
        }
    }
    buf
}

fn push_cylinder(buf: &mut Vec<f32>, a: [f32; 3], b: [f32; 3], radius: f32) {
    buf.extend_from_slice(&[a[0], a[1], a[2], b[0], b[1], b[2], radius]);
}

fn offset_point(p: [f32; 3], dir: [f32; 3], scale: f32) -> [f32; 3] {
    [
        p[0] + dir[0] * scale,
        p[1] + dir[1] * scale,
        p[2] + dir[2] * scale,
    ]
}

fn perpendicular_offset(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let dz = b[2] - a[2];
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    if len < 1e-6 {
        return [1.0, 0.0, 0.0];
    }
    let dir = [dx / len, dy / len, dz / len];
    // Pick a reference vector not parallel to `dir`.
    let up = if dir[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let cx = dir[1] * up[2] - dir[2] * up[1];
    let cy = dir[2] * up[0] - dir[0] * up[2];
    let cz = dir[0] * up[1] - dir[1] * up[0];
    let clen = (cx * cx + cy * cy + cz * cz).sqrt();
    if clen < 1e-6 {
        [1.0, 0.0, 0.0]
    } else {
        [cx / clen, cy / clen, cz / clen]
    }
}
