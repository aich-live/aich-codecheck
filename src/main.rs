// Read one envelope from standard input and an optional annex file.
// A supplied file replaces the inline overrides.
#![forbid(unsafe_code)]
use aich_codecheck::{check, Input};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input: Input = serde_json::from_reader(std::io::stdin().lock())
        .map_err(|e| format!("not assessed: {e}"))?;
    let mut args = std::env::args_os().skip(1);
    if let Some(path) = args.next() {
        input.annex = serde_json::from_reader(std::fs::File::open(path)?)?;
    }
    if args.next().is_some() {
        return Err("expected at most one annex file".into());
    }
    println!("{}", serde_json::to_string(&check(&input)?)?);
    Ok(())
}
