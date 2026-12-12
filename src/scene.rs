//! Rust port of StreamForge's pure SceneLogic.kt model.
//! The serialized field names intentionally match the existing Android scene JSON contract.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SCENE_SCHEMA_VERSION: u32 = 4;
pub const MAX_SCENES: usize = 24;
pub const MAX_LAYERS: usize = 40;
pub const MAX_NAME_LENGTH: usize = 40;
pub const MIN_LAYER_WIDTH: f32 = 0.06;
pub const MIN_LAYER_HEIGHT: f32 = 0.05;
pub const NO_SELECTION: i64 = -1;
pub const SCALE_STRETCH: &str = "stretch";
pub const SCALE_FIT: &str = "fit";
pub const SCALE_FILL: &str = "fill";
pub const TRANSITION_CUT: &str = "cut";
pub const TRANSITION_FADE: &str = "fade";
pub const TRANSITION_SLIDE: &str = "slide";

static LAST_ID: AtomicU64 = AtomicU64::new(0);

pub fn next_id() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_micros() as u64;
    let mut current = LAST_ID.load(Ordering::Relaxed);
    loop {
        let next = now.max(current.saturating_add(1));
        match LAST_ID.compare_exchange_weak(current, next, Ordering::SeqCst, Ordering::Relaxed) {
            Ok(_) => return next,
            Err(actual) => current = actual,
        }
    }
}

