/// Visual and geometric properties for a chemical element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementStyle {
    pub symbol: &'static str,
    pub radius: f32,
    pub color: [f32; 3],
}

const DEFAULT_STYLE: ElementStyle = ElementStyle {
    symbol: "X",
    radius: 0.40,
    color: [0.85, 0.55, 0.85],
};

const ELEMENTS: &[ElementStyle] = &[
    ElementStyle { symbol: "H",  radius: 0.25, color: [0.95, 0.95, 0.97] },
    ElementStyle { symbol: "He", radius: 0.28, color: [0.82, 0.96, 0.98] },
    ElementStyle { symbol: "B",  radius: 0.38, color: [0.98, 0.75, 0.75] },
    ElementStyle { symbol: "C",  radius: 0.38, color: [0.35, 0.38, 0.44] },
    ElementStyle { symbol: "N",  radius: 0.36, color: [0.42, 0.62, 0.96] },
    ElementStyle { symbol: "O",  radius: 0.35, color: [0.95, 0.42, 0.45] },
    ElementStyle { symbol: "F",  radius: 0.33, color: [0.65, 0.93, 0.65] },
    ElementStyle { symbol: "Na", radius: 0.50, color: [0.72, 0.58, 0.95] },
    ElementStyle { symbol: "Mg", radius: 0.46, color: [0.62, 0.92, 0.55] },
    ElementStyle { symbol: "Si", radius: 0.45, color: [0.92, 0.78, 0.62] },
    ElementStyle { symbol: "P",  radius: 0.44, color: [0.98, 0.68, 0.38] },
    ElementStyle { symbol: "S",  radius: 0.43, color: [0.97, 0.87, 0.44] },
    ElementStyle { symbol: "Cl", radius: 0.41, color: [0.45, 0.90, 0.52] },
    ElementStyle { symbol: "K",  radius: 0.54, color: [0.66, 0.52, 0.90] },
    ElementStyle { symbol: "Ca", radius: 0.50, color: [0.55, 0.88, 0.55] },
    ElementStyle { symbol: "Fe", radius: 0.46, color: [0.88, 0.56, 0.40] },
    ElementStyle { symbol: "Cu", radius: 0.45, color: [0.88, 0.62, 0.46] },
    ElementStyle { symbol: "Zn", radius: 0.45, color: [0.60, 0.64, 0.78] },
    ElementStyle { symbol: "Br", radius: 0.45, color: [0.75, 0.34, 0.34] },
    ElementStyle { symbol: "I",  radius: 0.48, color: [0.68, 0.42, 0.78] },
];

/// Looks up CPK-inspired display radius and color by element symbol.
pub fn lookup_element(symbol: &str) -> ElementStyle {
    let trimmed = symbol.trim();
    ELEMENTS
        .iter()
        .find(|e| e.symbol.eq_ignore_ascii_case(trimmed))
        .copied()
        .unwrap_or(DEFAULT_STYLE)
}
