use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;

fn main() -> anyhow::Result<()> {
    let got: pest::iterators::Pairs<'_, Rule>
        = Grammar::parse(Rule::file, "-273.45,-15\n123,8.7\n")?;
    println!("{:?}", got);
    Ok(())
}