use serde::{Deserialize, Serialize};

use crate::domain::{Cell, Fill, Item, Shape};
use crate::ports::Bank;

const SETS: u32 = 3;
const ITEMS_PER_SET: u32 = 6;

const SHAPES: [Shape; 5] = [
    Shape::Circle,
    Shape::Square,
    Shape::Triangle,
    Shape::Diamond,
    Shape::Hexagon,
];

const FILLS: [Fill; 3] = [Fill::Outline, Fill::Solid, Fill::Dashed];

#[derive(Debug, Serialize, Deserialize)]
pub struct BankFile {
    pub version: u32,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub struct JsonBank {
    items: Vec<Item>,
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
            for index in 0..ITEMS_PER_SET {
                let (matrix, missing, correct_cell) = build_matrix(set, index);
                let (options, correct) = build_options(correct_cell, number);

                items.push(Item {
                    id: format!("set{set}-item{:02}", index + 1),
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
            version: 1,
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

fn build_matrix(set: u32, index: u32) -> (Vec<Cell>, usize, Cell) {
    let mut matrix = Vec::with_capacity(9);

    for row in 0..3u8 {
        for col in 0..3u8 {
            let cell = match set {
                1 => Cell {
                    shape: SHAPES[index as usize % SHAPES.len()],
                    count: col + 1,
                    rotation: 0,
                    fill: Fill::Outline,
                },
                2 => Cell {
                    shape: SHAPES[(index as usize + row as usize) % SHAPES.len()],
                    count: 1,
                    rotation: 0,
                    fill: FILLS[col as usize % FILLS.len()],
                },
                _ => Cell {
                    shape: SHAPES[index as usize % SHAPES.len()],
                    count: col + 1,
                    rotation: row,
                    fill: Fill::Solid,
                },
            };
            matrix.push(cell);
        }
    }

    let missing = 8;
    let correct = matrix[missing];
    (matrix, missing, correct)
}

fn build_options(correct: Cell, number: u32) -> (Vec<Cell>, usize) {
    let mut options = vec![correct];

    let candidates = [
        Cell {
            count: prev_count(correct.count),
            ..correct
        },
        Cell {
            fill: next_fill(correct.fill),
            ..correct
        },
        Cell {
            shape: next_shape(correct.shape),
            ..correct
        },
        Cell {
            rotation: (correct.rotation + 1) % 4,
            ..correct
        },
        Cell {
            count: next_count(correct.count),
            ..correct
        },
        Cell {
            fill: prev_fill(correct.fill),
            ..correct
        },
        Cell {
            shape: prev_shape(correct.shape),
            ..correct
        },
        Cell {
            rotation: (correct.rotation + 2) % 4,
            ..correct
        },
    ];

    for candidate in candidates {
        if !options.contains(&candidate) {
            options.push(candidate);
            if options.len() == 4 {
                break;
            }
        }
    }

    if options.len() < 4 {
        'fill: for shape in SHAPES {
            for count in 1..=3u8 {
                for fill in FILLS {
                    for rotation in 0..4u8 {
                        let candidate = Cell {
                            shape,
                            count,
                            rotation,
                            fill,
                        };
                        if !options.contains(&candidate) {
                            options.push(candidate);
                            if options.len() == 4 {
                                break 'fill;
                            }
                        }
                    }
                }
            }
        }
    }

    let correct_position = number as usize % options.len();
    options.swap(0, correct_position);

    (options, correct_position)
}

fn shape_index(shape: Shape) -> usize {
    match shape {
        Shape::Circle => 0,
        Shape::Square => 1,
        Shape::Triangle => 2,
        Shape::Diamond => 3,
        Shape::Hexagon => 4,
    }
}

fn fill_index(fill: Fill) -> usize {
    match fill {
        Fill::Outline => 0,
        Fill::Solid => 1,
        Fill::Dashed => 2,
    }
}

fn next_shape(shape: Shape) -> Shape {
    SHAPES[(shape_index(shape) + 1) % SHAPES.len()]
}

fn prev_shape(shape: Shape) -> Shape {
    SHAPES[(shape_index(shape) + SHAPES.len() - 1) % SHAPES.len()]
}

fn next_fill(fill: Fill) -> Fill {
    FILLS[(fill_index(fill) + 1) % FILLS.len()]
}

fn prev_fill(fill: Fill) -> Fill {
    FILLS[(fill_index(fill) + FILLS.len() - 1) % FILLS.len()]
}

fn next_count(count: u8) -> u8 {
    if count < 3 {
        count + 1
    } else {
        1
    }
}

fn prev_count(count: u8) -> u8 {
    if count > 1 {
        count - 1
    } else {
        3
    }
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
            assert_eq!(item.options.len(), 4);
            assert!(item.correct < item.options.len());
            assert_eq!(item.options[item.correct], item.matrix[item.missing]);

            let unique: HashSet<_> = item.options.iter().collect();
            assert_eq!(unique.len(), item.options.len());
        }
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
