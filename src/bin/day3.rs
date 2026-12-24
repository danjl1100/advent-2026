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
    use crate::{ColStart, Entity, Width};
    use std::collections::{BTreeMap, BTreeSet};

    #[derive(Default)]
    pub struct Row {
        entities: Vec<Entity>,
        square_candidates: BTreeMap<Width, BTreeSet<ColStart>>,
    }
    impl Row {
        pub fn new(entities: Vec<Entity>) -> Self {
            let mut square_candidates: BTreeMap<Width, BTreeSet<_>> = BTreeMap::new();
            for (col_start, _) in entities
                .iter()
                .enumerate()
                .filter(|(_, e)| matches!(e, Entity::Tree))
            {
                for (col_end, _) in entities
                    .iter()
                    .enumerate()
                    .skip(col_start + 1)
                    .filter(|(_, e)| matches!(e, Entity::Tree))
                {
                    let width = Width(col_end - col_start);
                    let entry = square_candidates.entry(width).or_default();
                    entry.insert(ColStart(col_start));
                }
            }

            Self {
                entities,
                square_candidates,
            }
        }
        pub fn entities(&self) -> &[Entity] {
            &self.entities
        }
        pub fn square_candidates(&self) -> impl Iterator<Item = (Width, &BTreeSet<ColStart>)> {
            self.square_candidates.iter().map(|(w, cs)| (*w, cs))
        }
        pub fn square_candidates_width(&self, width: Width) -> Option<&BTreeSet<ColStart>> {
            self.square_candidates.get(&width)
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Square {
    row_start: usize,
    col_start: usize,
    size: usize,
}
impl Grid {
    fn find_squares(&self, mut visitor_fn: impl FnMut(Square)) {
        let Self { rows } = self;
        for (row_start, row) in rows.iter().enumerate() {
            let starts = row.square_candidates();
            // search corresponding rows below, to find the squares
            for (width @ Width(size), col_starts) in starts {
                let Some(ends) = rows
                    .get(row_start + size)
                    .and_then(|other_row| other_row.square_candidates_width(width))
                else {
                    continue;
                };
                let square_starts = col_starts.intersection(ends);
                for &ColStart(col_start) in square_starts {
                    let square = Square {
                        row_start,
                        col_start,
                        size,
                    };
                    visitor_fn(square);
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
                    "
                     #...#..
                     .......
                     ..#...#
                     .......
                     #...#..
                     .......
                     ..#...#
                    ",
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
                5,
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
                30,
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
