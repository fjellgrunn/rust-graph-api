//! Use a synthetic account scope for the shared example.
use fjell_graph_api::Graph;
use fjell_types::{Id, loads};
use serde_json::Value;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema = serde_json::from_str(include_str!("../fixtures/schema.json"))?;
    let items = loads(include_str!("../fixtures/items.json"))?;
    let query = serde_json::from_str(include_str!("../fixtures/query.json"))?;
    let graph = Graph::new(&schema, items)?;
    let result = graph.query(&query, |key| {
        let root = key.loc().last().map_or(key.pk(), |location| &location.lk);
        key.kt() == "merchant" || root == &Id::from("acct-7")
    })?;
    assert_eq!(
        result,
        serde_json::from_str::<Value>(include_str!("../fixtures/result.json"))?
    );
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