fn d_text() -> String { String::new() }
fn d_name() -> String { String::new() }
fn d_kind() -> String { String::new() }
fn d_x() -> f32 { 0.08 }
fn d_y() -> f32 { 0.08 }
fn d_width() -> f32 { 0.52 }
fn d_height() -> f32 { 0.22 }
fn d_one() -> f32 { 1.0 }
fn d_true() -> bool { true }
fn d_fps() -> i32 { 5 }
fn d_text_color() -> String { "#FFFFFFFF".into() }
fn d_font() -> String { "sans-serif".into() }
fn d_camera() -> String { "front".into() }
fn d_scale() -> String { SCALE_STRETCH.into() }
fn d_key_color() -> String { "#00FF00".into() }
fn d_threshold() -> f32 { 0.22 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SceneLayer {
    pub id: u64,
    #[serde(default = "d_name")] pub name: String,
    #[serde(default = "d_kind")] pub kind: String,
    #[serde(default = "d_text")] pub text: String,
    #[serde(default = "d_x")] pub x: f32,
    #[serde(default = "d_y")] pub y: f32,
    #[serde(default = "d_width")] pub width: f32,
    #[serde(default = "d_height")] pub height: f32,
    #[serde(default = "d_one")] pub opacity: f32,
    #[serde(default = "d_true")] pub visible: bool,
    pub locked: bool,
    pub rotation: f32,
    pub crop_left: f32,
    pub crop_top: f32,
    pub crop_right: f32,
    pub crop_bottom: f32,
    #[serde(default = "d_text_color")] pub text_color: String,
    #[serde(default = "d_font")] pub font_family: String,
    #[serde(default = "d_one")] pub font_size_scale: f32,
    #[serde(default = "d_true", rename = "loop")] pub loop_media: bool,
    #[serde(default = "d_fps")] pub fps: i32,
    #[serde(default = "d_one")] pub sound_volume: f32,
    pub sound_muted: bool,
    #[serde(default = "d_true")] pub auto_play: bool,
    #[serde(default = "d_camera")] pub camera_facing: String,
    pub flip_h: bool,
    pub flip_v: bool,
    #[serde(default = "d_scale")] pub scale_mode: String,
    pub chroma_key_enabled: bool,
    #[serde(default = "d_key_color")] pub chroma_key_color: String,
    #[serde(default = "d_threshold")] pub chroma_key_threshold: f32,
}

impl Default for SceneLayer {
    fn default() -> Self {
        Self {
            id: 0, name: String::new(), kind: String::new(), text: String::new(),
            x: d_x(), y: d_y(), width: d_width(), height: d_height(), opacity: 1.0,
            visible: true, locked: false, rotation: 0.0, crop_left: 0.0, crop_top: 0.0,
            crop_right: 1.0, crop_bottom: 1.0, text_color: d_text_color(),
            font_family: d_font(), font_size_scale: 1.0, loop_media: true, fps: 5,
            sound_volume: 1.0, sound_muted: false, auto_play: true, camera_facing: d_camera(),
            flip_h: false, flip_v: false, scale_mode: d_scale(), chroma_key_enabled: false,
            chroma_key_color: d_key_color(), chroma_key_threshold: d_threshold(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SceneModel {
    pub id: u64,
    pub name: String,
    pub layers: Vec<SceneLayer>,
}
impl Default for SceneModel {
    fn default() -> Self { Self { id: 0, name: String::new(), layers: Vec::new() } }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecodeResult {
    pub scenes: Vec<SceneModel>,
    pub damaged: bool,
    pub failed: bool,
    pub skipped_items: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerOrder { Forward, Backward, Front, Back }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerAlign { Left, CenterH, Right, Top, CenterV, Bottom }

#[derive(Debug, Clone, PartialEq)]
pub struct IndexedScenes { pub scenes: Vec<SceneModel>, pub index: usize }

pub fn default_layer_name(kind: &str) -> &'static str {
    match kind {
        "screen" => "Display Capture", "camera" => "Camera", "text" => "Text",
        "timer" => "Timer", "image" => "Image", "gif" => "GIF", "video" => "Video",
        "website" => "Website", "background" => "Background", "frame" => "Frame", _ => "Layer",
    }
}

pub fn default_bounds(kind: &str) -> Bounds {
    match kind {
        "screen" | "background" => Bounds { x: 0.0, y: 0.0, w: 1.0, h: 1.0 },
        "frame" => Bounds { x: 0.025, y: 0.04, w: 0.95, h: 0.92 },
        "text" => Bounds { x: 0.08, y: 0.08, w: 0.42, h: 0.16 },
        "camera" => Bounds { x: 0.08, y: 0.08, w: 0.30, h: 0.24 },
        "website" => Bounds { x: 0.08, y: 0.08, w: 0.82, h: 0.46 },
        "timer" => Bounds { x: 0.08, y: 0.08, w: 0.22, h: 0.12 },
        "video" => Bounds { x: 0.12, y: 0.12, w: 0.42, h: 0.32 },
        "image" | "gif" => Bounds { x: 0.12, y: 0.12, w: 0.34, h: 0.34 },
        _ => Bounds { x: 0.08, y: 0.08, w: 0.52, h: 0.22 },
    }
}

pub fn normalize_angle(degrees: f32) -> f32 {
    let mut angle = if degrees.is_finite() { degrees % 360.0 } else { 0.0 };
    if angle > 180.0 { angle -= 360.0; }
    if angle <= -180.0 { angle += 360.0; }
    angle
}
pub fn snap_rotation(degrees: f32) -> f32 {
    let safe = if degrees.is_finite() { degrees } else { 0.0 };
    normalize_angle((safe / 90.0).round() * 90.0)
}
pub fn snap_angle_soft(degrees: f32, threshold: f32) -> f32 {
    let angle = normalize_angle(degrees);
    let nearest = (angle / 45.0).round() * 45.0;
    if (angle - nearest).abs() <= threshold { normalize_angle(nearest) } else { angle }
}

fn truncate_chars(value: &str, max: usize) -> String { value.chars().take(max).collect() }
pub fn normalize_name(raw: Option<&str>, fallback: &str) -> String {
    let cleaned = raw.unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned = truncate_chars(&cleaned, MAX_NAME_LENGTH).trim().to_string();
    if cleaned.is_empty() { fallback.to_string() } else { cleaned }
}
pub fn unique_name(raw: Option<&str>, fallback: &str, existing: &[String]) -> String {
    let base = normalize_name(raw, fallback);
    let taken: std::collections::HashSet<String> = existing.iter().map(|v| v.trim().to_lowercase()).collect();
    if !taken.contains(&base.to_lowercase()) { return base; }
    for n in 2u32.. {
        let suffix = format!(" {n}");
        let keep = MAX_NAME_LENGTH.saturating_sub(suffix.chars().count());
        let candidate = format!("{}{}", truncate_chars(&base, keep).trim_end(), suffix);
        if !taken.contains(&candidate.to_lowercase()) { return candidate; }
    }
    base
}
pub fn copy_name(name: &str, existing: &[String]) -> String {
    let lower = name.to_lowercase();
    let stripped = if let Some(pos) = lower.rfind(" copy") {
        let tail = &name[pos..];
        if tail == " copy" || tail.strip_prefix(" copy ").is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
            name[..pos].to_string()
        } else { name.to_string() }
    } else { name.to_string() };
    unique_name(Some(&format!("{stripped} copy")), "Copy", existing)
}

fn finite(value: f32, fallback: f32) -> f32 { if value.is_finite() { value } else { fallback } }
fn valid_hex(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

pub fn sanitize_layer(layer: &SceneLayer) -> SceneLayer {
    let mut out = layer.clone();
    out.width = finite(out.width, 0.52).clamp(MIN_LAYER_WIDTH, 1.0);
    out.height = finite(out.height, 0.22).clamp(MIN_LAYER_HEIGHT, 1.0);
    out.x = finite(out.x, 0.08).clamp(0.0, 1.0 - out.width);
    out.y = finite(out.y, 0.08).clamp(0.0, 1.0 - out.height);
    out.opacity = finite(out.opacity, 1.0).clamp(0.0, 1.0);
    out.rotation = normalize_angle(out.rotation);
    out.crop_left = finite(out.crop_left, 0.0).clamp(0.0, 0.95);
    out.crop_top = finite(out.crop_top, 0.0).clamp(0.0, 0.95);
    out.crop_right = finite(out.crop_right, 1.0).clamp(out.crop_left + 0.02, 1.0);
    out.crop_bottom = finite(out.crop_bottom, 1.0).clamp(out.crop_top + 0.02, 1.0);
    out.font_size_scale = finite(out.font_size_scale, 1.0).clamp(0.5, 2.0);
    out.fps = out.fps.clamp(0, 60);
    out.sound_volume = finite(out.sound_volume, 1.0).clamp(0.0, 1.0);
    out.scale_mode = if [SCALE_STRETCH, SCALE_FIT, SCALE_FILL].contains(&out.scale_mode.as_str()) { out.scale_mode.clone() } else { SCALE_STRETCH.into() };
    out.camera_facing = if out.camera_facing == "back" { "back".into() } else { "front".into() };
    out.chroma_key_color = if valid_hex(&out.chroma_key_color) { out.chroma_key_color.to_uppercase() } else { "#00FF00".into() };
    out.chroma_key_threshold = finite(out.chroma_key_threshold, 0.22).clamp(0.05, 0.65);
    out.name = normalize_name(Some(&out.name), default_layer_name(&out.kind));
    out
}

pub fn default_scenes() -> Vec<SceneModel> {
    let mut layer = SceneLayer::default();
    layer.id = 11;
    layer.name = "Display Capture".into();
    layer.kind = "screen".into();
    layer.x = 0.0; layer.y = 0.0; layer.width = 1.0; layer.height = 1.0; layer.locked = true;
    vec![SceneModel { id: 1, name: "Default".into(), layers: vec![layer] }]
}

pub fn sanitize_scenes(scenes: &[SceneModel]) -> Vec<SceneModel> {
    let source = if scenes.is_empty() { default_scenes() } else { scenes.iter().take(MAX_SCENES).cloned().collect() };
    let mut scene_names = Vec::new();
    let mut used_scene_ids = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (index, scene) in source.into_iter().enumerate() {
        let name = unique_name(Some(&scene.name), &format!("Scene {}", index + 1), &scene_names);
        scene_names.push(name.clone());
        let mut layer_names = Vec::new();
        let mut used_layer_ids = std::collections::HashSet::new();
        let mut layers = Vec::new();
        for mut layer in scene.layers.into_iter().take(MAX_LAYERS) {
            layer = sanitize_layer(&layer);
            layer.name = unique_name(Some(&layer.name), default_layer_name(&layer.kind), &layer_names);
            layer_names.push(layer.name.clone());
            if layer.id == 0 || !used_layer_ids.insert(layer.id) {
                layer.id = fresh_id(&mut used_layer_ids);
            }
            layers.push(layer);
        }
        let mut id = scene.id;
        if id == 0 || !used_scene_ids.insert(id) { id = fresh_id(&mut used_scene_ids); }
        out.push(SceneModel { id, name, layers });
    }
    out
}
fn fresh_id(seen: &mut std::collections::HashSet<u64>) -> u64 {
    loop { let id = next_id(); if id != 0 && seen.insert(id) { return id; } }
}

pub fn encode_scenes(scenes: &[SceneModel]) -> Result<String, serde_json::Error> {
    serde_json::to_string(scenes)
}

pub fn decode_scenes(raw: Option<&str>) -> DecodeResult {
    let text = raw.unwrap_or("").trim();
    if text.is_empty() {
        return DecodeResult { scenes: sanitize_scenes(&[]), damaged: false, failed: false, skipped_items: 0 };
    }
    let parsed: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => return DecodeResult { scenes: sanitize_scenes(&[]), damaged: true, failed: true, skipped_items: 0 },
    };
    let array = if let Some(items) = parsed.as_array() { Some(items) }
        else { parsed.get("scenes").and_then(serde_json::Value::as_array) };
    let Some(array) = array else {
        return DecodeResult { scenes: sanitize_scenes(&[]), damaged: true, failed: true, skipped_items: 0 };
    };
    let mut skipped = 0usize;
    let mut scenes = Vec::new();
    for (index, value) in array.iter().enumerate() {
        let Some(object) = value.as_object() else { skipped += 1; continue; };
        let mut scene_value = value.clone();
        if let Some(layers) = object.get("layers").and_then(serde_json::Value::as_array) {
            let mut valid_layers: Vec<serde_json::Value> = Vec::new();
            for layer_value in layers {
                if !layer_value.is_object() { skipped += 1; continue; }
                let mut adjusted = layer_value.clone();
                if adjusted.get("fps").is_none() && adjusted.get("kind").and_then(|v| v.as_str()) == Some("video") {
                    adjusted["fps"] = serde_json::Value::from(0);
                }
                match serde_json::from_value::<SceneLayer>(adjusted) {
                    Ok(layer) => if let Ok(encoded) = serde_json::to_value(layer) { valid_layers.push(encoded); },
                    Err(_) => skipped += 1,
                }
            }
            scene_value["layers"] = serde_json::Value::Array(valid_layers);
        } else { scene_value["layers"] = serde_json::Value::Array(Vec::new()); }
        if scene_value.get("id").is_none() { scene_value["id"] = serde_json::Value::from(index as u64 + 1); }
        match serde_json::from_value::<SceneModel>(scene_value) {
            Ok(scene) => scenes.push(scene),
            Err(_) => skipped += 1,
        }
    }
    DecodeResult { scenes: sanitize_scenes(&scenes), damaged: skipped > 0, failed: false, skipped_items: skipped }
}

pub fn safe_index(index: usize, size: usize) -> usize { if size == 0 { 0 } else { index.min(size - 1) } }
pub fn can_add_scene(scenes: &[SceneModel]) -> bool { scenes.len() < MAX_SCENES }
pub fn append_scene(scenes: &[SceneModel], mut scene: SceneModel) -> Vec<SceneModel> {
    if !can_add_scene(scenes) { return scenes.to_vec(); }
    scene.name = unique_name(Some(&scene.name), &format!("Scene {}", scenes.len() + 1), &scenes.iter().map(|s| s.name.clone()).collect::<Vec<_>>());
    let mut out = scenes.to_vec(); out.push(scene); out
}
pub fn duplicate_scene(scenes: &[SceneModel], index: usize) -> IndexedScenes {
    if index >= scenes.len() || !can_add_scene(scenes) { return IndexedScenes { scenes: scenes.to_vec(), index: safe_index(index, scenes.len()) }; }
    let source = &scenes[index];
    let mut scene_ids: std::collections::HashSet<u64> = scenes.iter().map(|s| s.id).collect();
    let new_scene_id = fresh_id(&mut scene_ids);
    let mut layer_ids = std::collections::HashSet::new();
    let layers = source.layers.iter().cloned().map(|mut layer| { layer.id = fresh_id(&mut layer_ids); layer }).collect();
    let name = copy_name(&source.name, &scenes.iter().map(|s| s.name.clone()).collect::<Vec<_>>());
    let mut out = scenes.to_vec(); out.insert(index + 1, SceneModel { id: new_scene_id, name, layers });
    IndexedScenes { scenes: out, index: index + 1 }
}
pub fn delete_scene(scenes: &[SceneModel], index: usize) -> Vec<SceneModel> {
    if scenes.len() <= 1 || index >= scenes.len() { return scenes.to_vec(); }
    scenes.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, s)| s.clone()).collect()
}
pub fn index_after_delete(current: usize, deleted: usize, new_size: usize) -> usize {
    if new_size == 0 { return 0; }
    let next = if current > deleted { current - 1 } else if current == deleted { deleted.saturating_sub(1) } else { current };
    next.min(new_size - 1)
}
pub fn move_item<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    if from >= items.len() { return items.to_vec(); }
    let target = to.min(items.len() - 1);
    let mut out = items.to_vec(); let item = out.remove(from); out.insert(target, item); out
}
pub fn index_after_move(current: usize, from: usize, to: usize) -> usize {
    if current == from { to } else if from < to && current > from && current <= to { current - 1 }
    else if from > to && current >= to && current < from { current + 1 } else { current }
}
pub fn move_scene(scenes: &[SceneModel], from: usize, to: usize, current: usize) -> IndexedScenes {
    if from >= scenes.len() { return IndexedScenes { scenes: scenes.to_vec(), index: safe_index(current, scenes.len()) }; }
    let target = to.min(scenes.len() - 1);
    IndexedScenes { scenes: move_item(scenes, from, target), index: safe_index(index_after_move(current, from, target), scenes.len()) }
}
pub fn rename_scene(scenes: &[SceneModel], index: usize, raw: &str) -> Vec<SceneModel> {
    if index >= scenes.len() { return scenes.to_vec(); }
    let others: Vec<String> = scenes.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, s)| s.name.clone()).collect();
    let name = unique_name(Some(raw), &scenes[index].name, &others);
    scenes.iter().enumerate().map(|(i, s)| if i == index { SceneModel { name: name.clone(), ..s.clone() } } else { s.clone() }).collect()
}
pub fn can_add_layer(layers: &[SceneLayer]) -> bool { layers.len() < MAX_LAYERS }
pub fn append_layer(layers: &[SceneLayer], mut layer: SceneLayer) -> Vec<SceneLayer> {
    if !can_add_layer(layers) { return layers.to_vec(); }
    let used: std::collections::HashSet<u64> = layers.iter().map(|l| l.id).collect();
    if layer.id == 0 || used.contains(&layer.id) { let mut ids = used; layer.id = fresh_id(&mut ids); }
    layer.name = unique_name(Some(&layer.name), default_layer_name(&layer.kind), &layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>());
    let mut out = layers.to_vec(); out.push(sanitize_layer(&layer)); out
}
pub fn duplicate_layer(layers: &[SceneLayer], id: u64) -> (Vec<SceneLayer>, Option<u64>) {
    let Some(index) = layers.iter().position(|l| l.id == id) else { return (layers.to_vec(), None); };
    if !can_add_layer(layers) { return (layers.to_vec(), None); }
    let mut ids: std::collections::HashSet<u64> = layers.iter().map(|l| l.id).collect();
    let new_id = fresh_id(&mut ids);
    let mut copy = layers[index].clone(); copy.id = new_id;
    copy.name = copy_name(&copy.name, &layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>());
    copy.x += 0.03; copy.y += 0.03; copy.locked = false;
    let mut out = layers.to_vec(); out.insert(index + 1, sanitize_layer(&copy)); (out, Some(new_id))
}
pub fn reorder_layer(layers: &[SceneLayer], id: u64, order: LayerOrder) -> Vec<SceneLayer> {
    let Some(from) = layers.iter().position(|l| l.id == id) else { return layers.to_vec(); };
    let to = match order { LayerOrder::Forward => from.saturating_add(1), LayerOrder::Backward => from.saturating_sub(1), LayerOrder::Front => layers.len()-1, LayerOrder::Back => 0 };
    move_item(layers, from, to)
}
pub fn delete_layer(layers: &[SceneLayer], id: u64) -> Vec<SceneLayer> { layers.iter().filter(|l| l.id != id).cloned().collect() }
pub fn fix_selection(layers: &[SceneLayer], selected_id: i64) -> i64 { if layers.iter().any(|l| l.id == selected_id as u64) { selected_id } else { NO_SELECTION } }
pub fn flip_layer(layer: &SceneLayer, horizontal: bool) -> SceneLayer { let mut out = layer.clone(); if horizontal { out.flip_h = !out.flip_h; } else { out.flip_v = !out.flip_v; } out }
pub fn rotate_layer_90(layer: &SceneLayer, clockwise: bool) -> SceneLayer { let mut out = layer.clone(); out.rotation = normalize_angle(snap_rotation(layer.rotation) + if clockwise { 90.0 } else { -90.0 }); out }
pub fn nudge_layer(layer: &SceneLayer, dx: f32, dy: f32) -> SceneLayer { let mut out = layer.clone(); out.x += dx; out.y += dy; sanitize_layer(&out) }
pub fn align_layer(layer: &SceneLayer, align: LayerAlign) -> SceneLayer {
    let mut out = layer.clone();
    match align { LayerAlign::Left => out.x=0.0, LayerAlign::CenterH => out.x=(1.0-out.width)/2.0, LayerAlign::Right => out.x=1.0-out.width, LayerAlign::Top => out.y=0.0, LayerAlign::CenterV => out.y=(1.0-out.height)/2.0, LayerAlign::Bottom => out.y=1.0-out.height }
    out
}
pub fn center_layer(layer: &SceneLayer) -> SceneLayer { align_layer(&align_layer(layer, LayerAlign::CenterH), LayerAlign::CenterV) }
pub fn reset_transform(layer: &SceneLayer) -> SceneLayer {
    let b = default_bounds(&layer.kind);
    SceneLayer { x:b.x, y:b.y, width:b.w, height:b.h, rotation:0.0, flip_h:false, flip_v:false, opacity:1.0, crop_left:0.0, crop_top:0.0, crop_right:1.0, crop_bottom:1.0, scale_mode:SCALE_STRETCH.into(), ..layer.clone() }
}
pub fn scale_layer(layer: &SceneLayer, factor: f32) -> SceneLayer {
    let f = finite(factor, 1.0).clamp(0.5, 1.5);
    let w = (layer.width*f).clamp(MIN_LAYER_WIDTH,1.0); let h=(layer.height*f).clamp(MIN_LAYER_HEIGHT,1.0);
    let cx=layer.x+layer.width/2.0; let cy=layer.y+layer.height/2.0;
    let mut out=layer.clone(); out.x=(cx-w/2.0).clamp(0.0,1.0-w); out.y=(cy-h/2.0).clamp(0.0,1.0-h); out.width=w; out.height=h;
    if layer.kind=="text" || layer.kind=="timer" { out.font_size_scale=(layer.font_size_scale*f).clamp(0.5,2.0); } out
}
pub fn hit_test(layers: &[SceneLayer], nx: f32, ny: f32) -> Option<&SceneLayer> {
    layers.iter().rev().find(|l| !l.locked && l.visible && nx>=l.x && nx<=l.x+l.width && ny>=l.y && ny<=l.y+l.height)
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionKind { Cut, Fade, Slide }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneTransition { pub kind: TransitionKind, pub duration_ms: u32 }
impl SceneTransition { pub fn effective_ms(self) -> u32 { if self.kind == TransitionKind::Cut { 0 } else { self.duration_ms } } }
pub fn normalize_transition(kind: Option<&str>, duration_ms: i32) -> SceneTransition {
    let kind = match kind { Some("cut") => TransitionKind::Cut, Some("slide") => TransitionKind::Slide, _ => TransitionKind::Fade };
    SceneTransition { kind, duration_ms: duration_ms.clamp(100, 2000) as u32 }
}
pub fn transition_progress(elapsed_ms: u64, duration_ms: i32) -> f32 {
    if duration_ms <= 0 { return 1.0; }
    let t = (elapsed_ms as f32 / duration_ms as f32).clamp(0.0, 1.0);
    t*t*(3.0-2.0*t)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleResult {
    pub src_l:f32, pub src_t:f32, pub src_r:f32, pub src_b:f32,
    pub dst_l:f32, pub dst_t:f32, pub dst_r:f32, pub dst_b:f32,
}
pub fn compute_scale(src_w:f32, src_h:f32, dst_l:f32, dst_t:f32, dst_r:f32, dst_b:f32, mode:&str) -> ScaleResult {
    let dw=dst_r-dst_l; let dh=dst_b-dst_t;
    let plain=ScaleResult{src_l:0.0,src_t:0.0,src_r:src_w,src_b:src_h,dst_l,dst_t,dst_r,dst_b};
    if src_w<=0.0 || src_h<=0.0 || dw<=0.0 || dh<=0.0 { return plain; }
    match mode {
        SCALE_FIT => {
            let scale=(dw/src_w).min(dh/src_h); let w=src_w*scale; let h=src_h*scale;
            let l=dst_l+(dw-w)/2.0; let t=dst_t+(dh-h)/2.0;
            ScaleResult{src_l:0.0,src_t:0.0,src_r:src_w,src_b:src_h,dst_l:l,dst_t:t,dst_r:l+w,dst_b:t+h}
        },
        SCALE_FILL => {
            let scale=(dw/src_w).max(dh/src_h); let vw=dw/scale; let vh=dh/scale;
            let l=(src_w-vw)/2.0; let t=(src_h-vh)/2.0;
            ScaleResult{src_l:l,src_t:t,src_r:l+vw,src_b:t+vh,dst_l,dst_t,dst_r,dst_b}
        },
        _=>plain
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapResult { pub x:f32, pub y:f32, pub guide_x:Option<f32>, pub guide_y:Option<f32> }
pub fn snap_targets(others:&[SceneLayer], horizontal:bool, include_canvas:bool)->Vec<f32> {
    let mut out=Vec::new();
    if include_canvas { out.extend([0.0,0.5,1.0]); }
    for layer in others.iter().filter(|l| l.visible) {
        if horizontal { out.extend([layer.x,layer.x+layer.width/2.0,layer.x+layer.width]); }
        else { out.extend([layer.y,layer.y+layer.height/2.0,layer.y+layer.height]); }
    }
    out
}
fn snap_axis(start:f32,size:f32,targets:&[f32],threshold:f32)->(f32,Option<f32>) {
    let mut best_delta=0.0; let mut best_target=None; let mut best_abs=f32::MAX;
    for target in targets {
        for anchor in [start,start+size/2.0,start+size] {
            let delta=*target-anchor; let distance=delta.abs();
            if distance<=threshold && distance<best_abs { best_abs=distance; best_delta=delta; best_target=Some(*target); }
        }
    }
    (start+best_delta,best_target)
}
pub fn snap_move(x:f32,y:f32,w:f32,h:f32,others:&[SceneLayer],threshold:f32,include_canvas:bool)->SnapResult {
    let (sx,gx)=snap_axis(x,w,&snap_targets(others,true,include_canvas),threshold);
    let (sy,gy)=snap_axis(y,h,&snap_targets(others,false,include_canvas),threshold);
    SnapResult{x:sx.clamp(0.0,(1.0-w).max(0.0)),y:sy.clamp(0.0,(1.0-h).max(0.0)),guide_x:gx,guide_y:gy}
}
pub fn snap_value(value:f32,targets:&[f32],threshold:f32)->f32 {
    targets.iter().copied().filter(|t|(*t-value).abs()<=threshold).min_by(|a,b|((a-value).abs()).total_cmp(&((b-value).abs()))).unwrap_or(value)
}

pub fn scene_video_uris(scene:Option<&SceneModel>)->std::collections::HashSet<String> {
    scene.into_iter().flat_map(|s|s.layers.iter()).filter(|l|l.kind=="video"&&!l.text.trim().is_empty()).map(|l|l.text.clone()).collect()
}
pub fn all_video_uris(scenes:&[SceneModel])->std::collections::HashSet<String> {
    scenes.iter().flat_map(|s|scene_video_uris(Some(s))).collect()
}
pub fn reset_graphic_settings(layer:&SceneLayer)->SceneLayer {
    let mut out=reset_transform(layer);
    out.locked=layer.kind=="screen"; out.visible=true; out.text_color="#FFFFFFFF".into();
    out.font_family="sans-serif".into(); out.font_size_scale=1.0; out.loop_media=true;
    out.fps=if layer.kind=="video" {0} else {5}; out.sound_volume=1.0; out.sound_muted=false;
    out.auto_play=true; out.camera_facing="front".into(); out.chroma_key_enabled=false;
    out.chroma_key_color="#00FF00".into(); out.chroma_key_threshold=0.22; out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneTemplate { GameplayFacecam, JustChatting, StartingSoon, BeRightBack, FullScreen }
impl SceneTemplate {
    pub fn label(self)->&'static str { match self {Self::GameplayFacecam=>"Gameplay + facecam",Self::JustChatting=>"Just chatting",Self::StartingSoon=>"Starting soon",Self::BeRightBack=>"Be right back",Self::FullScreen=>"Full screen game"} }
    pub fn hint(self)->&'static str { match self {Self::GameplayFacecam=>"Game capture with your camera in the corner",Self::JustChatting=>"Big camera with a title",Self::StartingSoon=>"Countdown-style title screen",Self::BeRightBack=>"Break screen",Self::FullScreen=>"Game capture only"} }
}
fn template_layer(id:u64,name:&str,kind:&str,text:&str,x:f32,y:f32,w:f32,h:f32,locked:bool)->SceneLayer {
    SceneLayer {id,name:name.into(),kind:kind.into(),text:text.into(),x,y,width:w,height:h,locked,..SceneLayer::default()}
}
pub fn build_overlay_scene(scene_name:&str,title:&str,subtitle:&str,with_background:bool,existing:&[SceneModel])->SceneModel {
    let mut ids=std::collections::HashSet::new();
    let mut layers=Vec::new();
    if with_background { layers.push(template_layer(fresh_id(&mut ids),"Gradient background","background",scene_name,0.0,0.0,1.0,1.0,true)); }
    layers.push(template_layer(fresh_id(&mut ids),"Neon frame","frame","",0.025,0.04,0.95,0.92,false));
    layers.push(template_layer(fresh_id(&mut ids),"Main title","text",title,0.10,0.40,0.80,0.16,false));
    layers.push(template_layer(fresh_id(&mut ids),"Subtitle","text",subtitle,0.14,0.57,0.72,0.10,false));
    let mut used:std::collections::HashSet<u64>=existing.iter().map(|s|s.id).collect();
    SceneModel{id:fresh_id(&mut used),name:unique_name(Some(scene_name),"Scene",&existing.iter().map(|s|s.name.clone()).collect::<Vec<_>>()),layers}
}
pub fn build_template(template:SceneTemplate,existing:&[SceneModel])->SceneModel {
    let mut used_scene_ids:std::collections::HashSet<u64>=existing.iter().map(|s|s.id).collect();
    let id=fresh_id(&mut used_scene_ids);
    let name=unique_name(Some(template.label()),"Scene",&existing.iter().map(|s|s.name.clone()).collect::<Vec<_>>());
    match template {
        SceneTemplate::StartingSoon=>build_overlay_scene(template.label(),"STREAM STARTING SOON","Thanks for waiting · We will be live shortly",true,existing),
        SceneTemplate::BeRightBack=>build_overlay_scene(template.label(),"BE RIGHT BACK","Taking a short break · Stay tuned",true,existing),
        SceneTemplate::GameplayFacecam=>{
            let mut ids=std::collections::HashSet::new();
            SceneModel{id,name,layers:vec![
                template_layer(fresh_id(&mut ids),"Display Capture","screen","",0.0,0.0,1.0,1.0,true),
                template_layer(fresh_id(&mut ids),"Facecam","camera","",0.70,0.64,0.27,0.32,false)]}
        },
        SceneTemplate::JustChatting=>{
            let mut ids=std::collections::HashSet::new();
            SceneModel{id,name: name.clone(),layers:vec![
                template_layer(fresh_id(&mut ids),"Gradient background","background",&name,0.0,0.0,1.0,1.0,true),
                template_layer(fresh_id(&mut ids),"Camera","camera","",0.04,0.12,0.56,0.76,false),
                template_layer(fresh_id(&mut ids),"Title","text","JUST CHATTING",0.64,0.30,0.32,0.16,false),
                template_layer(fresh_id(&mut ids),"Subtitle","text","Say hi in chat",0.64,0.48,0.32,0.10,false)]}
        },
        SceneTemplate::FullScreen=>{
            let mut ids=std::collections::HashSet::new();
            SceneModel{id,name,layers:vec![template_layer(fresh_id(&mut ids),"Display Capture","screen","",0.0,0.0,1.0,1.0,true)]}
        }
    }
}

#[derive(Debug, Clone)]
pub struct UndoStack<T> { undo:Vec<T>, redo:Vec<T>, limit:usize }
impl<T:Clone+PartialEq> UndoStack<T> {
    pub fn new(limit:usize)->Self { Self{undo:Vec::new(),redo:Vec::new(),limit:limit.max(1)} }
    pub fn can_undo(&self)->bool { !self.undo.is_empty() }
    pub fn can_redo(&self)->bool { !self.redo.is_empty() }
    pub fn undo_size(&self)->usize { self.undo.len() }
    pub fn redo_size(&self)->usize { self.redo.len() }
    pub fn commit(&mut self,before:T,after:T) { if before==after{return;} self.undo.push(before); if self.undo.len()>self.limit{self.undo.remove(0);} self.redo.clear(); }
    pub fn undo(&mut self,current:T)->Option<T> { let previous=self.undo.pop()?; self.redo.push(current); if self.redo.len()>self.limit{self.redo.remove(0);} Some(previous) }
    pub fn redo(&mut self,current:T)->Option<T> { let next=self.redo.pop()?; self.undo.push(current); if self.undo.len()>self.limit{self.undo.remove(0);} Some(next) }
    pub fn clear(&mut self) { self.undo.clear(); self.redo.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn existing_scene_json_keys_round_trip() {
        let scenes = default_scenes();
        let json = encode_scenes(&scenes).unwrap();
        assert!(json.contains("\"cropLeft\"") && json.contains("\"cameraFacing\"") && json.contains("\"chromaKeyThreshold\""));
        assert_eq!(decode_scenes(Some(&json)).scenes, scenes);
    }
    #[test] fn malformed_scene_entries_are_skipped_without_losing_project() {
        let result = decode_scenes(Some(r#"[{"id":2,"name":"Valid","layers":[]},null]"#));
        assert!(!result.failed); assert!(result.damaged); assert_eq!(result.skipped_items,1); assert_eq!(result.scenes.len(),1);
    }
    #[test] fn layer_bounds_and_scene_names_are_sanitized() {
        let mut a=SceneModel{id:1,name:"Main".into(),layers:vec![]};
        let mut l=SceneLayer::default(); l.id=3; l.kind="camera".into(); l.name="  Cam   ".into(); l.x=0.99; l.width=0.8; a.layers.push(l);
        let b=SceneModel{id:1,name:"main".into(),layers:vec![]};
        let out=sanitize_scenes(&[a,b]); assert_eq!(out[1].name,"main 2"); assert!(out[0].layers[0].x+out[0].layers[0].width<=1.00001);
    }
    #[test] fn duplicate_layer_uses_fresh_id_and_offset() {
        let mut l=SceneLayer::default(); l.id=7; l.kind="text".into(); l.name="Title".into();
        let (out,id)=duplicate_layer(&[l.clone()],7); assert_eq!(out.len(),2); assert_ne!(id,Some(7)); assert!((out[1].x-l.x-0.03).abs()<0.0001);
    }
    #[test] fn scene_templates_keep_original_layer_layouts() {
        let gameplay=build_template(SceneTemplate::GameplayFacecam,&[]);
        assert_eq!(gameplay.layers.len(),2);
        assert_eq!(gameplay.layers[0].kind,"screen");
        assert_eq!(gameplay.layers[1].name,"Facecam");
        let intro=build_template(SceneTemplate::StartingSoon,&[]);
        assert_eq!(intro.layers.len(),4);
        assert_eq!(intro.layers[2].text,"STREAM STARTING SOON");
    }
    #[test] fn fit_and_fill_preserve_source_aspect() {
        let fit=compute_scale(1920.0,1080.0,0.0,0.0,500.0,500.0,SCALE_FIT);
        assert!((fit.dst_r-fit.dst_l-500.0).abs()<0.01);
        assert!((fit.dst_b-fit.dst_t-281.25).abs()<0.01);
        let fill=compute_scale(1920.0,1080.0,0.0,0.0,500.0,500.0,SCALE_FILL);
        assert_eq!((fill.dst_l,fill.dst_t,fill.dst_r,fill.dst_b),(0.0,0.0,500.0,500.0));
        assert!(fill.src_l>0.0 && fill.src_r<1920.0);
    }
    #[test] fn undo_stack_restores_and_redoes_snapshots() {
        let mut stack=UndoStack::new(3);
        stack.commit(1,2);
        assert_eq!(stack.undo(2),Some(1));
        assert_eq!(stack.redo(1),Some(2));
    }
    #[test] fn snap_move_uses_canvas_and_visible_layer_guides() {
        let mut layer=SceneLayer::default(); layer.x=0.495; layer.y=0.2; layer.width=0.2; layer.height=0.2;
        let snapped=snap_move(0.495,0.2,0.2,0.2,&[],0.01,true);
        assert!((snapped.x-0.5).abs()<0.001);
        assert_eq!(snapped.guide_x,Some(0.5));
        assert!(layer.visible);
    }

}
