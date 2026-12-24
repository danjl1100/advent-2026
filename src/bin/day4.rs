use std::{collections::BTreeMap, io::stdin, str::FromStr};

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on day4");

    let found = day4(stdin().lines())?;
    dbg!(&found);

    let Found { shortest_length } = found;
    dbg!(shortest_length);

    Ok(())
}

#[derive(Debug)]
struct Found {
    shortest_length: usize,
}

fn day4<S, E>(lines: impl IntoIterator<Item = Result<S, E>>) -> eyre::Result<Found>
where
    S: AsRef<str> + std::fmt::Debug,
    E: std::error::Error + 'static + Send + Sync,
{
    let mut input = String::new();
    for line in lines {
        let line = line?;
        let line = line.as_ref().trim();
        if line.is_empty() {
            continue;
        }
        input.push_str(line);
    }

    let barcode: HoleyCode = input.parse()?;
    let shortest_length = barcode.get_shortest_length();

    Ok(Found { shortest_length })
}

#[derive(Clone)]
struct DecidedBarcode(Box<[Option<Color>]>);

struct HoleyCode {
    colors: BTreeMap<usize, Color>,
    pad_unknown: usize,
}
impl HoleyCode {
    const UNKNOWN: char = '?';
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl HoleyCode {
    fn get_shortest_length(&self) -> usize {
        'length: for length in 1.. {
            let mut decided = DecidedBarcode::new_len(length);

            let mut colors_count = 0;
            while colors_count < self.colors.len() {
                colors_count += 1;

                let colors = self
                    .colors
                    .iter()
                    .take(colors_count)
                    .map(|(index, color)| (*index, *color));

                let orig_len = decided.len();
                match decided.fill_in_to_match(colors) {
                    Ok(()) => {}
                    Err(()) => continue 'length,
                }
                let new_len = decided.len();
                let change_len = new_len.saturating_sub(orig_len);
                if change_len > 1 {
                    panic!("decided grew too much: {change_len}");
                }
            }
            assert_eq!(decided.len(), length);
            return length;
        }
        unreachable!()
    }
}
impl DecidedBarcode {
    fn new_len(len: usize) -> Self {
        let elems = vec![None; len];
        Self(elems.into_boxed_slice())
    }
    fn len(&self) -> usize {
        let Self(elems) = self;
        elems.len()
    }
    /// Fills in `None` elements in self to match the specified colors
    fn fill_in_to_match(
        &mut self,
        colors: impl IntoIterator<Item = (usize, Color)>,
    ) -> Result<(), ()> {
        for (index, color) in colors {
            let elem = self.get_mut_wrapping(index);
            match elem {
                Some(required) if *required == color => continue,
                Some(_mismatch) => return Err(()),
                None => {}
            }
            *elem = Some(color);
        }
        Ok(())
    }
    fn get_mut_wrapping(&mut self, index: usize) -> &mut Option<Color> {
        self.0
            .get_mut(index % self.0.len())
            .expect("wrapped index is valid")
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
        };
        write!(f, "{value}")
    }
}
#[derive(Debug, thiserror::Error)]
#[error("invalid waypoint {0:?}")]
struct InvalidColor(char);
impl TryFrom<char> for Color {
    type Error = InvalidColor;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let value = match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => return Err(InvalidColor(value)),
        };
        Ok(value)
    }
}

#[derive(Debug, thiserror::Error)]
enum InvalidChar {
    #[error(transparent)]
    InvalidColor(#[from] InvalidColor),
}
impl FromStr for HoleyCode {
    type Err = InvalidChar;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // NOTE: does not tolerate any stray whitespace (responsibility of the caller)
        let mut colors: BTreeMap<usize, Color> = BTreeMap::new();
        let mut pad_unknown = 0;
        for (index, ch) in s.chars().enumerate() {
            if ch == '?' {
                pad_unknown += 1;
                continue;
            }
            pad_unknown = 0;

            let color = Color::try_from(ch)?;
            colors.insert(index, color);
        }
        Ok(Self {
            colors,
            pad_unknown,
        })
    }
}

impl std::fmt::Debug for HoleyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const UNKNOWN: char = HoleyCode::UNKNOWN;

        let Self {
            colors,
            pad_unknown,
        } = self;

        let mut index = 0;
        for (&col, &color) in colors.iter() {
            while index < col {
                write!(f, "{UNKNOWN}")?;
                index += 1;
            }
            write!(f, "{color}")?;
            index += 1;
        }
        for _ in 0..*pad_unknown {
            write!(f, "{UNKNOWN}")?;
        }
        Ok(())
    }
}
impl std::fmt::Debug for DecidedBarcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const UNKNOWN: char = HoleyCode::UNKNOWN;

        let Self(elems) = self;
        for elem in elems {
            match elem {
                Some(color) => write!(f, "{color}"),
                None => write!(f, "{UNKNOWN}"),
            }?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_uut(expected_length: usize, input: &str) -> eyre::Result<()> {
        let Found { shortest_length } = day4(input.lines().map(Ok::<_, !>))?;

        assert_eq!(
            shortest_length, expected_length,
            "expected {expected_length} for input: {input:?}"
        );

        Ok(())
    }

    #[test]
    fn sample() -> eyre::Result<()> {
        let test_cases = [
            // rustfmt hint
            (1, "r"),
            (3, "rgbrgbrgbr"),
            (2, "?rv"),
            (5, "o??v???y"),
            (4, "??bg?v??"),
            (1, "??b?????"),
            (
                16,
                "
                 rro??
                 ?g
                 ?g???
                 ??r?????
                 ??g?
                 ??
                 yy?v?o
                 ???v
                 b?g??
                 ?y??v?or
                 ????r?o
                 ??
                 ?????
                 ?r??v?r
             ",
            ),
        ];

        for (expected_length, input) in test_cases {
            assert_uut(expected_length, input)?;
        }

        // REMOVED - only applies when it's individual lines (on day4 part 1)
        if false {
            let (sum_length, combined_input) =
                test_cases
                    .iter()
                    .fold((0, String::new()), |mut acc, (expected_length, input)| {
                        use std::fmt::Write as _;

                        let (sum_length, combined_input) = &mut acc;

                        *sum_length += expected_length;
                        if !combined_input.is_empty() {
                            writeln!(combined_input).expect("infallible");
                        }
                        write!(combined_input, "{input}").expect("infallible");

                        acc
                    });
            assert_uut(sum_length, &combined_input)?;
        }

        Ok(())
    }

    #[test]
    fn parse_partial_barcodes() {
        let test_cases = [
            // rustfmt hint
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ];
        for input in test_cases {
            let expected = input; // all one-to-one (does not tolerate whitespace)
            let code: HoleyCode = input.parse().unwrap();
            assert_eq!(format!("{code:?}"), expected, "failed for input {input:?}");
        }
    }
}
