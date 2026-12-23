use std::{collections::BTreeMap, io::stdin};

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on DAY 1");

    let ids = day1(stdin().lines())?;
    dbg!(&ids);

    let product: Id = ids.into_iter().product();
    dbg!(&product);

    Ok(())
}

fn day1<S, E>(lines: impl IntoIterator<Item = Result<S, E>>) -> eyre::Result<Vec<Id>>
where
    S: AsRef<str>,
    // TODO: why does this bound fail on the "parse" try operation?
    // eyre::Report: From<E>,
    E: std::error::Error + 'static + Send + Sync,
{
    const DESIRED_COUNT: usize = 3;

    let mut counts: BTreeMap<Id, usize> = BTreeMap::new();

    for line in lines {
        let line = line?;
        let id: u64 = line.as_ref().parse()?;

        let entry = counts.entry(Id(id)).or_default();
        *entry += 1;
    }

    // dbg!(&counts);

    let mut ids_by_count: BTreeMap<usize, Vec<Id>> = BTreeMap::new();
    for (id, count) in counts {
        let entry = ids_by_count.entry(count).or_default();
        entry.push(id);
    }

    let mut most_common_ids: Vec<Id> = Vec::new();
    while most_common_ids.len() < DESIRED_COUNT {
        let Some((_count, last_ids)) = ids_by_count.pop_last() else {
            eyre::bail!("no remaining entries");
        };
        most_common_ids.extend(last_ids);
    }

    Ok(most_common_ids)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Id(u64);
impl std::fmt::Debug for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self(id) = self;
        write!(f, "{id}")
    }
}
impl std::iter::Product for Id {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        let product = iter.into_iter().map(|Self(id)| id).product();
        Self(product)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::BTreeSet;

    #[test]
    fn sample() -> eyre::Result<()> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        let result = day1(input.lines().map(Ok::<_, !>))?;
        let product: Id = result.iter().copied().product();

        // compare as sets, order does not matter
        let result_set: BTreeSet<_> = result.into_iter().collect();

        assert_eq!(result_set, [76, 57, 43].into_iter().map(Id).collect());
        assert_eq!(product, Id(76 * 57 * 43));
        assert_eq!(product, Id(186276));
        Ok(())
    }
}
