use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

// What should be a Resume?
// Basic Information: Name, Contact Info, Summary
// Sections: like Experience? ...?
// HashMap
// Experience: Company, Role, Duration, Description, Highlights
#[derive(Serialize, Deserialize)]
pub struct Resume {
    basics: Basics,
    sections: HashMap<String, Vec<Item>>,
}
pub type Item = HashMap<String, Value>;

#[derive(Serialize, Deserialize)]
pub struct Basics {
    // Who
    name: String,
    // Job title, like "Software Engineer"
    label: String,
    // Contact info
    email: String,
    phone: String,
    // ... maybe map
}
