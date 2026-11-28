use crate::elements::lookup_element;
use crate::formats::MolError;
use crate::molecule::{Atom, Bond, BondOrder, Molecule};

/// Parses an MDL Molfile (V2000) into a centered `Molecule`.
pub fn parse_mol_v2000(input: &str) -> Result<Molecule, MolError> {
    let lines: Vec<&str> = input.lines().collect();
    if lines.len() < 4 {
        return Err(MolError::UnexpectedEof("header and counts line"));
    }

    let name = {
        let raw = lines[0].trim();
        if raw.is_empty() {
            "Untitled Molecule".to_string()
        } else {
            raw.to_string()
        }
    };

    let counts_line = lines[3];
    if counts_line.contains("V3000") {
        return Err(MolError::UnsupportedVersion("V3000".to_string()));
    }

    let (atom_count, bond_count) = parse_counts(counts_line)?;
    let atom_start = 4;
    let bond_start = atom_start + atom_count;
    let total_needed = bond_start + bond_count;

    if lines.len() < total_needed {
        return Err(MolError::UnexpectedEof("atom or bond block"));
    }

    let mut atoms = Vec::with_capacity(atom_count);
    for (idx, &line) in lines[atom_start..bond_start].iter().enumerate() {
        atoms.push(parse_atom_line(line, atom_start + idx + 1)?);
    }

    let mut bonds = Vec::with_capacity(bond_count);
    for (idx, &line) in lines[bond_start..total_needed].iter().enumerate() {
        bonds.push(parse_bond_line(line, bond_start + idx + 1, atom_count)?);
    }

    Ok(Molecule::new(name, atoms, bonds))
}

fn parse_counts(line: &str) -> Result<(usize, usize), MolError> {
    // Fixed-width V2000 counts: aaabbb...
    if line.len() >= 6 {
        if let (Ok(atoms), Ok(bonds)) = (
            line[0..3].trim().parse::<usize>(),
            line[3..6].trim().parse::<usize>(),
        ) {
            return Ok((atoms, bonds));
        }
    }

    // Fallback for whitespace-separated counts lines.
    let mut parts = line.split_whitespace();
    let atoms = parts
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| MolError::InvalidCountsLine(line.to_string()))?;
    let bonds = parts
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| MolError::InvalidCountsLine(line.to_string()))?;
    Ok((atoms, bonds))
}

fn parse_atom_line(line: &str, line_num: usize) -> Result<Atom, MolError> {
    let (x, y, z, symbol) = if line.len() >= 34 {
        let x = parse_f32(&line[0..10], line_num, "x coordinate")?;
        let y = parse_f32(&line[10..20], line_num, "y coordinate")?;
        let z = parse_f32(&line[20..30], line_num, "z coordinate")?;
        let symbol = line[31..34].trim();
        (x, y, z, symbol)
    } else {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            return Err(MolError::InvalidAtomLine {
                line: line_num,
                detail: "expected x, y, z, and element symbol".to_string(),
            });
        }
        let x = parse_f32(parts[0], line_num, "x coordinate")?;
        let y = parse_f32(parts[1], line_num, "y coordinate")?;
        let z = parse_f32(parts[2], line_num, "z coordinate")?;
        (x, y, z, parts[3])
    };

    if symbol.is_empty() {
        return Err(MolError::InvalidAtomLine {
            line: line_num,
            detail: "missing element symbol".to_string(),
        });
    }

    let style = lookup_element(symbol);
    Ok(Atom {
        element: symbol.to_string(),
        position: [x, y, z],
        radius: style.radius,
        color: style.color,
    })
}

fn parse_bond_line(line: &str, line_num: usize, atom_count: usize) -> Result<Bond, MolError> {
    let (a1, a2, order_raw) = if line.len() >= 9 {
        let a1 = parse_usize(&line[0..3], line_num, "first atom index")?;
        let a2 = parse_usize(&line[3..6], line_num, "second atom index")?;
        let order = parse_u8(&line[6..9], line_num, "bond type")?;
        (a1, a2, order)
    } else {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(MolError::InvalidBondLine {
                line: line_num,
                detail: "expected atom1, atom2, and bond type".to_string(),
            });
        }
        let a1 = parse_usize(parts[0], line_num, "first atom index")?;
        let a2 = parse_usize(parts[1], line_num, "second atom index")?;
        let order = parse_u8(parts[2], line_num, "bond type")?;
        (a1, a2, order)
    };

    if a1 == 0 || a1 > atom_count || a2 == 0 || a2 > atom_count || a1 == a2 {
        return Err(MolError::InvalidBondLine {
            line: line_num,
            detail: format!("bond indices ({a1}, {a2}) out of range 1..={atom_count}"),
        });
    }

    Ok(Bond {
        atom_a: (a1 - 1) as u32,
        atom_b: (a2 - 1) as u32,
        order: BondOrder::from_u8(order_raw),
    })
}

fn parse_f32(raw: &str, line_num: usize, field: &str) -> Result<f32, MolError> {
    raw.trim()
        .parse::<f32>()
        .map_err(|_| MolError::InvalidAtomLine {
            line: line_num,
            detail: format!("invalid {field} '{}'", raw.trim()),
        })
}

fn parse_usize(raw: &str, line_num: usize, field: &str) -> Result<usize, MolError> {
    raw.trim()
        .parse::<usize>()
        .map_err(|_| MolError::InvalidBondLine {
            line: line_num,
            detail: format!("invalid {field} '{}'", raw.trim()),
        })
}

fn parse_u8(raw: &str, line_num: usize, field: &str) -> Result<u8, MolError> {
    raw.trim()
        .parse::<u8>()
        .map_err(|_| MolError::InvalidBondLine {
            line: line_num,
            detail: format!("invalid {field} '{}'", raw.trim()),
        })
}
