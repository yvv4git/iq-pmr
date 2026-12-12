use serde::{Deserialize, Serialize};

use crate::domain::{Cell, Fill, Item, Shape, Size};
use crate::ports::Bank;

const SETS: u32 = 5;
const ITEMS_PER_SET: u32 = 12;

const SHAPES: [Shape; 5] = [
    Shape::Circle,
    Shape::Square,
    Shape::Triangle,
    Shape::Diamond,
    Shape::Hexagon,
];

const COUNTS: [u8; 4] = [1, 2, 3, 4];
const FILLS: [Fill; 3] = [Fill::Outline, Fill::Solid, Fill::Dashed];
const ROTATIONS: [u8; 4] = [0, 1, 2, 3];
const SIZES: [Size; 3] = Size::ALL;

const N: [usize; 5] = [
    SHAPES.len(),
    COUNTS.len(),
    FILLS.len(),
    ROTATIONS.len(),
    SIZES.len(),
];

const SHAPE: usize = 0;
const COUNT: usize = 1;
const FILL: usize = 2;
const ROTATION: usize = 3;
const SIZE: usize = 4;

#[derive(Debug, Serialize, Deserialize)]
pub struct BankFile {
    pub version: u32,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub struct JsonBank {
    items: Vec<Item>,
}

#[derive(Debug, Clone, Copy, Default)]
struct Rule {
    a: u8,
    b: u8,
}

impl Rule {
    const CONST: Rule = Rule { a: 0, b: 0 };

    const fn new(a: u8, b: u8) -> Self {
        Self { a, b }
    }
}

impl JsonBank {
    pub const EMBEDDED: &'static str = include_str!("../../assets/bank.json");

    pub fn load() -> Self {
        let file: BankFile =
            serde_json::from_str(Self::EMBEDDED).expect("embedded bank.json must be valid");
        Self { items: file.items }
    }

    pub fn generate() -> Self {
        let mut items = Vec::new();
        let mut number = 1;

        for set in 1..=SETS {
            let options_len = options_len(set);

            for item in 0..ITEMS_PER_SET {
                let rules = rules_for(set - 1, item);
                let base = bases_for(set - 1, item);
                let matrix = build_matrix(rules, base);

                let missing = 8;
                let correct_cell = matrix[missing];
                let (options, correct) = build_options(correct_cell, number, options_len);
                let letter = (b'A' + (set - 1) as u8) as char;

                items.push(Item {
                    id: format!("spm-{letter}-{:02}", item + 1),
                    number,
                    set,
                    matrix,
                    missing,
                    options,
                    correct,
                });

                number += 1;
            }
        }

        Self { items }
    }

    pub fn to_json(&self) -> String {
        let file = BankFile {
            version: 2,
            items: self.items.clone(),
        };

        let mut json = serde_json::to_string_pretty(&file).expect("bank must serialize");
        json.push('\n');
        json
    }
}

impl Bank for JsonBank {
    fn len(&self) -> usize {
        self.items.len()
    }

    fn get(&self, number: u32) -> Option<&Item> {
        if number == 0 {
            return None;
        }
        self.items.get((number - 1) as usize)
    }

