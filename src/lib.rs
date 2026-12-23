//! Bounded Fjell graph queries over an indexed snapshot of portable Items.
#![forbid(unsafe_code)]

use fjell_types::{Error, Item, Key, Result, check, kind};
use fjell_validation::{validate_coordinate, validate_page};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

const MAX_OFFSET: usize = 1_000_000;
type Object = Map<String, Value>;

fn object(value: &Value) -> Result<&Object> {
    value.as_object().ok_or(Error::Invalid("expected object"))
}
fn optional_object(value: &Value, name: &str) -> Result<Object> {
    match value.get(name) {
        None => Ok(Object::new()),
        Some(v) => Ok(object(v)?.clone()),
    }
}
fn name(value: &Value) -> Result<String> {
    let s = value.as_str().ok_or(Error::Invalid("expected name"))?;
    kind(s)?;
    Ok(s.to_string())
}
fn names(value: &Value, limit: usize, unique: bool) -> Result<Vec<String>> {
    let list = value
        .as_array()
        .filter(|a| a.len() <= limit)
        .ok_or(Error::Invalid("expected name list"))?;
    let fields = list.iter().map(name).collect::<Result<Vec<_>>>()?;
    check(
        !unique || fields.iter().collect::<HashSet<_>>().len() == fields.len(),
        "repeated name",
    )?;
    Ok(fields)
}
fn bound(value: &Value, field: &str, default: usize, min: usize, max: usize) -> Result<usize> {
    match value.get(field) {
        Some(n) => n
            .as_u64()
            .and_then(|x| usize::try_from(x).ok())
            .filter(|x| (min..=max).contains(x))
            .ok_or(Error::Invalid("integer out of range")),
        None => Ok(default),
    }
}
#[derive(Clone)]
enum Direction {
    Children,
    Parent,
    Ref(String),
}
#[derive(Clone)]
struct Link {
    direction: Direction,
    target: String,
}
struct Source {
    parents: Vec<String>,
    fields: Vec<String>,
    filters: Vec<String>,
    edges: HashMap<String, Link>,
}
type Schema = HashMap<String, Source>;
fn parse_schema(schema: &Value) -> Result<Schema> {
    let mut sources = HashMap::new();
    for (kt, spec) in object(schema)? {
        kind(kt)?;
        check(
            object(spec)?
                .keys()
                .all(|k| matches!(k.as_str(), "parents" | "fields" | "filters" | "edges")),
            "unknown source property",
        )?;
        let parents = names(&spec["parents"], 5, false)?;
        let fields = names(&spec["fields"], 64, true)?;
        check(
            !fields
                .iter()
                .any(|s| matches!(s.as_str(), "key" | "refs" | "aggs" | "events")),
            "managed field",
        )?;
        let filters = spec
            .get("filters")
            .map(|v| names(v, 64, true))
            .transpose()?
            .unwrap_or_default();
        check(filters.iter().all(|f| fields.contains(f)), "invalid filter")?;
        let mut edges = HashMap::new();
        for (label, edge) in optional_object(spec, "edges")? {
            kind(&label)?;
            let target = name(&edge["target"])?;
            let direction = match (edge["kind"].as_str(), object(&edge)?.len()) {
                (Some("children"), 2) => Direction::Children,
                (Some("parent"), 2) => Direction::Parent,
                (Some("ref"), 3) => Direction::Ref(name(&edge["ref"])?),
                _ => return Err(Error::Invalid("invalid edge")),
            };
            edges.insert(label, Link { direction, target });
        }
        sources.insert(
            kt.clone(),
            Source {
                parents,
                fields,
                filters,
                edges,
            },
        );
    }
    for (kt, source) in &sources {
        for link in source.edges.values() {
            let target = sources
                .get(&link.target)
                .ok_or(Error::Invalid("unknown target"))?;
            match link.direction {
                Direction::Children => check(
                    target
                        .parents
                        .iter()
                        .eq(std::iter::once(kt).chain(&source.parents)),
                    "invalid containment",
                )?,
                Direction::Parent => check(
                    source
                        .parents
                        .iter()
                        .eq(std::iter::once(&link.target).chain(&target.parents)),
                    "invalid parent",
                )?,
                Direction::Ref(_) => (),
            }
        }
    }
    Ok(sources)
}

