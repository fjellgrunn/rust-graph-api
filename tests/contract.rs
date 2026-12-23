use fjell_graph_api::Graph;
use fjell_types::{Error, Id, Item, Key, Result, loads};
use serde_json::{Value, json};
use std::collections::HashMap;

fn schema() -> Value {
    serde_json::from_str(include_str!("../fixtures/schema.json")).unwrap()
}
fn rows() -> Vec<Item> {
    loads(include_str!("../fixtures/items.json")).unwrap()
}
fn query() -> Value {
    serde_json::from_str(include_str!("../fixtures/query.json")).unwrap()
}
fn entries() -> Value {
    json!({"root":rows()[1].key(),"select":[],"expand":{"entries":{"select":["category"],"limit":1}}})
}

#[test]
fn shared_example_and_local_authorization() -> Result<()> {
    let graph = Graph::new(&schema(), rows())?;
    let mut visits = HashMap::new();
    let result = graph.query(&query(), |k| {
        *visits.entry(k.clone()).or_insert(0) += 1;
        true
    })?;
    assert_eq!(
        result,
        serde_json::from_str::<Value>(include_str!("../fixtures/result.json")).unwrap()
    );
    assert_eq!(visits[rows()[4].key()], 1);
    assert!(graph.query(&query(), |_| false)?.is_null());
    Ok(())
}

#[test]
fn typescript_conformance() -> Result<()> {
    let graph = Graph::new(&schema(), rows())?;
    let cases: Vec<Value> = serde_json::from_str(include_str!("../fixtures/cases.json")).unwrap();
    assert_eq!(cases.len(), 39);
    for case in cases {
        let context = &case["context"];
        let account = Id::from(context["account"].as_str().unwrap());
        let mut visits = 0;
        let result = graph.query(&case["query"], |k| {
            visits += 1;
            if k.kt() == "merchant" {
                context["directory"] == true
            } else {
                k.loc().last().map_or(k.pk(), |p| &p.lk) == &account
            }
        });
        if let Some(code) = case["error"].as_str() {
            assert_eq!(visits, 0, "{}", case["name"]);
            assert!(matches!(result, Err(Error::Invalid(_))), "{}", case["name"]);
            assert_eq!(
                matches!(result, Err(Error::Invalid("BUDGET"))),
                code == "BUDGET",
                "{}",
                case["name"]
            );
        } else {
            assert_eq!(result?, case["expected"], "{}", case["name"]);
        }
    }
    Ok(())
}

fn moved(item: &Item, key: Key) -> Result<Item> {
    let mut body = item.data().clone();
    body["key"] = json!(key);
    Item::new(body)
}

#[test]
fn per_parent_pages_and_visibility_before_paging() -> Result<()> {
    let mut items = rows();
    let foreign = Key::new("account", "acct-8")?
        .child("statement", "2026-11")?
        .child("entry", 0)?;
    items.push(moved(&items[2], foreign)?);
    let second = items[0].key().child("statement", "2026-12")?;
    items.push(moved(&items[1], second.clone())?);
    for index in [2, 3] {
        items.push(moved(
            &items[index],
            second.child("entry", items[index].key().pk().clone())?,
        )?);
    }
    let graph = Graph::new(&schema(), items.clone())?;
    let mut request = query();
    request["expand"]["statements"]["expand"]["entries"]["limit"] = json!(1);
    let response = graph.query(&request, |_| true)?;
    let statements = response["edges"]["statements"]["nodes"].as_array().unwrap();
    assert_eq!(statements.len(), 2);
    for statement in statements {
        let page = &statement["edges"]["entries"];
        assert_eq!(page["nextOffset"], 1);
        let key = Key::from_value(&page["nodes"][0]["key"])?;
        assert_eq!(key.parent(), Some(Key::from_value(&statement["key"])?));
    }
    let visible = |k: &Key| k != items[2].key();
    let page = graph.query(&entries(), visible)?;
    let list = &page["edges"]["entries"];
    assert!(list["nextOffset"].is_null());
    assert_eq!(list["nodes"][0]["key"], json!(items[3].key()));
    let mut end = entries();
    end["expand"]["entries"]["offset"] = json!(1);
    assert_eq!(
        graph.query(&end, visible)?["edges"]["entries"]["nodes"],
        json!([])
    );
    Ok(())
}

