use serde_json::{Map, Value, json};

use super::update_hidden;

/// menuService.ts `updateHidden`: a menu lists the ids whose state is not their default, and leaves the data with its
/// last one; an item hidden by default is listed while it shows.
#[test]
fn the_hidden_commands_list_what_differs_from_the_default() {
    let mut data = Map::new();
    let mut update = |id: &str, hidden: bool, by_default: bool| {
        update_hidden(&mut data, "SCMTitle", id, hidden, by_default);
        Value::Object(data.clone())
    };
    assert_eq!(update("a", true, false), json!({ "SCMTitle": ["a"] }));
    assert_eq!(update("a", true, false), json!({ "SCMTitle": ["a"] }), "once");
    assert_eq!(update("b", false, true), json!({ "SCMTitle": ["a", "b"] }));
    assert_eq!(update("a", false, false), json!({ "SCMTitle": ["b"] }));
    assert_eq!(update("b", true, true), json!({}));
}
