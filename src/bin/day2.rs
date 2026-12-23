use std::{io::stdin, num::NonZeroUsize};

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on day2");

    let found = day2(stdin().lines())?;
    dbg!(&found);

    let Found { distance } = found;
    dbg!(distance);

    Ok(())
}

#[derive(Debug)]
struct Found {
    distance: usize,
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

    let mut position = Waypoint::default();
    let mut distance = 0;
    for c in line.as_ref().chars() {
        let next = Waypoint::try_from(c)?;
        distance += position.dist_to_next(next).get();

        position = next;
    }

    Ok(Found { distance })
}

const WAYPOINT_COUNT: usize = 6;
#[derive(Clone, Copy, Debug, Default)]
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
    fn dist_to_next(self, next: Self) -> NonZeroUsize {
        let from = self as usize;
        let to = next as usize;
        to.checked_sub(from).and_then(NonZeroUsize::new).unwrap_or(
            (to + WAYPOINT_COUNT)
                .checked_sub(from)
                .and_then(NonZeroUsize::new)
                .expect("Waypoints within WAYPOINT_COUNT"),
        )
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

    #[test]
    fn sample() -> eyre::Result<()> {
        let expected = [
            // rustfmt hint
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (input, expected_distance) in expected {
            let Found { distance } = day2(input.lines().map(Ok::<_, !>))?;

            dbg!(input);
            assert_eq!(distance, expected_distance);
        }

        Ok(())
    }

    #[test]
    fn distances() {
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
}
