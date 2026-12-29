use std::fs::OpenOptions as Options;
fn log(p: &str) -> std::io::Result<()> {
    // boring:reason[101] A caller cannot authorize implicit creation.
    Options::new().append(true).create(true).open(p)?;
    Options::new().create_new(true).create(true).create_new(false).write(true).open(p)?;
    Ok(())
}
fn split(p: &str) -> std::io::Result<()> {
    let mut opts = Options::new();
    opts.write(true).create(true);
    opts.open(p)?;
    opts.create_new(true);
    opts.open(p)?;
    opts.create_new(false);
    opts.open(p)?;
    opts = Options::new();
    opts.append(true).open(p)?;
    Ok(())
}
