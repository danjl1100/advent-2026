use std::{
    collections::{BTreeMap, BTreeSet},
    io::stdin,
    str::FromStr,
};

use self::accumulator::Accumulator;

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on day5");

    let found = day5(stdin().lines())?;
    dbg!(&found);

    let Found {
        sum_of_3s,
        sum_of_infinite,
    } = found;
    dbg!(sum_of_3s);
    dbg!(sum_of_infinite);

    Ok(())
}

#[derive(Debug)]
struct Found {
    sum_of_3s: u64,
    sum_of_infinite: u64,
}

#[derive(Clone, Copy, Debug)]
struct ToSearch;

fn day5<S, E>(lines: impl IntoIterator<Item = Result<S, E>>) -> eyre::Result<Found>
where
    S: AsRef<str> + std::fmt::Debug,
    E: std::error::Error + 'static + Send + Sync,
{
    let mut lines = lines.into_iter();
    let Some(line) = lines.next() else {
        eyre::bail!("missing input line");
    };
    if let Some(extra) = lines.next() {
        eyre::bail!("unexpected extra line: {extra:?}");
    }
    let line = line?;
    let line = line.as_ref();

    let actions = parse_actions(line)?;

    let mut all = BTreeMap::new();
    // start with initial zero state -> `ToSearch`
    all.entry(Accumulator::default()).or_insert(Some(ToSearch));

    let mut sum_of_3s = None::<u64>;
    for depth in 1.. {
        let old_values: Vec<_> = all
            .iter()
            .filter_map(|(acc, state)| state.map(|ToSearch| *acc))
            .collect();
        let mut new_values = BTreeSet::new();
        for &action in &actions {
            for &acc in &old_values {
                let new_acc = acc.apply(action)?;
                if new_acc.value() < 10_000 {
                    new_values.insert(new_acc);
                }
            }
        }
        let new_values_empty = new_values.is_empty();
        for new_value in new_values {
            all.entry(new_value).or_insert(Some(ToSearch));
        }
        for value in &old_values {
            let entry = all.get_mut(value).expect("old_values from all");
            entry.take();
        }

        if depth == 3 {
            sum_of_3s = Some(all.keys().map(|acc| acc.value()).sum());
        }

        if new_values_empty {
            break;
        }
    }

    let sum_of_3s = sum_of_3s.expect("loop visited depth==3");
    let sum_of_infinite: u64 = all.keys().map(|acc| acc.value()).sum();
    Ok(Found {
        sum_of_3s,
        sum_of_infinite,
    })
}

fn parse_actions(input: &str) -> eyre::Result<Vec<Action>> {
    input
        .split(|c| c == ']' || c == '[' || char::is_whitespace(c))
        .filter_map(|elem| {
            let elem = elem.trim();
            (!elem.is_empty()).then_some(elem)
        })
        .map(|elem| elem.parse().map_err(eyre::Report::from))
        .collect()
}

#[derive(Clone, Copy)]
enum Action {
    Numeric(NumericAction),
    Visual(VisualAction),
}

/// Action operating from visual representation of the value in the accumulator
#[derive(Clone, Copy)]
enum VisualAction {
    /// `[A]`
    InsertDigits { number: u64 },
    /// `[A->B]`
    ReplaceDigits { from: u64, to: u64 },
    /// `[bksp]`
    DeleteDigit,
}

/// Action operating from the numeric value in the accumulator
#[derive(Clone, Copy)]
enum NumericAction {
    /// `[*A]`
    Multiply { factor: u64 },
    /// `[/A]`
    Divide { factor: u64 },
    /// `[oct]`
    ToOctal,
}

impl From<VisualAction> for Action {
    fn from(value: VisualAction) -> Self {
        Self::Visual(value)
    }
}
impl From<NumericAction> for Action {
    fn from(value: NumericAction) -> Self {
        Self::Numeric(value)
    }
}

#[derive(Debug, thiserror::Error)]
#[error("unknown action, {reason}: {input:?}")]
struct UnknownAction {
    input: String,
    reason: &'static str,
}
impl FromStr for Action {
    type Err = UnknownAction;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // simple patterns
        match s {
            "oct" => return Ok(NumericAction::ToOctal.into()),
            "bksp" => return Ok(VisualAction::DeleteDigit.into()),
            _ => {}
        }

