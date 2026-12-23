use std::{
    collections::{BTreeMap, BTreeSet},
    io::stdin,
};

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on DAY 1");

    let ids = day1(stdin().lines())?;
    dbg!(&ids);

    let Found {
        most_common_ids,
        least_common_ids,
    } = ids;

    let most_common_product: Id = most_common_ids.into_iter().product();
    dbg!(&most_common_product);

    let least_common_product: Id = least_common_ids.into_iter().product();
    dbg!(&least_common_product);

    Ok(())
}

#[derive(Debug)]
struct Found {
    // sets, order does not matter
    most_common_ids: BTreeSet<Id>,
    least_common_ids: BTreeSet<Id>,
}

fn day1<S, E>(lines: impl IntoIterator<Item = Result<S, E>>) -> eyre::Result<Found>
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

    let Some(most_common_ids) = collect_until(DESIRED_COUNT, || {
        ids_by_count.pop_last().map(|(_count, last_ids)| last_ids)
    }) else {
        eyre::bail!("no remaining entries for most_common_ids");
    };

    let Some(least_common_ids) = collect_until(DESIRED_COUNT, || {
        ids_by_count.pop_first().map(|(_count, last_ids)| last_ids)
    }) else {
        eyre::bail!("no remaining entries for least_common_ids");
    };

    Ok(Found {
        most_common_ids: most_common_ids.into_iter().collect(),
        least_common_ids: least_common_ids.into_iter().collect(),
    })
}

fn collect_until<I, T>(min_count: usize, mut next_fn: impl FnMut() -> Option<I>) -> Option<Vec<T>>
where
    I: IntoIterator<Item = T>,
{
    let mut accumulated: Vec<T> = Vec::new();
    while accumulated.len() < min_count {
        let elems = next_fn()?;
        accumulated.extend(elems);
    }
    Some(accumulated)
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

        let Found {
            most_common_ids,
            least_common_ids,
        } = day1(input.lines().map(Ok::<_, !>))?;

        assert_eq!(most_common_ids, [76, 57, 43].into_iter().map(Id).collect());
        let product: Id = most_common_ids.iter().copied().product();
        assert_eq!(product, Id(76 * 57 * 43));
        assert_eq!(product, Id(186276));

        assert_eq!(least_common_ids, [45, 78, 55].into_iter().map(Id).collect());
        let product: Id = least_common_ids.iter().copied().product();
        assert_eq!(product, Id(45 * 78 * 55));
        assert_eq!(product, Id(193050));

        Ok(())
    }
}
