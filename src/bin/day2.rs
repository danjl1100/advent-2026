use std::io::stdin;

fn main() -> eyre::Result<()> {
    println!("Hello, world.. on dayN");

    let found = dayN(stdin().lines())?;
    dbg!(&found);

    let Found {} = found;

    Ok(())
}

#[derive(Debug)]
struct Found {}

fn dayN<S, E>(lines: impl IntoIterator<Item = Result<S, E>>) -> eyre::Result<Found>
where
    S: AsRef<str> + std::fmt::Debug,
    E: std::error::Error + 'static + Send + Sync,
{
    for line in lines {
        let line = line?;
        todo!("{line:?}");
    }

    Ok(Found {})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() -> eyre::Result<()> {
        let input = "";

        let Found {} = dayN(input.lines().map(Ok::<_, !>))?;

        todo!();

        Ok(())
    }
}
