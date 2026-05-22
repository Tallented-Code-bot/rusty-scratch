mod ast_types;
mod scratch_types;

fn main() {
    let text = std::fs::read_to_string("project.json").unwrap();
    let project: scratch_types::Project = serde_json::from_str(&text).unwrap();

    println!("Hello, World!")
}

fn parse_json(json: String) {}
