use std::{collections::BTreeMap, io::stdin, num::NonZeroUsize};

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on day2");

    let found = day2(stdin().lines())?;
    dbg!(&found);

    let Found {
        input_distance,
        longest_distance,
    } = found;
    dbg!(input_distance, longest_distance);

    Ok(())
}

#[derive(Debug)]
struct Found {
    input_distance: usize,
    longest_distance: usize,
}

fn day2<S, E>(lines: impl IntoIterator<Item = Result<S, E>>) -> eyre::Result<Found>
where
    S: AsRef<str> + std::fmt::Debug,
    E: std::error::Error + 'static + Send + Sync,
{
    let mut lines = lines.into_iter();
    let Some(line) = lines.next() else {
        eyre::bail!("empty input");
    };
    if let Some(extra_line) = lines.next() {
        eyre::bail!("extra trailing lines: {extra_line:?}");
    }
    let line = line?;

    let input_distance = {
        let mut position = Waypoint::default();
        let mut input_distance = 0;
        for c in line.as_ref().chars() {
            let next = Waypoint::try_from(c)?;
            input_distance += position.dist_to_next(next).get();

            position = next;
        }
        input_distance
    };

    let longest_distance = get_longest_distance(line.as_ref())?;

    Ok(Found {
        input_distance,
        longest_distance,
    })
}

fn get_longest_distance(line: &str) -> eyre::Result<usize> {
    let mut position_counts: BTreeMap<Waypoint, usize> = BTreeMap::new();
    for c in line.chars() {
        let w = Waypoint::try_from(c)?;
        let count = position_counts.entry(w).or_default();
        *count += 1;
    }

    let mut position = Waypoint::default();
    let mut longest_distance = 0;
    loop {
        let mut options = position.longest_options();
        let next = loop {
            let Some(option) = options.next() else {
                return Ok(longest_distance);
            };
            match position_counts.entry(option) {
                std::collections::btree_map::Entry::Vacant(_) => {
                    // option not available, next
                    continue;
                }
                std::collections::btree_map::Entry::Occupied(mut entry) => {
                    let count = entry.get_mut();
                    *count -= 1;
                    if *count == 0 {
                        entry.remove();
                    }
                    break option;
                }
            }
        };

        longest_distance += position.dist_to_next(next).get();
        position = next;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    #[default]
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}
impl Waypoint {
    const COUNT: usize = 6;
    const FIRST: Self = Self::Red;
    const LAST: Self = Self::Violet;
    fn dist_to_next(self, next: Self) -> NonZeroUsize {
        let from = usize::from(self);
        let to = usize::from(next);
        to.checked_sub(from).and_then(NonZeroUsize::new).unwrap_or(
            (to + Self::COUNT)
                .checked_sub(from)
                .and_then(NonZeroUsize::new)
                .expect("Waypoints within WAYPOINT_COUNT"),
        )
    }
    fn longest_options(self) -> impl Iterator<Item = Self> {
        let first = usize::from(Self::FIRST);
        let last = usize::from(Self::LAST);
        let this = usize::from(self);

        (first..=this)
            .rev()
            .chain((this..=last).rev())
            .map(|i| Self::try_from(i).expect("first-last is in bounds"))
            .take(Self::COUNT)
    }
}

impl From<Waypoint> for usize {
    fn from(value: Waypoint) -> Self {
        // consolidate the scary "as" cast to one place
        value as _
    }
}
impl TryFrom<usize> for Waypoint {
    type Error = ();
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        let value = match value {
            v if v == usize::from(Self::Red) => Self::Red,
            v if v == usize::from(Self::Orange) => Self::Orange,
            v if v == usize::from(Self::Yellow) => Self::Yellow,
            v if v == usize::from(Self::Green) => Self::Green,
            v if v == usize::from(Self::Blue) => Self::Blue,
            v if v == usize::from(Self::Violet) => Self::Violet,
            _ => return Err(()),
        };
        Ok(value)
    }
}

#[derive(Debug, thiserror::Error)]
#[error("invalid waypoint {0:?}")]
struct InvalidWaypoint(char);
impl TryFrom<char> for Waypoint {
    type Error = InvalidWaypoint;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let value = match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => return Err(InvalidWaypoint(value)),
        };
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Samples for part 1 - finding the distance in the input path
    #[test]
    fn sample_input_distances() -> eyre::Result<()> {
        let expected = [
            // rustfmt hint
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (input, expected_distance) in expected {
            let Found { input_distance, .. } = day2(input.lines().map(Ok::<_, !>))?;

            dbg!(input);
            assert_eq!(input_distance, expected_distance);
        }

        Ok(())
    }

    /// Samples for part 2 - finding the longest distance using the input letters
    #[test]
    fn sample_longest_distances() -> eyre::Result<()> {
        let expected = [
            // rustfmt hint
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, expected_distance) in expected {
            let Found {
                longest_distance, ..
            } = day2(input.lines().map(Ok::<_, !>))?;

            dbg!(input);
            assert_eq!(longest_distance, expected_distance);
        }

        Ok(())
    }

    #[test]
    fn step_distance() {
        use Waypoint::{Blue, Orange, Red, Violet};
        let cases = [
            // rustfmt hint
            ((Red, Orange), 1),
            ((Orange, Blue), 3),
            ((Blue, Blue), 6),
            ((Blue, Violet), 1),
            ((Violet, Blue), 5),
        ];
        for ((from, to), expected) in cases {
            assert_eq!(
                from.dist_to_next(to).get(),
                expected,
                "{from:?} --> {to:?} expected {expected}"
            );
        }
    }

    #[test]
    fn longest_options() {
        use Waypoint::{Blue, Green, Orange, Red, Violet, Yellow};
        let cases = [(Red, vec![Red, Violet, Blue, Green, Yellow, Orange])];
        for (start, expected) in cases {
            let options: Vec<_> = start.longest_options().collect();
            assert_eq!(options, expected, "longest options for {start:?}");
        }
    }
}