        let make_err = |reason| UnknownAction {
            input: s.to_string(),
            reason,
        };
        if let Some(rest) = s.strip_prefix("*") {
            let factor = rest
                .parse()
                .map_err(|_| make_err("expected multiply operand"))?;
            return Ok(NumericAction::Multiply { factor }.into());
        }
        if let Some(rest) = s.strip_prefix("/") {
            let factor = rest
                .parse()
                .map_err(|_| make_err("expected divide operand"))?;
            return Ok(NumericAction::Divide { factor }.into());
        }
        if let Some((from, to)) = s.split_once("->") {
            let from = from
                .parse()
                .map_err(|_| make_err("expected `from` value"))?;
            let to = to.parse().map_err(|_| make_err("expected `to` value"))?;
            return Ok(VisualAction::ReplaceDigits { from, to }.into());
        }

        // remaining option is number insert
        let number = s
            .parse()
            .map_err(|_| make_err("expected single numeric value"))?;
        Ok(VisualAction::InsertDigits { number }.into())
    }
}

impl std::fmt::Debug for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Numeric(inner) => write!(f, "[{inner:?}]"),
            Self::Visual(inner) => write!(f, "[{inner:?}]"),
        }
    }
}
impl std::fmt::Debug for VisualAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InsertDigits { number } => write!(f, "{number}"),
            Self::ReplaceDigits { from, to } => write!(f, "{from}->{to}"),
            Self::DeleteDigit => write!(f, "bksp"),
        }
    }
}
impl std::fmt::Debug for NumericAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Multiply { factor } => write!(f, "*{factor}"),
            Self::Divide { factor } => write!(f, "/{factor}"),
            Self::ToOctal => write!(f, "oct"),
        }
    }
}

mod accumulator {
    use crate::Action;
    use eyre::Context as _;

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Accumulator(u64);
    impl Accumulator {
        pub fn value(self) -> u64 {
            self.0
        }
        pub fn apply(self, action: Action) -> eyre::Result<Self> {
            match action {
                Action::Numeric(numeric_action) => {
                    let old = self.value();
                    let new = numeric_action.apply_to(old);
                    Ok(Self(new))
                }
                Action::Visual(visual_action) => {
                    let old = self.value();
                    let old_str = old.to_string();
                    let new_str = visual_action.apply_to(old_str);
                    let new = if new_str.is_empty() {
                        0
                    } else {
                        new_str.parse().wrap_err_with(|| {
                            format!("{old} apply {visual_action:?} not a number: {new_str:?}")
                        })?
                    };
                    Ok(Self(new))
                }
            }
        }
    }
}
impl NumericAction {
    fn apply_to(self, acc: u64) -> u64 {
        match self {
            NumericAction::Multiply { factor } => acc * factor,
            NumericAction::Divide { factor } => acc / factor,
            NumericAction::ToOctal => format!("{acc:o}").parse().expect("octal is valid decimal"),
        }
    }
}
impl VisualAction {
    fn apply_to(self, acc: String) -> String {
        match self {
            VisualAction::InsertDigits { number } => format!("{acc}{number}"),
            VisualAction::ReplaceDigits { from, to } => {
                let from = from.to_string();
                let to = to.to_string();
                acc.split(&from).collect::<Vec<_>>().join(&to)
            }
            VisualAction::DeleteDigit => {
                let mut acc = acc;
                acc.pop();
                acc
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() -> eyre::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let Found {
            sum_of_3s,
            sum_of_infinite,
        } = day5(input.lines().map(Ok::<_, !>))?;
        assert_eq!(sum_of_3s, 4268);
        assert_eq!(sum_of_infinite, 35332647);

        Ok(())
    }

    #[test]
    fn operations() -> eyre::Result<()> {
        let test_cases = [
            (0, ""),
            (1, "[9][oct][bksp]"),
            (2, "[9][/2][/2]"),
            (4, "[9][/2]"),
            (5, "[9][oct][/2]"),
            (8, "[9][*9][bksp]"),
            (9, "[9]"),
            (11, "[9][oct]"),
            (13, "[9][oct][oct]"),
            (36, "[9][/2][*9]"),
            (40, "[9][*9][/2]"),
            (49, "[9][9][/2]"),
            (81, "[9][*9]"),
            (89, "[9][*9][1->9]"),
            (99, "[9][9]"),
            (119, "[9][oct][9]"),
            (121, "[9][*9][oct]"),
            (143, "[9][9][oct]"),
            (729, "[9][*9][*9]"),
            (819, "[9][*9][9]"),
            (891, "[9][9][*9]"),
            (999, "[9][9][9]"),
        ];
        for (expected_value, input) in test_cases {
            let actions = parse_actions(input)?;
            let mut acc = Accumulator::default();
            for action in actions {
                acc = acc.apply(action)?;
            }
            assert_eq!(
                acc.value(),
                expected_value,
                "expected value {expected_value} for input: {input:?}"
            );
        }
        Ok(())
    }
}