#[test]
fn filter_number_types_and_missing_values() -> Result<()> {
    let r = rows();
    for (value, test, matched) in [
        (json!(1), json!(true), false),
        (json!(false), json!(0), false),
        (json!(1.0), json!(1), true),
        (Value::Null, Value::Null, true),
    ] {
        let graph = Graph::new(
            &schema(),
            [r[1].clone(), r[2].with_field("category", value)?],
        )?;
        let mut spec = entries();
        spec["expand"]["entries"]["where"] = json!({"category":test});
        let result = graph.query(&spec, |_| true)?;
        assert_eq!(
            !result["edges"]["entries"]["nodes"]
                .as_array()
                .unwrap()
                .is_empty(),
            matched
        );
    }
    let mut missing = r[2].data().clone();
    missing.as_object_mut().unwrap().remove("category");
    for row in [Item::new(missing)?, r[2].with_field("category", json!([]))?] {
        let graph = Graph::new(&schema(), [r[1].clone(), row])?;
        assert!(graph.query(&entries(), |_| true).is_err());
    }
    Ok(())
}

#[test]
fn references_must_match_declared_type() -> Result<()> {
    let r = rows();
    let spec = json!({"root":r[2].key(),"select":[],"expand":{"merchant":{"select":["name"]}}});
    for row in [r[2].clone(), r[2].with_field("refs", json!({}))?] {
        let graph = Graph::new(&schema(), [row])?;
        assert_eq!(
            graph.query(&spec, |_| true)?["edges"]["merchant"]["nodes"],
            json!([])
        );
    }
    let wrong = r[2].with_field("refs", json!({"merchant":{"key":r[0].key()}}))?;
    let graph = Graph::new(&schema(), [wrong, r[0].clone()])?;
    assert!(graph.query(&spec, |_| true).is_err());
    assert!(Graph::new(&schema(), [r[0].clone(), r[0].clone()]).is_err());
    Ok(())
}

#[test]
fn reject_invalid_schemas_and_server_limits() {
    for changes in [
        json!({"fields":["events"]}),
        json!({"fields":["label","label"]}),
        json!({"filters":["unknown"]}),
        json!({"parents":"foo"}),
        json!({"edges":{"x":{"kind":"other","target":"entry"}}}),
        json!({"edges":{"x":{"kind":"ref","target":"entry"}}}),
        json!({"edges":{"x":{"kind":"ref","target":"none","ref":"t"}}}),
        json!({"edges":{"x":{"kind":"children","target":"entry"}}}),
        json!({"edges":{"x":{"kind":"parent","target":"entry"}}}),
        json!({"extra":true}),
    ] {
        let mut broken = schema();
        broken["account"]
            .as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());
        assert!(Graph::new(&broken, rows()).is_err());
    }
    for (depth, work, scan) in [(11, 1, 1), (0, 0, 1), (5, 10001, 1), (5, 500, 0)] {
        assert!(Graph::with_limits(&schema(), rows(), depth, work, scan).is_err());
    }
}

#[test]
fn resource_limits_count_lookahead_and_denied_candidates() -> Result<()> {
    for (depth, work, scan) in [(0, 500, 10), (5, 2, 10), (5, 500, 1)] {
        let graph = Graph::with_limits(&schema(), rows(), depth, work, scan)?;
        assert!(matches!(
            graph.query(&entries(), |k| k.kt() != "entry"),
            Err(Error::Invalid("BUDGET"))
        ));
    }
    let graph = Graph::with_limits(&schema(), rows(), 5, 3, 10)?;
    assert_eq!(
        graph.query(&entries(), |_| true)?["edges"]["entries"]["nextOffset"],
        1
    );
    Ok(())
}
