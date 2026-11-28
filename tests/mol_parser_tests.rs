use molecule_viewer::{BondOrder, MolError, Molecule, ATOM_STRIDE_FLOATS, BOND_STRIDE_FLOATS};

const WATER_MOL: &str = "\
Water
  molecule_viewer
  3D sample
  3  2  0  0  0  0  0  0  0  0999 V2000
    0.0000    0.0000    0.1173 O   0  0  0  0  0  0  0  0  0  0  0  0
    0.0000    0.7572   -0.4692 H   0  0  0  0  0  0  0  0  0  0  0  0
    0.0000   -0.7572   -0.4692 H   0  0  0  0  0  0  0  0  0  0  0  0
  1  2  1  0  0  0  0
  1  3  1  0  0  0  0
M  END
";

const ACETYLENE_MOL: &str = "\
Acetylene
  molecule_viewer

  4  3  0  0  0  0  0  0  0  0999 V2000
   -0.6000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    0.6000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
   -1.6600    0.0000    0.0000 H   0  0  0  0  0  0  0  0  0  0  0  0
    1.6600    0.0000    0.0000 H   0  0  0  0  0  0  0  0  0  0  0  0
  1  2  3  0  0  0  0
  1  3  1  0  0  0  0
  2  4  1  0  0  0  0
M  END
";

#[test]
fn parses_water_v2000_and_centers_atoms() {
    let mol = Molecule::from_mol(WATER_MOL).expect("valid water.mol");
    assert_eq!(mol.name(), "Water");
    assert_eq!(mol.atom_count(), 3);
    assert_eq!(mol.bond_count(), 2);
    assert_eq!(mol.bond_instance_count(), 2);
    assert_eq!(mol.atom_buffer().len(), 3 * ATOM_STRIDE_FLOATS);
    assert_eq!(mol.bond_buffer().len(), 2 * BOND_STRIDE_FLOATS);
    assert!(mol.bounding_radius() > 0.5);

    // Centroid of centered atoms must be near (0, 0, 0).
    let mut sum = [0.0_f32; 3];
    for atom in mol.atoms() {
        sum[0] += atom.position[0];
        sum[1] += atom.position[1];
        sum[2] += atom.position[2];
    }
    assert!(sum[0].abs() < 1e-5);
    assert!(sum[1].abs() < 1e-5);
    assert!(sum[2].abs() < 1e-5);
}

#[test]
fn expands_triple_bond_into_three_cylinders() {
    let mol = Molecule::from_mol(ACETYLENE_MOL).expect("valid acetylene");
    assert_eq!(mol.bond_count(), 3);
    assert_eq!(mol.bonds()[0].order, BondOrder::Triple);
    // 1 triple bond (3 cylinders) + 2 single bonds (2 cylinders) = 5 cylinders
    assert_eq!(mol.bond_instance_count(), 5);
    assert_eq!(mol.bond_buffer().len(), 5 * BOND_STRIDE_FLOATS);
}

#[test]
fn rejects_v3000_with_clear_error() {
    let v3000 = "Name\n\n\n  0  0  0     0  0            999 V3000\nM  END\n";
    let err = Molecule::from_mol(v3000).unwrap_err();
    assert_eq!(err, MolError::UnsupportedVersion("V3000".to_string()));
}

#[test]
fn rejects_out_of_range_bond_index() {
    let bad = "\
BadBond
  test

  2  1  0  0  0  0  0  0  0  0999 V2000
    0.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    1.5000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
  1  3  1  0  0  0  0
M  END
";
    let err = Molecule::from_mol(bad).unwrap_err();
    assert!(matches!(err, MolError::InvalidBondLine { .. }));
}
