use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Project {
    targets: Vec<Target>,
    monitors: Vec<Monitor>,
    extensions: Vec<Extension>,
    meta: Meta,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    is_stage: bool,
    name: String,
    variables: HashMap<String, Variable>,
    lists: HashMap<String, List>,
    broadcasts: HashMap<String, String>,
    blocks: HashMap<String, Block>,
    comments: HashMap<String, Comment>,
    current_costume: usize,
    costumes: Vec<Costume>,
    sounds: Vec<Sound>,
    volume: f64,
    layer_order: i32,
    tempo: Option<f64>,
    video_transparency: Option<f64>,
    video_state: Option<String>,
    text_to_speech_language: Option<String>,
    // Fields specific to sprites
    visible: Option<bool>,
    x: Option<f64>,
    y: Option<f64>,
    size: Option<f64>,
    direction: Option<f64>,
    draggable: Option<bool>,
    rotation_style: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Variable {
    name: String,
    value: serde_json::Value,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct List {
    name: String,
    value: Vec<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Block {
    opcode: String,
    next: Option<String>,
    parent: Option<String>,
    inputs: HashMap<String, serde_json::Value>,
    fields: HashMap<String, serde_json::Value>,
    shadow: bool,
    top_level: bool,
    x: Option<f64>,
    y: Option<f64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Comment {
    text: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    minimized: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Costume {
    name: String,
    bitmap_resolution: i32,
    data_format: String,
    asset_id: String,
    md5ext: String,
    rotation_center_x: f64,
    rotation_center_y: f64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sound {
    name: String,
    asset_id: String,
    data_format: String,
    format: Option<String>,
    rate: i32,
    sample_count: i32,
    md5ext: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Monitor {
    id: String,
    mode: String,
    opcode: String,
    params: HashMap<String, String>,
    sprite_name: Option<String>,
    value: serde_json::Value,
    width: f64,
    height: f64,
    x: f64,
    y: f64,
    visible: bool,
    slider_min: Option<f64>,
    slider_max: Option<f64>,
    is_discrete: Option<bool>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    semver: String,
    vm: String,
    agent: String,
}

#[derive(Serialize, Deserialize)]
struct Extension {}