fn coordinate(sources: &Schema, key: &Key, kt: &str) -> Result<()> {
    let source = sources.get(kt).ok_or(Error::Invalid("unknown source"))?;
    let coordinate = std::iter::once(kt)
        .chain(source.parents.iter().map(String::as_str))
        .collect::<Vec<_>>();
    validate_coordinate(key, &coordinate)
}

struct Plan {
    fields: Vec<String>,
    limit: usize,
    offset: usize,
    filters: Object,
    edges: Vec<(String, Link, Plan)>,
}

struct Planner<'a> {
    sources: &'a Schema,
    remaining: usize,
    max_depth: usize,
}
impl Planner<'_> {
    fn visit(
        &mut self,
        kt: &str,
        spec: &Value,
        depth: usize,
        width: usize,
        many: bool,
    ) -> Result<Plan> {
        check(depth <= self.max_depth, "BUDGET")?;
        let source = self
            .sources
            .get(kt)
            .ok_or(Error::Invalid("unknown source"))?;
        check(
            object(spec)?.keys().all(|k| match k.as_str() {
                "select" | "expand" => true,
                "root" => depth == 0,
                "where" | "offset" | "limit" => many,
                _ => false,
            }),
            "unknown query property",
        )?;
        let fields = names(&spec["select"], 64, true)?;
        check(
            fields.iter().all(|f| source.fields.contains(f)),
            "undeclared field",
        )?;
        let limit = bound(spec, "limit", 10, 1, 50)?;
        let offset = bound(spec, "offset", 0, 0, MAX_OFFSET)?;
        validate_page(kt, limit, offset)?;
        let filters = optional_object(spec, "where")?;
        for (field, value) in &filters {
            check(source.filters.contains(field), "undeclared filter")?;
            match value {
                Value::Bool(_) | Value::Null => (),
                Value::String(s) => {
                    Key::new("literal", s.as_str())?;
                }
                _ => {
                    Key::new(
                        "literal",
                        value.as_i64().ok_or(Error::Invalid("invalid literal"))?,
                    )?;
                }
            }
        }
        let mut edges = vec![];
        if let Some(expand) = spec.get("expand") {
            for (label, child) in object(expand)? {
                let link = source
                    .edges
                    .get(label)
                    .ok_or(Error::Invalid("undeclared edge"))?;
                let batch = matches!(link.direction, Direction::Children);
                let take = if batch {
                    bound(child, "limit", 10, 1, 50)?
                } else {
                    1
                };
                self.remaining = self
                    .remaining
                    .checked_sub(width * (take + usize::from(batch)))
                    .ok_or(Error::Invalid("BUDGET"))?;
                let target = self.visit(&link.target, child, depth + 1, width * take, batch)?;
                edges.push((label.clone(), link.clone(), target));
            }
        }
        Ok(Plan {
            fields,
            limit,
            offset,
            filters,
            edges,
        })
    }
}

/// A fixed source schema and a stable, ordered snapshot. Rebuild for changed data.
pub struct Graph {
    sources: Schema,
    rows: HashMap<Key, Item>,
    children: HashMap<Key, HashMap<String, Vec<Key>>>,
    max_depth: usize,
    max_work: usize,
    max_scan: usize,
}

impl Graph {
    pub fn new(schema: &Value, items: impl IntoIterator<Item = Item>) -> Result<Self> {
        Self::with_limits(schema, items, 5, 500, 100_000)
    }
    pub fn with_limits(
        schema: &Value,
        items: impl IntoIterator<Item = Item>,
        max_depth: usize,
        max_work: usize,
        max_scan: usize,
    ) -> Result<Self> {
        check(
            max_depth <= 10
                && (1..=10_000).contains(&max_work)
                && (1..=10_000_000).contains(&max_scan),
            "invalid server limits",
        )?;
        let sources = parse_schema(schema)?;
        let mut rows = HashMap::new();
        let mut children: HashMap<Key, HashMap<String, Vec<Key>>> = HashMap::new();
        for row in items {
            let key = row.key();
            coordinate(&sources, key, key.kt())?;
            if let Some(parent) = key.parent() {
                children
                    .entry(parent)
                    .or_default()
                    .entry(key.kt().to_string())
                    .or_default()
                    .push(key.clone());
            }
            check(rows.insert(key.clone(), row).is_none(), "duplicate item")?;
        }
        Ok(Self {
            sources,
            rows,
            children,
            max_depth,
            max_work,
            max_scan,
        })
    }

