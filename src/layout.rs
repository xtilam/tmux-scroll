//! Column maths on tmux's JSON window layout (tmux >= 3.8).

use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
  pub width: i64,
  pub panes: Vec<String>,
}

pub struct Applied {
  pub total: i64,
  pub layout: String,
  pub columns: Vec<Column>,
}

/// Pane ids of a subtree, left to right, top to bottom.
fn panes(node: &Value) -> Vec<String> {
  let mut panes = Vec::new();
  collect_panes(node, &mut panes);
  panes
}

fn collect_panes(node: &Value, panes: &mut Vec<String>) {
  if node.get("t").and_then(Value::as_str) == Some("p") {
    if let Some(id) = node.get("I").and_then(Value::as_str) {
      panes.push(id.to_string());
    }
    return;
  }
  if let Some(children) = node.get("c").and_then(Value::as_array) {
    for child in children {
      collect_panes(child, panes);
    }
  }
}

/// Columns of a window: the children of the top-level horizontal node, or the root itself.
fn split_columns(root: &Value) -> Vec<Value> {
  match root.get("t").and_then(Value::as_str) {
    Some("h") => root
      .get("c")
      .and_then(Value::as_array)
      .cloned()
      .unwrap_or_default(),
    _ => vec![root.clone()],
  }
}

