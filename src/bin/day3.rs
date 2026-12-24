use std::{io::stdin, str::FromStr};

use self::row::Row;

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on day3");

    let found = day3(stdin().lines())?;
    dbg!(&found);

    let Found { squares_count } = found;
    dbg!(squares_count);

    Ok(())
}

#[derive(Debug)]
struct Found {
    squares_count: usize,
}

#[derive(Clone, Copy, Debug)]
struct OutOfBounds;

enum Entity {
    Tree,
    Ground,
}

#[derive(Default)]
struct Grid {
    rows: Vec<Row>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Width(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ColStart(usize);
mod row {
    use crate::{ColStart, Entity, OutOfBounds};

    #[derive(Default)]
    pub struct Row {
        entities: Vec<Entity>,
    }
    impl Row {
        pub fn new(entities: Vec<Entity>) -> Self {
            Self { entities }
        }
        pub fn entities(&self) -> &[Entity] {
            &self.entities
        }
        pub fn iter_tree_cols(&self) -> impl Iterator<Item = ColStart> {
            self.entities
                .iter()
                .enumerate()
                .filter_map(|(col_start, entity)| {
                    matches!(entity, Entity::Tree).then_some(ColStart(col_start))
                })
        }
        pub fn is_tree(&self, col: usize) -> Result<bool, OutOfBounds> {
            let Some(entity) = self.entities.get(col) else {
                return Err(OutOfBounds);
            };
            Ok(matches!(entity, Entity::Tree))
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Square {
    row_start: usize,
    col_start: usize,
    size: usize,
    offset_1: usize,
}
impl Grid {
    fn is_tree(&self, (row, col): (usize, usize)) -> Result<bool, OutOfBounds> {
        let Some(row) = self.rows.get(row) else {
            return Err(OutOfBounds);
        };
        row.is_tree(col)
    }
    fn find_squares(&self, mut visitor_fn: impl FnMut(Square)) {
        let Self { rows } = self;
        for (row_start, row) in rows.iter().enumerate() {
            for ColStart(col_start) in row.iter_tree_cols() {
                'size: for size in 1.. {
                    let mut any_size_valid = false;
                    'square: for offset_1 in 1..=size {
                        let offset_2 = size - offset_1;
                        // top-left verified, part of `iter_tree_cols`
                        //
                        // verify other 3 parts of the square are trees
                        //
                        // ```text
                        //    X....v
                        //    .    1
                        //    .
                        //    .
                        //    .
                        //   2<...v
                        //        3
                        // ```
                        // 1 - size portion in x += offset_1, then y += offset_2
                        // 2 - size portion in y += offset_1, then x -= offset_2
                        // 3 - offset same as X --> 1, but from 2 to 3
                        let result = (|| {
                            let coords_1 = (row_start + offset_2, col_start + offset_1);
                            let coords_2 = (row_start + offset_1, col_start.checked_sub(offset_2)?);
                            let coords_3 = (coords_2.0 + offset_2, coords_2.1 + offset_1);
                            let all = self.is_tree(coords_1).ok()?
                                && self.is_tree(coords_2).ok()?
                                && self.is_tree(coords_3).ok()?;
                            Some(all)
                        })();

                        let Some(all) = result else {
                            // out of bounds, size is too large for this top-left corner
                            continue 'square;
                        };

                        any_size_valid = true;

                        if !all {
                            // check next
                            continue 'square;
                        }

                        let square = Square {
                            row_start,
                            col_start,
                            size,
                            offset_1,
                        };
                        visitor_fn(square);
                    }

                    if !any_size_valid {
                        break 'size;
                    }
                }
            }
        }
    }
}

/// Read in a 2D grid of ground (`.`) and trees (`#`)
///
/// NOTE: Insensitive to whitespace (leading, trailing, or empty lines) for ease of test
fn day3<S, E>(lines: impl IntoIterator<Item = Result<S, E>>) -> eyre::Result<Found>
where
    S: AsRef<str> + std::fmt::Debug,
    E: std::error::Error + 'static + Send + Sync,
{
    let mut grid = Grid::default();
    for line in lines {
        let line = line?;
        let line = line.as_ref().trim();
        if line.is_empty() {
            // skip empty lines (permissive parser, mostly for tests)
            continue;
        }

        let Ok(row) = line.parse() else {
            eyre::bail!("invalid nonempty line: {line:?}");
        };
        grid.rows.push(row);
    }

    let mut squares_count = 0;
    grid.find_squares(|_square| squares_count += 1);

    Ok(Found { squares_count })
}

impl FromStr for Row {
    type Err = ();
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let mut entities = vec![];
        for c in line.chars() {
            let entity = match c {
                '.' => Entity::Ground,
                '#' => Entity::Tree,
                _ => continue,
            };
            entities.push(entity);
        }

        if entities.is_empty() {
            return Err(());
        }

        Ok(Self::new(entities))
    }
}
impl std::fmt::Debug for Entity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = match self {
            Entity::Tree => "#",
            Entity::Ground => ".",
        };
        write!(f, "{v}")
    }
}
impl std::fmt::Debug for Row {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Row[")?;
        for entity in self.entities() {
            write!(f, "{entity:?}")?;
        }
        write!(f, "]")
    }
}
impl std::fmt::Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { rows } = self;
        writeln!(f, "Grid [")?;
        for row in rows {
            writeln!(f, "\t{row:?}")?;
        }
        write!(f, "]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() -> eyre::Result<()> {
        let test_cases = [
            (
                0,
                vec![
                    "
                     ##
                     .#
                    ",
                    "
                     #...#
                     .....
                     .....
                     #...#
                    ",
                    "
                     #..#
                     ....
                     ....
                     ....
                     #..#
                    ",
                ],
            ),
            (
                1,
                vec![
                    "
                     #...#
                     .....
                     .....
                     .....
                     #...#
                    ",
                    "
                     .#..#
                     .....
                     .....
                     .#..#
                     .....
                    ",
                    "
                     .....
                     .....
                     .##..
                     .##..
                     .....
                    ",
                ],
            ),
            (
                5, // 1 --> 5 with non-orthogonal
                vec![
                    "
                     #.###
                     .##.#
                     ##.##
                     .#.#.
                     .##.#
                    ",
                ],
            ),
            (
                2,
                vec![
                    "
                     #..#
                     .##.
                     .##.
                     #..#
                    ",
                    "
                     #...#
                     .....
                     ..#.#
                     .....
                     #.#.#
                    ",
                ],
            ),
            (
                4, // 2 --> 4 with non-orthogonal
                vec![
                    "
                     #...#..
                     .......
                     ..#...#
                     .......
                     #...#..
                     .......
                     ..#...#
                    ",
                ],
            ),
            (
                3, // 2 --> 3 with non-orthogonal
                vec![
                    "
                     .##..
                     .##.#
                     .....
                     #.##.
                     ..##.
                    ",
                ],
            ),
            (
                6, // 5 --> 6 with non-orthogonal
                vec![
                    "
                     #.#.#
                     .....
                     #.#.#
                     .....
                     #.#.#
                    ",
                ],
            ),
            (
                50, // 30 --> 50 with non-orthogonal
                vec![
                    "
                     #####
                     #####
                     #####
                     #####
                     #####
                    ",
                ],
            ),
            (
                1,
                vec![
                    "
                     #...#
                     .....
                     .....
                     .....
                     #...#
                    ",
                    "
                     .#...
                     ....#
                     .....
                     #....
                     ...#.
                    ",
                    "
                     ..#..
                     .....
                     #...#
                     .....
                     ..#..
                    ",
                    "
                     ....#..
                     .......
                     #......
                     .......
                     ......#
                     .......
                     ..#....
                    ",
                ],
            ),
            (
                6,
                vec![
                    "
                     #..#..#
                     .......
                     .......
                     #..#..#
                     .......
                     .......
                     #..#..#
                    ",
                    "
                     ..#....
                     ....#..
                     .#....#
                     ...#...
                     #....#.
                     ..#....
                     ....#..
                    ",
                ],
            ),
            (
                5,
                vec![
                    "
                     #.###
                     .##.#
                     ##.##
                     .#.#.
                     .##.#
                    ",
                ],
            ),
            (
                196,
                vec![
                    "
                     #######
                     #######
                     #######
                     #######
                     #######
                     #######
                     #######
                    ",
                ],
            ),
        ];

        for (expected_count, inputs) in test_cases {
            for input in inputs {
                eprintln!("INPUT: ------\n{input}\n------");
                let Found { squares_count } = day3(input.lines().map(Ok::<_, !>))?;

                let plural = if expected_count == 1 { "" } else { "s" };
                assert_eq!(
                    squares_count, expected_count,
                    "expected {expected_count} square{plural} for input: {input}"
                );
            }
        }

        Ok(())
    }

    #[test]
    fn parse_row() {
        let r: Result<Row, _> = "  . .   #    .".parse();
        let r = r.expect("valid row");
        assert_eq!(format!("{r:?}"), "Row[..#.]");

        let r2: Result<Row, _> = "dfskdvnlsadkvnejfwiofjweijfwken".parse();
        r2.expect_err("invalid row");
    }
}