    /// Compile the complete selection first. A denied or missing root returns JSON null.
    pub fn query(&self, request: &Value, can_read: impl FnMut(&Key) -> bool) -> Result<Value> {
        let root = Key::from_value(&request["root"])?;
        coordinate(&self.sources, &root, root.kt())?;
        let mut planner = Planner {
            sources: &self.sources,
            remaining: self.max_work - 1,
            max_depth: self.max_depth,
        };
        let plan = planner.visit(root.kt(), request, 0, 1, false)?;
        let mut context = Scope {
            can_read,
            visited: HashMap::new(),
            remaining: self.max_scan,
        };
        match context.read(self, &root)? {
            Some(item) => self.expand(item, &plan, &mut context),
            None => Ok(Value::Null),
        }
    }

    fn expand(
        &self,
        item: &Item,
        plan: &Plan,
        scope: &mut Scope<impl FnMut(&Key) -> bool>,
    ) -> Result<Value> {
        let mut fields = Object::new();
        for field in &plan.fields {
            let value = item
                .data()
                .get(field)
                .filter(|v| !v.is_object() && !v.is_array())
                .ok_or(Error::Invalid("missing or non-scalar field"))?;
            fields.insert(field.clone(), value.clone());
        }
        let mut edges = Object::new();
        for (label, link, target) in &plan.edges {
            let mut nodes: Vec<Value> = vec![];
            let mut next = None;
            match &link.direction {
                Direction::Children => {
                    let keys = self
                        .children
                        .get(item.key())
                        .and_then(|kinds| kinds.get(&link.target));
                    let mut skipped = 0;
                    for key in keys.into_iter().flatten() {
                        let Some(row) = scope.read(self, key)? else {
                            continue;
                        };
                        if !matches_filters(row.data(), &target.filters) {
                            continue;
                        }
                        if skipped < target.offset {
                            skipped += 1;
                            continue;
                        }
                        if nodes.len() == target.limit {
                            let offset = target.offset + target.limit;
                            check(offset <= MAX_OFFSET, "BUDGET")?;
                            next = Some(offset);
                            break;
                        }
                        nodes.push(self.expand(row, target, scope)?);
                    }
                }
                direction => {
                    let candidate = if let Direction::Ref(field) = direction {
                        item.reference(field)?
                    } else {
                        item.key().parent()
                    };
                    if let Some(key) = candidate {
                        coordinate(&self.sources, &key, &link.target)?;
                        if let Some(row) = scope.read(self, &key)? {
                            nodes.push(self.expand(row, target, scope)?);
                        }
                    }
                }
            }
            edges.insert(label.clone(), json!({"nodes":nodes,"nextOffset":next}));
        }
        Ok(json!({"key":item.key(),"fields":fields,"edges":edges}))
    }
}

fn matches_filters(row: &Value, filters: &Object) -> bool {
    filters.iter().all(|(field, value)| {
        row.get(field).is_some_and(|v| {
            if v.is_number() && value.is_number() {
                v.as_f64() == value.as_f64()
            } else {
                v == value
            }
        })
    })
}
struct Scope<F> {
    can_read: F,
    visited: HashMap<Key, bool>,
    remaining: usize,
}
impl<F: FnMut(&Key) -> bool> Scope<F> {
    fn read<'a>(&mut self, graph: &'a Graph, key: &Key) -> Result<Option<&'a Item>> {
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or(Error::Invalid("BUDGET"))?;
        let allowed = self
            .visited
            .entry(key.clone())
            .or_insert_with(|| (self.can_read)(key));
        Ok(if *allowed { graph.rows.get(key) } else { None })
    }
}