fn dim(node: &Value, key: &str) -> i64 {
  node.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// Width in cells for a percentage of the terminal, accounting for borders.
pub fn cells(percent: f64, client_width: i64) -> i64 {
  let width = ((client_width + 1) as f64 * percent / 100.0) as i64 - 1;
  width.max(1)
}

/// Resolve column widths from pane cache, active pane first, else `default_width`.
fn columns_with_widths(
  root: &Value,
  stored: &HashMap<String, String>,
  default_width: Option<i64>,
  active: Option<&str>,
) -> Vec<Column> {
  split_columns(root)
    .iter()
    .map(|column| {
      let panes = panes(column);
      let active_width = active
        .filter(|id| panes.iter().any(|pane| pane == *id))
        .and_then(|id| stored.get(id))
        .filter(|width| !width.is_empty());
      let stored_width = active_width.or_else(|| {
        panes
          .iter()
          .find_map(|pane| stored.get(pane).filter(|width| !width.is_empty()))
      });
      let width = match stored_width.and_then(|width| width.trim().parse::<f64>().ok()) {
        Some(width) => (width as i64).max(1),
        None => default_width.unwrap_or_else(|| dim(column, "w")),
      };
      Column { width, panes }
    })
    .collect()
}

/// Share `available` cells among `children` in proportion to their current size.
fn split_sizes(children: &[Value], key: &str, available: i64) -> Vec<i64> {
  let total: i64 = children.iter().map(|child| dim(child, key)).sum();
  let usable = available - children.len() as i64 + 1;
  let mut sizes = Vec::with_capacity(children.len());
  let mut used = 0;
  for child in &children[..children.len().saturating_sub(1)] {
    let size = (dim(child, key) * usable / total).max(1);
    used += size;
    sizes.push(size);
  }
  sizes.push((usable - used).max(1));
  sizes
}

fn set_dim(node: &mut Value, key: &str, value: i64) {
  if let Some(object) = node.as_object_mut() {
    object.insert(key.to_string(), json!(value));
  }
}

/// Resize a subtree to `width` x `height` at (`x`, `y`), keeping child proportions.
fn scale(node: &mut Value, x: i64, y: i64, width: i64, height: i64) {
  set_dim(node, "x", x);
  set_dim(node, "y", y);
  set_dim(node, "w", width);
  set_dim(node, "h", height);

  let horizontal = match node.get("t").and_then(Value::as_str) {
    Some("h") => true,
    Some("v") => false,
    _ => return,
  };
  let Some(children) = node.get_mut("c").and_then(Value::as_array_mut) else {
    return;
  };
  let (key, available) = if horizontal {
    ("w", width)
  } else {
    ("h", height)
  };
  let sizes = split_sizes(children, key, available);
  let mut cursor = if horizontal { x } else { y };
  for (child, size) in children.iter_mut().zip(sizes) {
    if horizontal {
      scale(child, cursor, y, size, height);
    } else {
      scale(child, x, cursor, width, size);
    }
    cursor += size + 1;
  }
}

/// Columns of a layout plus their stored widths, without changing anything.
pub fn columns(
  layout: &str,
  stored: &HashMap<String, String>,
  default_width: Option<i64>,
  active: Option<&str>,
) -> Option<Vec<Column>> {
  let document: Value = serde_json::from_str(layout).ok()?;
  Some(columns_with_widths(
    document.get("L")?,
    stored,
    default_width,
    active,
  ))
}

/// Lay columns out at their widths, scale the tree to `height`, and optionally reorder.
pub fn apply(
  layout: &str,
  height: i64,
  order: Option<&[usize]>,
  stored: &HashMap<String, String>,
  default_width: Option<i64>,
  active: Option<&str>,
) -> Option<Applied> {
  let mut document: Value = serde_json::from_str(layout).ok()?;
  let tree = document.get_mut("L")?;

  let mut columns = columns_with_widths(tree, stored, default_width, active);
  let mut nodes = split_columns(tree);
  if let Some(order) = order {
    columns = order
      .iter()
      .filter_map(|index| columns.get(*index).cloned())
      .collect();
    nodes = order
      .iter()
      .filter_map(|index| nodes.get(*index).cloned())
      .collect();
  }
  let total = columns.iter().map(|column| column.width).sum::<i64>() + columns.len() as i64 - 1;

  if tree.get("t").and_then(Value::as_str) == Some("h") {
    let mut x = 0;
    for (node, column) in nodes.iter_mut().zip(&columns) {
      scale(node, x, 0, column.width, height);
      x += column.width + 1;
    }
    if let Some(object) = tree.as_object_mut() {
      object.insert("c".to_string(), Value::Array(nodes));
    }
    set_dim(tree, "x", 0);
    set_dim(tree, "y", 0);
    set_dim(tree, "w", total);
    set_dim(tree, "h", height);
  } else {
    let width = columns.first().map_or(1, |column| column.width);
    scale(tree, 0, 0, width, height);
  }

  Some(Applied {
    total,
    layout: serde_json::to_string(&document).ok()?,
    columns,
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  fn stored(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
      .iter()
      .map(|(key, value)| (key.to_string(), value.to_string()))
      .collect()
  }

  fn column(width: i64, panes: &[&str]) -> Column {
    Column {
      width,
      panes: panes.iter().map(|pane| pane.to_string()).collect(),
    }
  }

  fn fixture() -> String {
    r#"{"L":{"t":"h","x":0,"y":0,"w":211,"h":20,"c":[
      {"t":"p","x":0,"y":0,"w":50,"h":20,"I":"%0","active":0},
      {"t":"p","x":51,"y":0,"w":60,"h":20,"I":"%1","active":1},
      {"t":"v","x":112,"y":0,"w":99,"h":20,"c":[
        {"t":"p","x":112,"y":0,"w":99,"h":9,"I":"%2"},
        {"t":"p","x":112,"y":10,"w":99,"h":10,"I":"%3","active":1}
      ]}
    ]}}"#
      .to_string()
  }

  #[test]
  fn reads_columns_and_panes() {
    let columns = columns(&fixture(), &HashMap::new(), None, None).unwrap();
    assert_eq!(columns.len(), 3);
    assert_eq!(columns[0].panes, vec!["%0"]);
    assert_eq!(columns[2].panes, vec!["%2", "%3"]);
  }

  #[test]
  fn stored_width_wins_over_layout_width() {
    let columns = columns(
      &fixture(),
      &stored(&[("%1", "80"), ("%3", "40")]),
      None,
      None,
    )
    .unwrap();
    assert_eq!(
      columns.iter().map(|c| c.width).collect::<Vec<_>>(),
      vec![50, 80, 40]
    );
  }

  #[test]
  fn empty_stored_width_falls_back_to_layout() {
    let columns = columns(&fixture(), &stored(&[("%0", "")]), None, None).unwrap();
    assert_eq!(
      columns.iter().map(|c| c.width).collect::<Vec<_>>(),
      vec![50, 60, 99]
    );
  }

  #[test]
  fn missing_width_uses_the_preset_default() {
    let columns = columns(&fixture(), &HashMap::new(), Some(40), None).unwrap();
    assert_eq!(
      columns.iter().map(|c| c.width).collect::<Vec<_>>(),
      vec![40, 40, 40]
    );

    let applied = apply(&fixture(), 20, None, &HashMap::new(), Some(40), None).unwrap();
    assert_eq!(applied.total, 40 * 3 + 2);
    assert_eq!(
      applied.columns,
      vec![
        column(40, &["%0"]),
        column(40, &["%1"]),
        column(40, &["%2", "%3"]),
      ]
    );
  }

  #[test]
  fn stored_width_still_wins_over_the_default() {
    let columns = columns(
      &fixture(),
      &stored(&[("%0", "12"), ("%1", "20"), ("%3", "30")]),
      Some(40),
      None,
    )
    .unwrap();
    assert_eq!(
      columns.iter().map(|c| c.width).collect::<Vec<_>>(),
      vec![12, 20, 30]
    );
  }

  #[test]
  fn active_pane_width_wins_inside_its_column() {
    let widths = stored(&[("%0", "30"), ("%1", "40"), ("%2", "50"), ("%3", "70")]);

    let applied = apply(&fixture(), 20, None, &widths, None, Some("%3")).unwrap();
    assert_eq!(applied.columns[2].width, 70);

    let applied = apply(&fixture(), 20, None, &widths, None, Some("%0")).unwrap();
    assert_eq!(applied.columns[2].width, 50);

    let applied = apply(
      &fixture(),
      20,
      None,
      &stored(&[("%2", "50"), ("%3", "")]),
      None,
      Some("%3"),
    )
    .unwrap();
    assert_eq!(applied.columns[2].width, 50);
  }

  #[test]
  fn cells_rounds_down_like_the_bash_version() {
    assert_eq!(cells(50.0, 100), 49);
    assert_eq!(cells(100.0, 100), 100);
    assert_eq!(cells(33.33, 100), 32);
    assert_eq!(cells(66.66, 100), 66);
    assert_eq!(cells(50.0, 1), 1);
    assert_eq!(cells(0.0, 100), 1);
  }

  #[test]
  fn applies_widths_and_height() {
    let applied = apply(
      &fixture(),
      10,
      None,
      &stored(&[("%0", "30"), ("%1", "40"), ("%2", "50")]),
      None,
      None,
    )
    .unwrap();
    assert_eq!(applied.total, 122);
    assert_eq!(
      applied.columns,
      vec![
        column(30, &["%0"]),
        column(40, &["%1"]),
        column(50, &["%2", "%3"]),
      ]
    );

    let document: Value = serde_json::from_str(&applied.layout).unwrap();
    let tree = document.get("L").unwrap();
    assert_eq!(dim(tree, "w"), 122);
    assert_eq!(dim(tree, "h"), 10);
    let children = tree.get("c").unwrap().as_array().unwrap();
    assert_eq!(dim(&children[0], "w"), 30);
    assert_eq!(dim(&children[1], "x"), 31);
    assert_eq!(dim(&children[2], "x"), 72);
    assert_eq!(dim(&children[2], "h"), 10);
    let stacked = children[2].get("c").unwrap().as_array().unwrap();
    assert_eq!(dim(&stacked[0], "h"), 4);
    assert_eq!(dim(&stacked[1], "h"), 5);
  }

  #[test]
  fn reorders_columns() {
    let applied = apply(
      &fixture(),
      20,
      Some(&[2, 0, 1]),
      &stored(&[("%0", "10"), ("%1", "20"), ("%2", "30")]),
      None,
      None,
    )
    .unwrap();
    let first_panes: Vec<&str> = applied
      .columns
      .iter()
      .map(|column| column.panes[0].as_str())
      .collect();
    assert_eq!(first_panes, vec!["%2", "%0", "%1"]);
    assert_eq!(applied.total, 10 + 20 + 30 + 2);
  }

  #[test]
  fn single_pane_root_is_one_column() {
    let layout = r#"{"L":{"t":"p","x":0,"y":0,"w":100,"h":20,"I":"%9"}}"#;
    let applied = apply(layout, 20, None, &stored(&[("%9", "64")]), None, None).unwrap();
    assert_eq!(applied.total, 64);
    assert_eq!(applied.columns, vec![column(64, &["%9"])]);
    let document: Value = serde_json::from_str(&applied.layout).unwrap();
    assert_eq!(dim(document.get("L").unwrap(), "w"), 64);
  }

  #[test]
  fn vertical_root_has_one_column() {
    let layout = r#"{"L":{"t":"v","x":0,"y":0,"w":100,"h":20,"c":[
      {"t":"p","x":0,"y":0,"w":100,"h":9,"I":"%a"},
      {"t":"p","x":0,"y":10,"w":100,"h":10,"I":"%b"}
    ]}}"#;
    let applied = apply(layout, 20, None, &stored(&[("%b", "70")]), None, None).unwrap();
    assert_eq!(applied.columns, vec![column(70, &["%a", "%b"])]);
    let document: Value = serde_json::from_str(&applied.layout).unwrap();
    let tree = document.get("L").unwrap();
    assert_eq!(dim(tree, "w"), 70);
    let children = tree.get("c").unwrap().as_array().unwrap();
    assert_eq!(dim(&children[0], "w"), 70);
    assert_eq!(dim(&children[1], "y"), 10);
  }

  #[test]
  fn keeps_unknown_fields() {
    let layout = r#"{"L":{"t":"p","x":0,"y":0,"w":100,"h":20,"I":"%9","weird":"kept"}}"#;
    let applied = apply(layout, 20, None, &HashMap::new(), None, None).unwrap();
    assert!(applied.layout.contains(r#""weird":"kept""#));
  }

  #[test]
  fn bad_layout_is_none() {
    assert!(apply("not json", 20, None, &HashMap::new(), None, None).is_none());
    assert!(columns("not json", &HashMap::new(), None, None).is_none());
  }
}