    fn items(&self) -> &[Item] {
        &self.items
    }
}

fn options_len(set: u32) -> usize {
    if set <= 2 {
        6
    } else {
        8
    }
}

// Each attribute follows an affine rule v(row, col) = base + a*row + b*col (mod n).
// Sets differ in how many attributes are active and which coefficients they use.
fn rules_for(set: u32, item: u32) -> [Rule; 5] {
    let mut rules = [Rule::CONST; 5];
    let i = item as usize;

    match set {
        0 => {
            let attr = i % 5;
            rules[attr] = match (i / 5) % 3 {
                0 => Rule::new(0, 1),
                1 => Rule::new(1, 0),
                _ => Rule::new(1, 1),
            };
        }
        1 => {
            const PAIRS: [(usize, usize); 10] = [
                (0, 1),
                (0, 2),
                (0, 3),
                (0, 4),
                (1, 2),
                (1, 3),
                (1, 4),
                (2, 3),
                (2, 4),
                (3, 4),
            ];
            let (first, second) = PAIRS[i % PAIRS.len()];
            rules[first] = Rule::new(0, 1);
            rules[second] = Rule::new(1, 0);
        }
        2 => {
            rules[i % 5] = Rule::new(0, 1);
            rules[(i + 2) % 5] = Rule::new(1, 0);
            rules[(i + 4) % 5] = Rule::new(1, 1);
        }
        3 => {
            rules[ROTATION] = Rule::new(1, 1);
            let other = i % 5;
            if other != ROTATION {
                rules[other] = Rule::new(2, 1);
            } else {
                rules[(other + 1) % 5] = Rule::new(1, 2);
            }
        }
        _ => {
            let attrs = [i % 5, (i + 1) % 5, (i + 2) % 5, (i + 3) % 5];
            let coeffs = [
                Rule::new(1, 0),
                Rule::new(0, 1),
                Rule::new(1, 1),
                Rule::new(2, 1),
            ];
            for (attr, coeff) in attrs.iter().zip(coeffs.iter()) {
                rules[*attr] = *coeff;
            }
        }
    }

    rules
}

fn bases_for(set: u32, item: u32) -> [u8; 5] {
    let mut base = [0u8; 5];

    for (k, value) in base.iter_mut().enumerate() {
        *value = ((item as usize + set as usize * 3 + k * 2) % N[k]) as u8;
    }

    base
}

fn build_matrix(rules: [Rule; 5], base: [u8; 5]) -> Vec<Cell> {
    let mut matrix = Vec::with_capacity(9);

    for row in 0..3usize {
        for col in 0..3usize {
            let mut values = [0usize; 5];

            for (k, value) in values.iter_mut().enumerate() {
                *value = (base[k] as usize + rules[k].a as usize * row + rules[k].b as usize * col)
                    % N[k];
            }

            matrix.push(Cell {
                shape: SHAPES[values[SHAPE]],
                count: COUNTS[values[COUNT]],
                fill: FILLS[values[FILL]],
                rotation: ROTATIONS[values[ROTATION]],
                size: SIZES[values[SIZE]],
            });
        }
    }

    matrix
}

fn mutations(correct: Cell) -> Vec<Vec<Cell>> {
    let shapes: Vec<Cell> = SHAPES
        .iter()
        .filter(|shape| **shape != correct.shape)
        .map(|shape| Cell {
            shape: *shape,
            ..correct
        })
        .collect();

    let counts: Vec<Cell> = COUNTS
        .iter()
        .filter(|count| **count != correct.count)
        .map(|count| Cell {
            count: *count,
            ..correct
        })
        .collect();

    let rotations: Vec<Cell> = ROTATIONS
        .iter()
        .filter(|rotation| **rotation != correct.rotation)
        .map(|rotation| Cell {
            rotation: *rotation,
            ..correct
        })
        .collect();

    let fills: Vec<Cell> = FILLS
        .iter()
        .filter(|fill| **fill != correct.fill)
        .map(|fill| Cell {
            fill: *fill,
            ..correct
        })
        .collect();

    vec![shapes, counts, rotations, fills]
}

fn build_options(correct: Cell, number: u32, options_len: usize) -> (Vec<Cell>, usize) {
    let groups = mutations(correct);
    let mut options = vec![correct];
    let mut round = 0;

    // Take one distractor per attribute before taking a second one from any
    // attribute. This avoids several options that differ only by size, which
    // are hard to tell apart.
    while options.len() < options_len {
        let mut progressed = false;

        for group in &groups {
            if let Some(candidate) = group.get(round) {
                if !options.contains(candidate) {
                    options.push(*candidate);
                    progressed = true;
                    if options.len() == options_len {
                        break;
                    }
                }
            }
        }

        if !progressed {
            break;
        }
        round += 1;
    }

    debug_assert_eq!(options.len(), options_len);

    let correct_position = number as usize % options_len;
    options.swap(0, correct_position);

    (options, correct_position)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn embedded_matches_generator() {
        assert_eq!(JsonBank::generate().to_json(), JsonBank::EMBEDDED);
    }

    #[test]
    fn bank_is_consistent() {
        let bank = JsonBank::load();
        assert_eq!(bank.len(), (SETS * ITEMS_PER_SET) as usize);

        let mut ids = HashSet::new();
        let mut numbers = HashSet::new();

        for item in bank.items() {
            assert!(ids.insert(item.id.clone()));
            assert!(numbers.insert(item.number));
            assert_eq!(item.matrix.len(), 9);
            assert!(item.missing < item.matrix.len());

            let expected = if item.set <= 2 { 6 } else { 8 };
            assert_eq!(item.options.len(), expected);

            assert!(item.correct < item.options.len());
            assert_eq!(item.options[item.correct], item.matrix[item.missing]);

            let unique: HashSet<_> = item.options.iter().collect();
            assert_eq!(unique.len(), item.options.len());

            let cells: HashSet<_> = item.matrix.iter().collect();
            assert!(cells.len() > 1, "item {} is constant", item.id);
        }
    }

    #[test]
    fn options_never_differ_only_by_size() {
        let bank = JsonBank::load();

        for item in bank.items() {
            let signatures: HashSet<_> = item
                .options
                .iter()
                .map(|option| (option.shape, option.count, option.fill, option.rotation))
                .collect();

            assert_eq!(
                signatures.len(),
                item.options.len(),
                "item {} has options that differ only by size",
                item.id
            );
        }
    }

    #[test]
    fn covers_all_attribute_values() {
        let bank = JsonBank::load();

        let mut shapes = HashSet::new();
        let mut counts = HashSet::new();
        let mut fills = HashSet::new();
        let mut rotations = HashSet::new();
        let mut sizes = HashSet::new();

        for item in bank.items() {
            for cell in &item.matrix {
                shapes.insert(cell.shape);
                counts.insert(cell.count);
                fills.insert(cell.fill);
                rotations.insert(cell.rotation);
                sizes.insert(cell.size);
            }
        }

        assert_eq!(shapes.len(), SHAPES.len());
        assert_eq!(counts.len(), COUNTS.len());
        assert_eq!(fills.len(), FILLS.len());
        assert_eq!(rotations.len(), ROTATIONS.len());
        assert_eq!(sizes.len(), SIZES.len());
    }

    #[test]
    fn get_uses_one_based_numbers() {
        let bank = JsonBank::load();
        assert!(bank.get(0).is_none());
        assert_eq!(bank.get(1).map(|item| item.number), Some(1));
        assert_eq!(
            bank.get(bank.len() as u32).map(|item| item.number),
            Some(bank.len() as u32)
        );
        assert!(bank.get(bank.len() as u32 + 1).is_none());
    }
}
