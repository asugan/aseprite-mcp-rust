use serde_json::Value;

#[test]
fn every_tool_is_documented() {
    let tools: Value = serde_json::from_str(include_str!("../src/tools.json")).unwrap();
    let docs = include_str!("../docs/tools.md");
    let readme = include_str!("../README.md");
    for tool in tools.as_array().unwrap() {
        let name = format!("`{}`", tool["name"].as_str().unwrap());
        assert!(
            docs.contains(&format!("| {name} |")),
            "{name} is missing from docs/tools.md"
        );
        assert!(
            readme.contains(&name),
            "{name} is missing from the README tool table"
        );
    }
}
